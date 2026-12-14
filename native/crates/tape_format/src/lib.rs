//! The engine's tape (format 16 and 16z, decisions 0293 and 0434) and the writer a lean parser writes it with as
//! it parses (decision 0140).
//!
//! A lean parser gives its nodes in preorder to a `Writer`, which passes each statement's nodes to format 16's ops
//! (`f16::Writer`) as the parse commits them: its own columns hold only the nodes since the last commit, the window
//! the parse may still edit. The format's constants are these, and a format change is made here, once, for every
//! writer.

pub mod tape;
pub mod f16;
mod format;
pub use format::Format;
pub mod home;
pub mod newlines;
pub mod phases;
/// A lean parser's limits: its token cap and its budget, checked as it parses.
pub mod guard;
/// The tape's reads in Rust, written directly (decision 0534): this crate's readers'.
// The reads (decision 0534), in the crate below every reader of a tape (`rerail_reads::tape`), where they were.
pub use rerail_reads::tape as reads;
/// The reads' vector helpers (`rerail_reads::bytes`).
pub use rerail_reads::bytes as reads_bytes;
/// The views' reads in Rust, written directly (decision 0353 step 3 on the CPU): the reads of a document's views' rows,
/// through its entry in its batch's views' directory; the host executor's and the CPU's join program's
/// (`rerail_reads::view_reads`).
pub use rerail_reads::view_reads;
/// The tape's writer in Rust, written directly (decision 0532): the host's, and a generated tier 2's `ops` module.
pub mod writer16;
/// A tape's auxiliary index (decision 0656): the names stream, the vocabulary, sibling places, code counts and rare
/// codes, made once from a tape and read in place, in Rust and in UKL.
pub mod aux_index;
pub mod doc_index;
#[cfg(test)]
mod hardening_tests;

pub use rerail_vector::{Pod, Room as VectorRoom, vector::Vector};

/// The shipped tables' lines and the codes' atoms (decision 0697), shared with the build script.
pub mod codes;
pub use codes::{CODE_ERROR, CODE_EXTRA, CODE_MISSING};
pub const KIND_LIMIT: usize = 1024;
const _: () = assert!(KIND_LIMIT == codes::KIND_STRIDE as usize, "a kind atom's stride is the tape's kinds");

/// The codes' directory (decision 0697): each shipped language's codes' kind atoms and field atoms, written by the
/// build script from `tables/` (`codes::image`) and read where it lies in the binary: by the host's view reads
/// (`codes_dir::kinds`), and as a home of the views' directory by the JIT's and the kernels' (`rerail_clif::view_reads::
/// CodesDir`). Page-aligned and a whole number of pages, as a device's wrap of it in place takes it, and in the
/// binary's writable data, not its read-only text: Metal's wrap of a read-only mapping's pages left them unreadable to
/// the host while the wrap was held (the JIT's view reads faulted on its first word). Never written.
pub mod codes_dir {
    const LEN: usize = include!(concat!(env!("OUT_DIR"), "/codes_len.rs"));
    // Its bytes in a cell, so the static is placed with the binary's writable data (interior mutability). Windows'
    // objects (COFF) align a section to 8 KiB at most: there LLVM fails a 16 KiB static at the module's end (rustc
    // exited `STATUS_ILLEGAL_INSTRUCTION` at every opt level). Windows' pages are 4 KiB.
    #[cfg_attr(not(windows), repr(C, align(16384)))]
    #[cfg_attr(windows, repr(C, align(4096)))]
    struct Aligned<T>(core::cell::UnsafeCell<T>);
    // SAFETY: never written; every reader only loads from it.
    unsafe impl<T> Sync for Aligned<T> {}
    const _: () = assert!(LEN.is_multiple_of(super::codes::ALIGN) && super::codes::ALIGN.is_multiple_of(align_of::<Aligned<u8>>()));
    #[cfg(not(windows))]
    const _: () = assert!(align_of::<Aligned<u8>>() == super::codes::ALIGN);
    const _: () = assert!(cfg!(target_endian = "little"), "the directory's image is little-endian");
    const _: () = assert!(size_of::<rerail_clif::view_reads::CodesLang>() == super::codes::LANG_BYTES, "a language's place, as the reads read it");
    static DIR: Aligned<[u8; LEN]> = Aligned(core::cell::UnsafeCell::new(*include_bytes!(concat!(env!("OUT_DIR"), "/codes.bin"))));

    /// The directory's bytes.
    pub fn bytes() -> &'static [u8] {
        // SAFETY: never written (`Aligned`).
        unsafe { &*DIR.0.get() }
    }

    /// Run `k` (0 kinds, 1 fields) of language `tag`: empty for a tag with no table.
    fn run(tag: u8, k: usize) -> &'static [u32] {
        // SAFETY: the binary's directory, static.
        unsafe { rerail_reads::views::code_atoms(bytes().as_ptr(), tag, k) }
    }

    /// Language `tag`'s codes' kind atoms, by number: the `kind` column's value of a node of each.
    pub fn kinds(tag: u8) -> &'static [u32] {
        run(tag, 0)
    }

    /// Language `tag`'s codes' field atoms, by number: the `field` column's value of a node of each.
    pub fn fields(tag: u8) -> &'static [u32] {
        run(tag, 1)
    }
}
pub const FIELD_LIMIT: usize = 64;
/// No value: a cell of an index past its width (the engine's `tape::index`).
pub const SENTINEL: u16 = u16::MAX;
/// ERROR's `kf`.
pub const ERROR_CODE: u16 = writer16::ERROR_CODE;
/// The `.rerail` dialect's language tag (`languages/rr.json`'s `tapeTag`).
pub const RR_TAG: u8 = 13;

/// A kind's bits in a code's `kf`: the field is above them.
pub const KIND_BITS: u32 = 10;

/// A parser's key's first supertype bit (decision 0698): above `kf` (16 bits) and the flags (3), bit `CLASS_SHIFT + j`
/// puts the node in the parser's supertype `j`. The writer keeps a key as it is; the sink numbers it, classes and all,
/// by its names (decision 0631).
pub const CLASS_SHIFT: u32 = 19;

/// A node's key (`Writer`'s): its kind and field, and its flags (`CODE_EXTRA`, …). A kind past
/// `KIND_BITS` or a field past the 6 bits above it would spill into the next: a grammar's ids
/// stay inside them.
#[inline]
pub const fn key(kind: u16, field: u16, flags: u8) -> u32 {
    debug_assert!((kind as u32) < 1 << KIND_BITS && (field as u32) < 1 << (16 - KIND_BITS), "a kind or field past its bits");
    (kind as u32 | (field as u32) << KIND_BITS) | (flags as u32) << 16
}

/// A source's SHA-256 (not in the header since format 12; the engine keeps it in memory).
pub fn digest(src: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    Sha256::digest(src).into()
}

/// The narrowest width (2 or 4 bytes) that holds `max`.
pub fn width_for(max: u32) -> u8 {
    if max <= 0xffff { 2 } else { 4 }
}

/// The widths a writer's window holds its nodes at (`Writer::new`): `size` and `tail` in bytes (2 or 4), and whether
/// tails are from the node's own start (else from its last descendant's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Widths {
    pub size: u8,
    pub tail: u8,
    pub from_start: bool,
}

impl Widths {
    /// The guess for a source of `len` bytes (decision 0140). A tail is at most the source's
    /// length, and a `.rerail` file has fewer nodes than bytes: below 64 KiB every column fits 2
    /// bytes, so nearly every file is written once. Above it, tails stay 2 (they are short
    /// distances), and sizes take 4 from `SIZE_GUESS_BYTES` on.
    pub fn guess(len: usize) -> Self {
        Widths { size: if len < SIZE_GUESS_BYTES { 2 } else { 4 }, tail: 2, from_start: false }
    }
}

/// A writer's widths, as a type: `Narrow`, the widths nearly every file is written at, fixed
/// when the writer is compiled, so that a store is one instruction; or `Widths`, any, read
/// as the writer runs.
pub trait Layout: Copy {
    fn widths(self) -> Widths;
}

/// Sizes and tails at 2 bytes, tails from the last descendant.
#[derive(Clone, Copy, Debug, Default)]
pub struct Narrow;

impl Narrow {
    pub const WIDTHS: Widths = Widths { size: 2, tail: 2, from_start: false };
}

impl Layout for Narrow {
    #[inline(always)]
    fn widths(self) -> Widths {
        Self::WIDTHS
    }
}

impl Layout for Widths {
    #[inline(always)]
    fn widths(self) -> Widths {
        self
    }
}

/// From this many source bytes on, `Widths::guess` writes sizes at 4 bytes. Calibrated on the
/// repository's 1,362 `.rerail` files (`rr_syntax`'s `widths_guess_calibration`, 2026-11-13): the
/// densest has 0.334 nodes a byte, the densest of 64 KiB or more 0.205 (42,081 nodes in
/// 205,423 bytes); none needs 4. At 0.205 a file has 65,535 nodes at about 320,000 bytes. With
/// this bound no file is parsed twice; at 160,000, six were.
pub const SIZE_GUESS_BYTES: usize = 320_000;

/// A key is below this (`kf` 16 bits, flags 3).
const ID_SLOTS: usize = 1 << 19;
/// A key's number in a thread's table (`ThreadNumbers`) where its target's table lacks it.
const KEY_LACKS: u32 = u32::MAX;

/// Whether a window's numbers (`ThreadNumbers::of`) hold a key its table lacks: eight compared at once.
fn any_lacks(numbers: &[u32]) -> bool {
    use rerail_simd::prelude::*;
    let lacks = u32x8::splat(KEY_LACKS);
    let (chunks, rem) = numbers.as_chunks::<8>();
    chunks.iter().any(|c| u32x8::from_slice(c).simd_eq(lacks).any()) || rem.contains(&KEY_LACKS)
}

/// A thread's numbers of keys in a target's table, for the nodes its writers pass on (`Writer::pass`): at a key, its
/// number plus one (0: not yet asked, `KEY_LACKS`: the table lacks it), the whole key space by the key itself, so a
/// window's numbers are one gather of its keys. Made zeroed once a thread (its pages untouched but where a key is
/// asked), and emptied by its keys asked, not filled again, where a document's numbering is another than the last
/// one's: the documents of one language's sink, numbered by one function, ask a key once a thread.
struct ThreadNumbers {
    table: Vec<u32>,
    asked: Vec<u32>,
    /// The numbering the table's numbers are (`Sixteen::number`), held so it is the same one while it is.
    by: Option<Numbering>,
}

/// A target's numbering of keys (`Sixteen::number`).
type Numbering = std::sync::Arc<dyn Fn(u32) -> Option<u32> + Send + Sync>;

impl ThreadNumbers {
    fn new() -> Self {
        ThreadNumbers { table: vec![0; ID_SLOTS], asked: Vec::new(), by: None }
    }

    /// The thread's (`Free`), else a new one, its numbers `number`'s: kept where they are, every key unasked where
    /// they were another numbering's.
    fn taken(number: &Numbering) -> Self {
        let mut k = FREE.try_with(|f| f.borrow_mut().numbers.take()).ok().flatten().unwrap_or_else(ThreadNumbers::new);
        if !k.by.as_ref().is_some_and(|by| std::sync::Arc::ptr_eq(by, number)) {
            k.clear();
            k.by = Some(std::sync::Arc::clone(number));
        }
        k
    }

    /// Every key unasked: another target, or another `key_of`; the numbers no numbering's.
    fn clear(&mut self) {
        for &k in &self.asked {
            self.table[k as usize] = 0;
        }
        self.asked.clear();
        self.by = None;
    }

    /// The numbers of `keys` into `out` (each plus one, or `KEY_LACKS`): gathered eight at a time, a key not yet
    /// asked numbered by `number` and kept.
    #[inline]
    fn of(&mut self, keys: &[u32], out: &mut [u32], number: impl Fn(u32) -> Option<u32>) {
        debug_assert_eq!(keys.len(), out.len());
        // A load a key (a gather is one on no CPU this runs on but lane by lane), the unasked ones asked after.
        let mut unasked = false;
        for (o, &key) in out.iter_mut().zip(keys) {
            let n = self.table.get(key as usize).copied().unwrap_or(0);
            unasked |= n == 0;
            *o = n;
        }
        if unasked {
            for (o, &key) in out.iter_mut().zip(keys) {
                if *o == 0 {
                    *o = self.ask(key, &number);
                }
            }
        }
    }

    /// `key`'s number plus one (or `KEY_LACKS`), from `number`, kept where the key is in the table's space.
    #[cold]
    #[inline(never)]
    fn ask(&mut self, key: u32, number: &impl Fn(u32) -> Option<u32>) -> u32 {
        // Asked already where the key came before in the same keys (`of` reads them all before it asks).
        if let Some(&n) = self.table.get(key as usize)
            && n != 0
        {
            return n;
        }
        let n = number(key).map_or(KEY_LACKS, |n| n + 1);
        if let Some(slot) = self.table.get_mut(key as usize) {
            *slot = n;
            self.asked.push(key);
        }
        n
    }
}

/// `v[from..to]` moved up by `by` cells (an insert's room). A span that fits a fixed window of
/// `W` cells, with room for the window past it, moves as one fixed-size copy: a vector load and
/// store, not a call of `memmove` (most wraps move a few nodes). The writer's windows are 16 nodes
/// of each column (64 bytes of a size or tail column, 2 or 4 bytes a node). The cells past `to` it writes
/// are free capacity.
#[inline(always)]
fn shift_up<T: Copy + Default, const W: usize>(v: &mut [T], from: usize, to: usize, by: usize) {
    if to - from <= W && from + by + W <= v.len() {
        let mut win = [T::default(); W];
        win.copy_from_slice(&v[from..from + W]);
        v[from + by..from + by + W].copy_from_slice(&win);
    } else {
        v.copy_within(from..to, from + by);
    }
}

/// A tape written as a parser parses, in format 16 or 16z (`to`). The parser gives each node in preorder (`push`),
/// its end and so its size at its close (`close`), and edits only the nodes it made last: a code changed
/// (`set_key`), a node put before the ones from a place on (`insert`), the nodes from a place on taken back
/// (`truncate`). Each edit rewrites only the nodes from its place on. At a commit the nodes so far are final, and are
/// passed to format 16's ops; at the end (`finish_16`) the rest are, and the ops finish the tape.
///
/// A node's key is its code: `kf | flags << 16`.
pub struct Writer<L: Layout = Widths> {
    /// Where the columns' cells are (`aim`): read and written a node at a time past `Vector`'s checks of each access.
    cells: Cells,
    /// The window's columns, each `cap` cells; the first `n - base` are the nodes' from `base` on (`cell`): each
    /// node's size and tail at their widths.
    size: Vector<u8>,
    tail: Vector<u8>,
    /// Each node's start and key: the parser's working state, what an edit recomputes from.
    starts: Vector<u32>,
    keys: Vector<u32>,
    /// The nodes, and the nodes the cells have room for.
    n: usize,
    cap: usize,
    /// The nodes the parser guessed the document holds (`new`): the format 16 writer's hint.
    hint: usize,
    /// The nodes before this are committed (final but for the edits format 16 allows, decision 0434 §2): passed on
    /// at the commit.
    coded: usize,
    layout: L,
    /// An offset or tail from which a push or close takes the long way: 0x10000, or 0 once a
    /// node is marked (then every node does, and its marks are kept exact).
    wide_from: u32,
    /// The nodes whose tail needs 4 bytes, or that end before their last descendant starts
    /// (`TAIL_WIDE`, `EARLY`): few, kept exact through every edit, so that `finish_16` knows
    /// whether the widths held every tail without reading the tail column.
    marks: Vector<[u32; 2]>,
    /// The open chains (`open_chain`), innermost last: each its node and where its wraps begin in
    /// `held`. `chain_at` is the innermost's node (`usize::MAX`: none), the one compare `close`,
    /// `key` and `set_key` make.
    chains: Vector<[usize; 2]>,
    chain_at: usize,
    /// The wraps of the open chains, not yet on the tape: each its key, start, and at its close the
    /// nodes there were then and its end (0 nodes: open).
    held: Vector<Held>,
    /// Where the run writes format 16 or 16z (`to`): the nodes before `passed` are given to its ops, and an edit
    /// reaches before them only to retag a node or set an open node's start (decision 0434 §2). `Err`: why the
    /// writer writes no tape (no target, or a language without a format 16 table); its columns then hold every node.
    sixteen: Result<Box<Passing>, String>,
    passed: usize,
    /// The node the columns' first cells are: the nodes before it were passed to format 16's ops, and their cells
    /// given back (the window, decision 0434 §2).
    base: usize,
    /// The most nodes the window has held at a commit: the sizes its cells held.
    widest: usize,
    /// The source ranges of the placeholders a program's tape leaves out (`omitting`), sorted, apart: a node whose
    /// span (not empty) lies in one is written with none of its subtree, as an embedded program's tape is
    /// (`embed::segments::SegmentMap::omitted`). Empty for every other tape.
    omit: Vector<[u32; 2]>,
}

/// Where a lean parser's writer writes (decision 0434 §2): format 16 or 16z, each node given to `f16::Writer`'s ops
/// as it is committed, the writer's columns the edit window; or why it writes no tape (a language without a format
/// 16 table).
pub type Target = Result<Sixteen, String>;

/// A format 16 target: the language's table, the line terminators of its ecosystem (its line index's, decision
/// 0612), its tag, 16z where `z`, each block's presence where `blocks`, and each key's number in the table (`None`: a
/// code the table lacks, and the writer writes no tape).
#[derive(Clone)]
pub struct Sixteen {
    /// Where the tape's bytes are written (`None`: the writer's own vector): a block's room, which the tape lies in
    /// as written, once (decision 0736, B4; 0353).
    pub room: Option<std::sync::Arc<dyn rerail_vector::Room>>,
    pub lang: &'static f16::Lang,
    pub terminators: newlines::Terminators,
    pub tag: u8,
    pub z: bool,
    /// Format 17 holding what it names, where the run stores it (AD-011; then not `z`).
    pub g17: Option<f16::g17::Holds>,
    /// The language's named codes, a bit a code (`f16::Document::named`): what format 17's places count.
    pub named: Option<std::sync::Arc<[u64]>>,
    pub blocks: bool,
    pub number: std::sync::Arc<dyn Fn(u32) -> Option<u32> + Send + Sync>,
    /// The writers a parse takes its format 16 writer from and gives it back to (`Writers`); `None`, a writer of its
    /// own.
    pub writers: Option<std::sync::Arc<Writers>>,
    /// The source's SHA-256 where its reader took it, and the bytes it was taken of (`f16::SourceDigest::taken`): a
    /// writer given those very bytes takes none of its own (`f16::Document::sha256`). A parser that writes from
    /// another text (a template's masked view) still hashes its own.
    pub sha256: Option<f16::SourceDigest>,
    /// Where the tape goes: rooms every reader reads it in (decision 0353 step 4a), or `None`, a vector of its own.
    pub rooms: Option<std::sync::Arc<dyn home::Rooms>>,
}

/// Each language's keys' numbers in its table, by the names a lean crate gives them (`f16::Lang::number_named`): the
/// machine's value (decision 0442), a table a tag and naming, so a key is numbered by its names once, not once a
/// document.
#[derive(Default)]
pub struct KeyNumbers(std::sync::Mutex<Vec<(u8, usize, std::sync::Arc<KeyTable>)>>);

impl KeyNumbers {
    /// The table of tag `tag`'s keys as `names` names them.
    pub fn of(&self, tag: u8, names: fn(u32) -> Option<KeyNames>) -> std::sync::Arc<KeyTable> {
        let mut tables = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let at = names as usize;
        if let Some((.., t)) = tables.iter().find(|(g, n, _)| *g == tag && *n == at) {
            return std::sync::Arc::clone(t);
        }
        let t = std::sync::Arc::new(KeyTable::default());
        tables.push((tag, at, std::sync::Arc::clone(&t)));
        t
    }
}

/// A language's keys' numbers (`KeyNumbers`), each found at its first sight: pages of `KEY_PAGE` keys, a page made at
/// its first key. A key past the pages is found each time.
pub struct KeyTable {
    pages: Box<[std::sync::OnceLock<Box<[std::sync::atomic::AtomicU32]>>]>,
}

/// The keys a page of a `KeyTable` holds, and its pages: keys below 2^20, every lean crate's.
const KEY_PAGE: usize = 1 << 10;
const KEY_PAGES: usize = 1 << 10;
/// A key not yet numbered, and one its table lacks.
const KEY_UNSEEN: u32 = u32::MAX;
const KEY_LACKED: u32 = u32::MAX - 1;

impl Default for KeyTable {
    fn default() -> Self {
        KeyTable { pages: (0..KEY_PAGES).map(|_| std::sync::OnceLock::new()).collect() }
    }
}

impl KeyTable {
    /// `key`'s number: the table's, else `find`'s, kept.
    pub fn number(&self, key: u32, find: impl FnOnce() -> Option<u32>) -> Option<u32> {
        use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
        let Some(page) = self.pages.get(key as usize / KEY_PAGE) else { return find() };
        let slot = &page.get_or_init(|| (0..KEY_PAGE).map(|_| AtomicU32::new(KEY_UNSEEN)).collect())[key as usize % KEY_PAGE];
        match slot.load(Relaxed) {
            KEY_UNSEEN => {
                let n = find();
                debug_assert!(n.is_none_or(|n| n < KEY_LACKED), "a number past a table's");
                slot.store(n.unwrap_or(KEY_LACKED), Relaxed);
                n
            }
            KEY_LACKED => None,
            n => Some(n),
        }
    }
}

/// A machine's format 16 writers not in use (the machine's value, decision 0442): a parse takes one (`Writer::to`)
/// and gives it back once its tape is finished, so a writer is made once a parse worker, not once a document, and its
/// parts' room is not made and zeroed again (`f16::Writer::begin` grows only a part that is short).
#[derive(Default)]
pub struct Writers(std::sync::Mutex<Vec<f16::Writer>>);

impl Writers {
    /// A writer not in use, if any.
    pub fn take(&self) -> Option<f16::Writer> {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).pop()
    }
    /// `w` given back, holding no run's rooms (`f16::Writer::release_rooms`).
    pub fn give(&self, mut w: f16::Writer) {
        w.release_rooms();
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(w);
    }
    /// A writer for the next document, its tapes going to `rooms` (decision 0353 row 17): one of `writers` not in
    /// use, else a new one (with no `writers`, always a new one).
    pub fn take_for(writers: Option<&Writers>, rooms: Option<std::sync::Arc<dyn home::Rooms>>) -> f16::Writer {
        let mut w = match writers {
            Some(writers) => writers.take(),
            None => FREE.with_borrow_mut(|f| f.writers.pop()),
        }
        .unwrap_or_else(f16::Writer::empty);
        w.place_in(rooms);
        w
    }
}

/// A thread's writers and columns not in use, where its parse was given no machine's (`Writers`): a lean parser's own
/// sink (`Named`, a test's, a tool's) takes a format 16 writer and a window's columns made by an earlier document on
/// the thread, not made and zeroed again each document.
#[derive(Default)]
struct Free {
    writers: Vec<f16::Writer>,
    columns: Vec<Columns>,
    numbers: Option<ThreadNumbers>,
    /// A `Passing`'s window, sizes, ends and open nodes, their room kept for the thread's next document.
    passing: Option<PassingColumns>,
}

/// `Passing`'s `window`, `sizes`, `ends` and `open`.
type PassingColumns = (Vector<u32>, Vector<u32>, Vector<u32>, Vector<Passed>);

/// A writer's window's columns (`Writer`'s `size`, `tail`, `starts` and `keys`).
type Columns = (Vector<u8>, Vector<u8>, Vector<u32>, Vector<u32>);

/// The most of each that a thread keeps.
const FREE_MAX: usize = 4;

thread_local! {
    static FREE: std::cell::RefCell<Free> = std::cell::RefCell::new(Free::default());
    /// A test's: format 17's windows given a node at a time (`Writer::pass`), as a run's bytes' reference.
    static NODE_AT_A_TIME: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// A node's key named as its grammar names it: what a parser without the grammar (a lean parser's own tests and
/// tools) gives for each key, numbered in its language's table by these names (`f16::Lang::number_named`, `Named`).
#[derive(Clone, Copy, Debug)]
pub struct KeyNames {
    pub kind: &'static str,
    pub named: bool,
    /// `""`: no field.
    pub field: &'static str,
    pub flags: u8,
    pub classes: &'static [&'static str],
}

/// A lean parser's own sink (decision 0631): the tape in its language's table (tag `tag`), each key numbered by its
/// names (`name`) once a process (`NAMED`), the language's line `terminators`, in `RERAIL_TAPE`'s format
/// (`Format::from_env`; `with_format` another), format 17's places counting the language's named codes. What the
/// parser's crate writes its tapes with, without the grammar; the engine gives its own (its ids from the grammar),
/// whose tapes are the same.
pub struct Named {
    target: Result<Sixteen, String>,
}

/// The keys' numbers of every `Named` sink in the process, a table a tag and naming (the engine's are its machine's,
/// `KeyNumbers`): a key numbered by its names once, not once a document.
static NAMED: std::sync::LazyLock<KeyNumbers> = std::sync::LazyLock::new(KeyNumbers::default);

impl Named {
    pub fn new(tag: u8, terminators: newlines::Terminators, name: fn(u32) -> Option<KeyNames>) -> Self {
        Self::with_format(Format::from_env(), tag, terminators, name)
    }

    /// `new`, its tapes in `format`.
    pub fn with_format(format: Format, tag: u8, terminators: newlines::Terminators, name: fn(u32) -> Option<KeyNames>) -> Self {
        let keys = NAMED.of(tag, name);
        let target = f16::lang(tag).ok_or_else(|| format!("tape tag {tag} has no format 16 table")).map(|lang| Sixteen {
            room: None,
            lang,
            terminators,
            tag,
            z: format.z(),
            g17: format.g17(),
            named: None,
            blocks: true,
            number: std::sync::Arc::new(move |key| keys.number(key, || lang.number_named(&name(key)?))),
            writers: None,
            sha256: None,
            rooms: None,
        });
        Named { target }
    }
}

impl Sink<Result<f16::Finished, String>> for Named {
    fn target(&self) -> Target {
        self.target.clone()
    }
    fn finish(&mut self, mut w: Writer) -> Result<Result<f16::Finished, String>, Redo> {
        w.finish_16()
    }
}

impl Finish for Named {
    type Out = Result<f16::Finished, String>;
    fn target(&self) -> Target {
        self.target.clone()
    }
    fn finish<L: Layout>(&mut self, mut w: Writer<L>) -> Result<Self::Out, Redo> {
        w.finish_16()
    }
}

/// What a lean parser's writer writes to and is finished into: its target, given when the writer is made
/// (`Writer::to`), and its finish.
pub trait Sink<Out> {
    fn target(&self) -> Target;
    /// The source ranges the tape leaves out (`Writer::omitting`): an embedded program's placeholders. None for
    /// every other tape.
    fn omissions(&self) -> Vector<[u32; 2]> {
        Vector::new()
    }
    fn finish(&mut self, w: Writer) -> Result<Out, Redo>;
    /// Whether the parse is to run again at the widths it had, where `finish` asked for those widths again (a
    /// sink that changed what it writes). Asked once a `Redo`.
    fn again(&mut self) -> bool {
        false
    }
    /// Whether the caller's time or cancellation budget has been exhausted.
    fn exhausted(&self) -> bool {
        false
    }
}

/// A sink's output kept aside, so that a parser writes through `Sink<()>`: its code is then one instance, compiled in
/// its own crate (optimized in dev builds, `Cargo.toml`'s profiles), not one for each output type in the crate that
/// calls it (the engine's, unoptimized there). A parser's entry is a shell over its `_kept` function
/// (`rerail_python_lean::tape_into`): `Kept::new(finish)`, the parse, then `take`.
pub struct Kept<'a, T> {
    sink: &'a mut dyn Sink<T>,
    out: Option<T>,
}

impl<'a, T> Kept<'a, T> {
    pub fn new(sink: &'a mut dyn Sink<T>) -> Self {
        Kept { sink, out: None }
    }

    /// What the sink's `finish` gave, once the parse finished its tape.
    pub fn take(&mut self) -> T {
        self.out.take().expect("a parse that finished its tape")
    }
}

impl<T> Sink<()> for Kept<'_, T> {
    fn target(&self) -> Target {
        self.sink.target()
    }
    fn omissions(&self) -> Vector<[u32; 2]> {
        self.sink.omissions()
    }
    fn finish(&mut self, w: Writer) -> Result<(), Redo> {
        self.out = Some(self.sink.finish(w)?);
        Ok(())
    }
    fn again(&mut self) -> bool {
        self.sink.again()
    }
    fn exhausted(&self) -> bool {
        self.sink.exhausted()
    }
}

/// The format 16 writer the nodes are passed to as they are committed (`Writer::pass`).
struct Passing {
    /// The machine's format 16 writer (`Writers::take_for`), given back when the parse is done.
    w: f16::Writer,
    number: std::sync::Arc<dyn Fn(u32) -> Option<u32> + Send + Sync>,
    /// A code's key as numbered (`Writer::keys_by`): its classes from its slot while the parse holds slots.
    key_of: fn(u32) -> u32,
    /// The thread's numbers of keys (`ThreadNumbers`), the target's table's, and the window's numbers (`pass`).
    numbers: ThreadNumbers,
    window: Vector<u32>,
    /// Format 17's window's sizes and ends (`Writer::pass_window17`), their room kept.
    sizes: Vector<u32>,
    ends: Vector<u32>,
    /// The nodes passed on whose close the ops have not had, outermost first: the parse's open ancestors.
    open: Vector<Passed>,
    /// Why the nodes cannot be written in format 16 (a code the table lacks, an edit before the last commit).
    bad: Option<String>,
    /// A node read after its commit that the window no longer holds (`Writer::passed_node`).
    lost: std::cell::Cell<Option<usize>>,
    /// Where `w` is given back when the parse is done with it, finished or not (`Writers`).
    writers: Option<std::sync::Arc<Writers>>,
}

impl Drop for Passing {
    fn drop(&mut self) {
        let numbers = std::mem::replace(&mut self.numbers, ThreadNumbers { table: Vec::new(), asked: Vec::new(), by: None });
        let (mut window, mut sizes, mut ends, mut open) =
            (std::mem::take(&mut self.window), std::mem::take(&mut self.sizes), std::mem::take(&mut self.ends), std::mem::take(&mut self.open));
        window.clear();
        sizes.clear();
        ends.clear();
        open.clear();
        let _ = FREE.try_with(|f| {
            let mut f = f.borrow_mut();
            f.numbers = Some(numbers);
            f.passing = Some((window, sizes, ends, open));
        });
        let mut w = std::mem::replace(&mut self.w, f16::Writer::empty());
        match self.writers.take() {
            Some(writers) => writers.give(w),
            None => {
                w.release_rooms();
                // A thread's own: kept for its next document (`Free`), unless it ends (its keys gone).
                let _ = FREE.try_with(|f| {
                    let mut f = f.borrow_mut();
                    if f.writers.len() < FREE_MAX {
                        f.writers.push(w);
                    }
                });
            }
        }
    }
}

/// A node passed to format 16's ops before its close: what the parse may still read of it, and its close.
#[derive(Clone, Copy)]
#[repr(C)]
struct Passed {
    node: usize,
    /// Its subtree's end (`usize::MAX`: open), and its end.
    end_at: usize,
    key: u32,
    start: u32,
    end: u32,
    pad: u32,
}

// SAFETY: `repr(C)`, two words and four `u32`s: no padding, no address.
rerail_vector::pod_struct!(Passed { node, end_at, key, start, end, pad });

impl Passing {
    fn fail(&mut self, why: impl FnOnce() -> String) {
        if self.bad.is_none() {
            self.bad = Some(why());
        }
    }

    /// The nodes passed on whose subtrees end at or before `i`, closed.
    fn close_to(&mut self, i: usize) {
        while let Some(&Passed { end_at, end, .. }) = self.open.last()
            && end_at <= i
        {
            self.w.close(u64::from(end));
            self.open.pop();
        }
    }
}

/// A wrap of an open chain, put on the tape when its chain ends (`Writer::end_chain`).
#[derive(Clone, Copy)]
#[repr(C)]
struct Held {
    key: u32,
    start: u32,
    nodes: u32,
    end: u32,
}

// SAFETY: `repr(C)`, four `u32`s.
rerail_vector::pod_struct!(Held { key, start, nodes, end });

/// A closed leaf to put in before the node at `at` (`Writer::insert_leaves`).
#[derive(Clone, Copy, Debug)]
pub struct Leaf {
    pub key: u32,
    pub start: u32,
    pub end: u32,
    pub at: u32,
}

/// Where a writer was (`Writer::checkpoint`): its nodes, and its open chains and their wraps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checkpoint {
    n: usize,
    chains: usize,
    held: usize,
}


/// The nodes a format 16 writer's columns hold at first (`Writer::to`): a statement's, the nodes since the last
/// commit, rarely more (a longer one grows them).
const WINDOW: usize = 4096;

const TAIL_WIDE: u8 = 1;
const EARLY: u8 = 2;

/// The cells a writer's columns hold at least.
const MIN_CELLS: usize = 16;


/// What a parser's writer is finished into, whatever the type of its widths (`Layout`): format 16 or 16z
/// (`Writer::finish_16`). For a parser generic over its layout; others take a `Sink`.
pub trait Finish {
    type Out;
    /// What the writer writes to (`Writer::to`).
    fn target(&self) -> Target;
    fn finish<L: Layout>(&mut self, w: Writer<L>) -> Result<Self::Out, Redo>;
    /// Whether the parse is to run again at the widths it had, where `finish` asked for those widths again (as
    /// `Sink::again`).
    fn again(&mut self) -> bool {
        false
    }
}

/// The widths a tape needs, where the writer's did not hold its values: parse again at these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Redo(pub Widths);

/// The window's columns given back to the thread's free ones (`Free`), where they are a window's (a writer grown to
/// hold a whole document's drops its own).
/// The window's columns' cells (`Writer::aim`): the parse's pushes, closes and reads of a node write and read them here,
/// not through `Vector`'s access (its borrowed and queued tests, at each). The columns are the writer's own, made at
/// `new` and `grow`, never borrowed or queued on a device, so their cells stay where they are between.
#[derive(Clone, Copy)]
struct Cells {
    size: *mut u8,
    tail: *mut u8,
    starts: *mut u32,
    keys: *mut u32,
}

// SAFETY: pointers into the writer's own columns, moved and shared with it.
unsafe impl Send for Cells {}
// SAFETY: as `Send`'s.
unsafe impl Sync for Cells {}

impl<L: Layout> Drop for Writer<L> {
    fn drop(&mut self) {
        if self.cap > WINDOW {
            return;
        }
        let columns = (std::mem::take(&mut self.size), std::mem::take(&mut self.tail), std::mem::take(&mut self.starts), std::mem::take(&mut self.keys));
        let _ = FREE.try_with(|f| {
            let mut f = f.borrow_mut();
            if f.columns.len() < FREE_MAX {
                f.columns.push(columns);
            }
        });
    }
}

impl<L: Layout> Writer<L> {
    /// A writer for about `nodes` nodes (more grow it) at `layout`'s widths. It writes no tape until it is given
    /// its target (`to`).
    pub fn new(layout: L, nodes: usize) -> Self {
        let widths = layout.widths();
        // The columns hold a window of the nodes (`WINDOW`, more grow them): a writer given a target passes the nodes
        // before it on at each commit (`to`), and one given none grows them to hold them all.
        let hint = nodes.max(MIN_CELLS);
        let cap = hint.min(WINDOW);
        // A thread's free columns (`Free`), their cells as an earlier document left them: a node's cells are written
        // at its push, its close and its commit before they are read. Made zeroed where the thread has none.
        let (mut size, mut tail, mut starts, mut keys) = FREE.try_with(|f| f.borrow_mut().columns.pop()).ok().flatten().unwrap_or_default();
        size.resize(cap * usize::from(widths.size), 0);
        tail.resize(cap * usize::from(widths.tail), 0);
        starts.resize(cap, 0);
        keys.resize(cap, 0);
        let mut w = Writer {
            cells: Cells { size: std::ptr::null_mut(), tail: std::ptr::null_mut(), starts: std::ptr::null_mut(), keys: std::ptr::null_mut() },
            size,
            tail,
            starts,
            keys,
            n: 0,
            cap,
            hint,
            coded: 0,
            layout,
            wide_from: 0x10000,
            marks: Vector::new(),
            chains: Vector::new(),
            chain_at: usize::MAX,
            held: Vector::new(),
            sixteen: Err("the writer was given no target".into()),
            passed: 0,
            base: 0,
            widest: 0,
            omit: Vector::new(),
        };
        w.aim();
        w
    }

    /// `cells` where the columns are: at `new` and after `grow`, the only moves of them.
    fn aim(&mut self) {
        self.cells = Cells { size: self.size.as_mut_ptr(), tail: self.tail.as_mut_ptr(), starts: self.starts.as_mut_ptr(), keys: self.keys.as_mut_ptr() };
    }

    /// Node `node`'s cell in the columns (`base`).
    #[inline(always)]
    fn cell(&self, node: usize) -> usize {
        debug_assert!(node >= self.base, "node {node} before the window's {}", self.base);
        node - self.base
    }

    /// The writer leaving out the subtrees in the source ranges `omit` (sorted, apart; `Sink::omissions`): an
    /// embedded program's placeholders, left out as the parse writes them (format 16's ops are never given them,
    /// `pass`), never by a walk of the tape after.
    pub fn omitting(mut self, omit: Vector<[u32; 2]>) -> Self {
        debug_assert!(omit.windows(2).all(|w| w[0][1] <= w[1][0]), "omitted ranges sorted and apart");
        self.omit = omit;
        self
    }

    /// Whether the span `start..end` (not empty) lies in an omitted range.
    #[inline]
    fn omitted(&self, start: u32, end: u32) -> bool {
        start < end && {
            let k = self.omit.partition_point(|r| r[1] <= start);
            self.omit.get(k).is_some_and(|r| r[0] <= start && end <= r[1])
        }
    }

    /// Whether an open node starting at `start` may yet be omitted (its end inside the range it starts in), its end
    /// at least `reached` (the start of a node it holds): one holding a node past the range's end is kept.
    #[inline]
    fn may_be_omitted(&self, start: u32, reached: u32) -> bool {
        let k = self.omit.partition_point(|r| r[1] <= start);
        self.omit.get(k).is_some_and(|r| r[0] <= start && reached <= r[1])
    }

    /// The writer writing to `target` for the source `src`: format 16's nodes passed to its ops as they are
    /// committed (decision 0434 §2). Before the first push.
    pub fn to(mut self, target: Target, src: &[u8]) -> Self {
        assert_eq!(self.n, 0, "a target before the first node");
        let t = match target {
            Ok(t) => t,
            Err(e) => {
                self.sixteen = Err(e);
                return self;
            }
        };
        // The machine's writer, used again, its tape written in the target's rooms (0353 row 17) or its one room
        // (`Sixteen::room`, decision 0736 B4), and the source's digest its reader took (0703).
        let doc = f16::Document { lang: t.lang, source: src, tag: t.tag, z: t.z, blocks: t.blocks, nodes: self.hint, sha256: t.sha256.and_then(|d| d.of_source(src)), g17: t.g17, named: t.named.as_deref() };
        let mut w = Writers::take_for(t.writers.as_deref(), t.rooms.clone());
        if let Some(room) = &t.room {
            w.out_in(room.clone());
        }
        w.begin_with(&doc, |out| newlines::index_into(out, src, t.terminators));
        // The thread's last document's window columns, their room kept (`Free`).
        let (window, sizes, ends, open) = FREE.try_with(|f| f.borrow_mut().passing.take()).ok().flatten().unwrap_or_default();
        let numbers = ThreadNumbers::taken(&t.number);
        self.sixteen = Ok(Box::new(Passing { w, number: t.number, key_of: |k| k, numbers, window, sizes, ends, open, bad: None, lost: Default::default(), writers: t.writers }));
        self
    }

    /// The layout the writer was made at: a trial read's writer is made at it (a parser's of its own, dropped).
    pub fn layout(&self) -> L {
        self.layout
    }

    /// The widths the writer's columns are at.
    pub fn widths(&self) -> Widths {
        self.layout.widths()
    }

    /// What the parse reads of node `node`, passed on before its close: its entry, or `None` (said at the finish)
    /// where it was closed and given back.
    #[cold]
    #[inline(never)]
    fn passed_node(&self, node: usize) -> Option<Passed> {
        let s = self.sixteen.as_ref().ok()?;
        let found = s.open.iter().rev().find(|e| e.node == node).copied();
        if found.is_none() {
            s.lost.set(Some(node));
        }
        found
    }

    /// The committed nodes not yet passed on given to the format 16 writer's ops in preorder: each opened, its number
    /// its code's, and closed where its subtree ends before the window.
    fn pass(&mut self) {
        let mut s = match std::mem::replace(&mut self.sixteen, Err(String::new())) {
            Ok(s) => s,
            Err(e) => {
                self.sixteen = Err(e);
                return;
            }
        };
        let to = self.coded;
        if s.bad.is_none() {
            // The window's numbers, gathered from the thread's table of them (`ThreadNumbers`).
            let (from, a, b) = (self.passed, self.cell(self.passed), self.cell(to));
            let Passing { numbers, window, number, key_of, .. } = &mut *s;
            // Room for the window's numbers, not zeros: `of` writes each.
            window.clear();
            window.reserve(b - a);
            // SAFETY: room for `b - a`; `of` writes every one before any is read, and a `u32` is any bits.
            unsafe { window.set_len(b - a) };
            numbers.of(&self.keys[a..b], window, |key| number(key_of(key)));
            // Format 17's window given at once, where no node is omitted and every key is numbered.
            let whole17 = s.w.is_17() && self.omit.is_empty() && !any_lacks(&s.window) && !NODE_AT_A_TIME.with(std::cell::Cell::get);
            if whole17 {
                self.pass_window17(&mut s, from, to);
            }
            let mut i = if whole17 { to } else { from };
            while i < to {
                s.close_to(i);
                // A closed subtree in an omitted placeholder (`omitting`): its ops never given. An open node holds
                // every node pushed after it (preorder), so it ends at least where the last one starts: past its
                // range's end, it is kept. One that may yet be omitted cannot be told, and the parse is refused.
                if !self.omit.is_empty() {
                    let (start, size) = (self.starts[self.cell(i)], self.size(i) as usize);
                    if size > 0 && self.omitted(start, self.end(i)) {
                        i += size;
                        continue;
                    }
                    if size == 0 && self.may_be_omitted(start, self.starts[self.cell(self.n - 1)]) {
                        s.fail(|| format!("node {i}, open at a commit, may be in an omitted placeholder"));
                        break;
                    }
                }
                let c = self.cell(i);
                let (key, start) = (self.keys[c], self.starts[c]);
                let number = s.window[i - from];
                if number == KEY_LACKS {
                    s.fail(|| format!("key {key:#x}: a code its format 16 table lacks"));
                    break;
                }
                let number = number - 1;
                match self.size(i) as usize {
                    0 => {
                        s.w.open(number, u64::from(start));
                        s.open.push(Passed { node: i, key, start, end_at: usize::MAX, end: 0, pad: 0 });
                    }
                    1 => {
                        s.w.leaf(number, u64::from(start), u64::from(self.end(i)));
                    }
                    size => {
                        s.w.open(number, u64::from(start));
                        s.open.push(Passed { node: i, key, start, end_at: i + size, end: self.end(i), pad: 0 });
                    }
                }
                i += 1;
            }
            s.close_to(to);
            s.w.commit();
        }
        // Every node is passed on: the window is empty, and its cells are the next nodes'.
        debug_assert_eq!(to, self.n);
        self.widest = self.widest.max(to - self.base);
        self.passed = to;
        self.base = to;
        self.sixteen = Ok(s);
    }

    /// Format 17's window `from..to` given at once (`f16::ops::Writer::run17`), with no omitted node and every key
    /// numbered: each node's subtree's size and end, where it ends in the window (0: open after it), as columns; the
    /// window given a run at a time between the closes of the nodes open before it whose subtrees end in it.
    fn pass_window17(&self, s: &mut Passing, from: usize, to: usize) {
        let a = self.cell(from);
        let (mut sizes, mut ends) = (std::mem::take(&mut s.sizes), std::mem::take(&mut s.ends));
        let n = to - from;
        sizes.clear();
        ends.clear();
        let w = self.layout.widths();
        let mut k = 0;
        if w.size == 2 && w.tail == 2 && !w.from_start {
            // Sixteen nodes at once (256-bit u16 load widened to 512-bit u32): their sizes and tails widened from
            // their cells, and each closed node's end its last descendant's start and its tail.
            use rerail_simd::prelude::*;
            let (zero, one) = (u32x16::splat(0), u32x16::splat(1));
            // Sixteen cells of a two-byte column, widened: one wide load.
            // SAFETY: `c + 16 <= a + n <= cap`, and the column holds `cap` two-byte cells (`cells`).
            let cell16 = |col: *mut u8, c: usize| unsafe { u16x16::from_array(std::ptr::read_unaligned(col.add(2 * c).cast::<[u16; 16]>())).cast::<u32>() };
            let starts = self.cells.starts;
            while k + 16 <= n {
                let c = a + k;
                let size = cell16(self.cells.size, c);
                let open = size.simd_eq(zero);
                let at = u32x16::from_array(std::array::from_fn(|q| (c + q) as u32));
                let last = open.select(at, at + size - one);
                // Each node's last descendant's start, a load a node: a closed node's subtree is the window's.
                // SAFETY: each `last` is a cell of the window, below `cap` (`starts` holds `cap` cells).
                let from = u32x16::from_array(std::array::from_fn(|q| unsafe { *starts.add(last[q] as usize) }));
                let end = from + cell16(self.cells.tail, c);
                sizes.extend_from_slice(&size.to_array());
                ends.extend_from_slice(&open.select(zero, end).to_array());
                k += 16;
            }
        }
        for q in k..n {
            let size = self.size_here(from + q);
            sizes.push(size);
            ends.push(if size == 0 { 0 } else { self.end_here(from + q) });
        }
        let mut at = from;
        loop {
            // The next close of a node open before the window: its subtree's end in the window.
            let stop = match s.open.last() {
                Some(p) if p.end_at <= to => p.end_at.max(at),
                _ => to,
            };
            let (x, y) = (at - from, stop - from);
            if y > x {
                s.w.run17(&s.window[x..y], &self.starts[a + x..a + y], &sizes[x..y], &ends[x..y]);
                // The run's nodes open after it: the parse may read them while they are (`passed_node`).
                for (q, &size) in sizes[x..y].iter().enumerate() {
                    if size == 0 {
                        let (i, c) = (at + q, a + x + q);
                        s.open.push(Passed { node: i, key: self.keys[c], start: self.starts[c], end_at: usize::MAX, end: 0, pad: 0 });
                    }
                }
            }
            s.close_to(stop);
            at = stop;
            if at == to {
                break;
            }
        }
        (s.sizes, s.ends) = (sizes, ends);
    }

    /// An edit at `at` (an insert, a truncate): one before the nodes passed on means the tape is not format 16's.
    #[cold]
    #[inline(never)]
    fn edit_before_passed(&mut self, at: usize) {
        let passed = self.passed;
        if let Ok(s) = &mut self.sixteen {
            s.fail(|| format!("an edit at node {at}, before the last commit's {passed}"));
        }
    }

    /// `close` of a node passed on while open: its close given to the ops once its subtree is.
    #[cold]
    #[inline(never)]
    fn close_passed(&mut self, node: usize, end: u32) {
        let n = self.n;
        let Ok(s) = &mut self.sixteen else { return };
        match s.open.iter().rposition(|e| e.node == node) {
            Some(k) => {
                s.open[k].end_at = n;
                s.open[k].end = end;
                s.close_to(self.passed);
            }
            None => s.fail(|| format!("node {node} closed again")),
        }
    }

    /// `set_key` of a node passed on: retagged in the format 16 writer.
    #[cold]
    #[inline(never)]
    fn retag_passed(&mut self, node: usize, key: u32) {
        let Ok(s) = &mut self.sixteen else { return };
        match (s.number)((s.key_of)(key)) {
            Some(number) => s.w.retag(node, number),
            None => s.fail(|| format!("key {key:#x}: a code its format 16 table lacks")),
        }
        // A closed node is retagged in the format 16 writer alone: a read of it after is lost (`passed_node`).
        if let Some(e) = s.open.iter_mut().rev().find(|e| e.node == node) {
            e.key = key;
        }
    }

    /// `set_start` of a node passed on while open: set in the format 16 writer.
    #[cold]
    #[inline(never)]
    fn set_start_passed(&mut self, node: usize, start: u32) {
        let Ok(s) = &mut self.sixteen else { return };
        s.w.set_start(node, u64::from(start));
        match s.open.iter_mut().rev().find(|e| e.node == node) {
            Some(e) => e.start = start,
            None => s.lost.set(Some(node)),
        }
    }

    /// Room for twice the nodes: every column at once.
    #[cold]
    #[inline(never)]
    fn grow(&mut self) {
        let cap = 2 * self.cap;
        let w = self.layout.widths();
        self.size.resize(cap * usize::from(w.size), 0);
        self.tail.resize(cap * usize::from(w.tail), 0);
        self.starts.resize(cap, 0);
        self.keys.resize(cap, 0);
        self.cap = cap;
        self.aim();
    }

    /// Whether node `node` has mark `what`, as `on` says.
    #[cold]
    #[inline(never)]
    fn mark(&mut self, node: usize, what: u8, on: bool) {
        let at = self.marks.iter().position(|&m| m == [node as u32, u32::from(what)]);
        match (on, at) {
            (true, None) => self.marks.push([node as u32, u32::from(what)]),
            (false, Some(k)) => {
                self.marks.swap_remove(k);
            }
            _ => {}
        }
        self.wide_from = if self.marks.is_empty() { 0x10000 } else { 0 };
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.n
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    #[inline(always)]
    pub fn key(&self, node: usize) -> u32 {
        if node == self.chain_at || node < self.base {
            return self.key_apart(node);
        }
        assert!(node < self.n, "node {node} past len {}", self.n);
        let c = self.cell(node);
        assert!(c < self.cap, "node {node} past the window");
        // SAFETY: `c < cap`, and `keys` holds `cap` cells (`cells`).
        unsafe { *self.cells.keys.add(c) }
    }

    /// `key` of a chain's node (its wrap's, held) or of a node passed on.
    #[cold]
    #[inline(never)]
    fn key_apart(&self, node: usize) -> u32 {
        if node == self.chain_at && let Some(h) = self.held_last() {
            return h.key;
        }
        if node < self.base {
            return self.passed_node(node).map_or(0, |e| e.key);
        }
        self.keys[self.cell(node)]
    }

    #[inline]
    pub fn start(&self, node: usize) -> u32 {
        if node < self.base {
            return self.passed_node(node).map_or(0, |e| e.start);
        }
        assert!(node < self.n, "node {node} past len {}", self.n);
        let c = self.cell(node);
        assert!(c < self.cap, "node {node} past the window");
        // SAFETY: `c < cap`, and `starts` holds `cap` cells (`cells`).
        unsafe { *self.cells.starts.add(c) }
    }

    /// A closed node's subtree: itself and its descendants (0: the node is open).
    #[inline]
    pub fn size(&self, node: usize) -> u32 {
        if node < self.base {
            // A node given back reads as a leaf: a walk over siblings (`c += size(c)`) still moves on, and the tape
            // is refused (`passed_node`).
            return self.passed_node(node).map_or(1, |e| if e.end_at == usize::MAX { 0 } else { (e.end_at - node) as u32 });
        }
        self.size_here(node)
    }

    #[inline(always)]
    fn size_here(&self, node: usize) -> u32 {
        let w = self.layout.widths().size;
        assert!(node < self.n, "node {node} past len {}", self.n);
        let c = self.cell(node);
        assert!(c < self.cap, "node {node} past the window");
        // SAFETY: `c < cap`, and `size` holds `cap` cells of `w` bytes (`cells`).
        unsafe {
            let p = self.cells.size.add(c * usize::from(w));
            if w == 2 { u32::from(u16::from_le(std::ptr::read_unaligned(p.cast::<u16>()))) } else { u32::from_le(std::ptr::read_unaligned(p.cast::<u32>())) }
        }
    }

    /// Whether `node` is open: pushed or inserted, not yet closed.
    #[inline]
    pub fn is_open(&self, node: usize) -> bool {
        self.size(node) == 0
    }

    /// A closed node's end.
    pub fn end(&self, node: usize) -> u32 {
        if node < self.base {
            return self.passed_node(node).map_or(0, |e| e.end);
        }
        self.end_here(node)
    }

    #[inline(always)]
    fn end_here(&self, node: usize) -> u32 {
        let w = self.layout.widths();
        assert!(node < self.n, "node {node} past len {}", self.n);
        let c = self.cell(node);
        let at = c * usize::from(w.tail);
        let tail = if w.tail == 2 { u32::from(u16::from_le_bytes([self.tail[at], self.tail[at + 1]])) } else { u32::from_le_bytes(self.tail[at..at + 4].try_into().expect("4 bytes")) };
        let from = if w.from_start { self.starts[c] } else { self.starts[c + self.size_here(node) as usize - 1] };
        from.wrapping_add(tail)
    }

    /// Cell `at` of the column at `column`, of `width`-byte cells: a 2- or 4-byte store.
    ///
    /// # Safety
    /// The column holds cell `at`.
    #[inline(always)]
    unsafe fn put_cell(column: *mut u8, at: usize, width: u8, value: u32) {
        // SAFETY: the caller's.
        unsafe {
            if width == 2 {
                std::ptr::write_unaligned(column.add(2 * at).cast::<u16>(), (value as u16).to_le());
            } else {
                std::ptr::write_unaligned(column.add(4 * at).cast::<u32>(), value.to_le());
            }
        }
    }

    /// Cell `at` of a column of `width`-byte cells: a 2- or 4-byte store.
    #[inline(always)]
    fn put(column: &mut [u8], at: usize, width: u8, value: u32) {
        // Every column holds `cap` cells, and a node's index is below `cap` (`push`, `grow`).
        debug_assert!((at + 1) * usize::from(width) <= column.len());
        let p = column.as_mut_ptr();
        // SAFETY: the cell is inside the column, as the assertion says.
        unsafe {
            if width == 2 {
                std::ptr::write_unaligned(p.add(2 * at).cast::<u16>(), (value as u16).to_le());
            } else {
                std::ptr::write_unaligned(p.add(4 * at).cast::<u32>(), value.to_le());
            }
        }
    }

    /// The nodes from `node` on are not committed (an edit's).
    #[inline]
    fn uncode_from(&mut self, node: usize) {
        self.coded = self.coded.min(node);
    }

    /// The nodes so far are final (a statement parsed or recovered): passed to format 16's ops, each numbered by its
    /// key in the target's table.
    pub fn commit(&mut self) {
        self.coded = self.n;
        if self.sixteen.is_ok() {
            self.pass();
        }
    }

    /// A node at the end, in preorder: its key and start. Its size and tail are written at its
    /// close: every node is closed before `finish_16`. Its code is written when it is committed.
    /// Keys may carry slot/class bits at `CLASS_SHIFT` or above (decision 0698), e.g. when a
    /// `reread` re-emits already-slotted nodes; `ThreadNumbers::of` handles keys past `ID_SLOTS`.
    #[inline(always)]
    pub fn push(&mut self, key: u32, start: u32) -> usize {
        let node = self.n;
        let c = node - self.base;
        if c == self.cap {
            self.grow();
        }
        self.n = node + 1;
        // SAFETY: `c < cap`, and `keys`, `starts` and `size` hold `cap` cells (`cells`).
        unsafe {
            *self.cells.keys.add(c) = key;
            *self.cells.starts.add(c) = start;
            // Size 0 until its close: an open node (`is_open`).
            Self::put_cell(self.cells.size, c, self.layout.widths().size, 0);
        }
        node
    }

    /// `node`'s end: its subtree is the nodes from it on, and its tail from its last one.
    #[inline(always)]
    pub fn close(&mut self, node: usize, end: u32) {
        if node == self.chain_at && self.close_held(end) {
            return;
        }
        if node < self.base {
            return self.close_passed(node, end);
        }
        self.close_at(node, end, self.n);
    }

    /// `close` as it was when the tape had `n` nodes: the nodes before `n` are its subtree's.
    #[inline(always)]
    fn close_at(&mut self, node: usize, end: u32, n: usize) {
        debug_assert!(node < n);
        let (c, l) = (self.cell(node), self.cell(n - 1));
        // SAFETY: `c <= l < cap`, and `starts` holds `cap` cells (`cells`).
        let (last, own) = unsafe { (*self.cells.starts.add(l), *self.cells.starts.add(c)) };
        let from_start = self.layout.widths().from_start;
        let from = if from_start { own } else { last };
        let tail = end.wrapping_sub(from);
        // From the last descendant, an end before it wraps: a tail of 0x10000 or more.
        if tail >= self.wide_from || (from_start && end < last) {
            self.close_marks(node, end, last, from, tail);
        }
        // SAFETY: `c < cap`, and `size` and `tail` hold `cap` cells (`cells`).
        unsafe {
            Self::put_cell(self.cells.size, c, self.layout.widths().size, (n - node) as u32);
            Self::put_cell(self.cells.tail, c, self.layout.widths().tail, tail);
        }
    }

    /// `close`'s marks: a node that ends early or whose tail needs 4 bytes, or any node
    /// once some node is marked (its marks kept exact).
    #[cold]
    #[inline(never)]
    fn close_marks(&mut self, node: usize, end: u32, last: u32, from: u32, tail: u32) {
        self.mark(node, EARLY, end < last);
        self.mark(node, TAIL_WIDE, tail > 0xffff && end >= from);
    }

    /// A closed leaf at the end, in preorder: `push` and `close` at once, as a token is written (its tail from its start,
    /// as `insert_leaf`'s). At a chain's node, the two.
    #[inline(always)]
    pub fn push_leaf(&mut self, key: u32, start: u32, end: u32) -> usize {
        if self.n == self.chain_at {
            let at = self.push(key, start);
            self.close(at, end);
            return at;
        }
        self.leaf_here(key, start, end)
    }

    #[inline(always)]
    fn leaf_here(&mut self, key: u32, start: u32, end: u32) -> usize {
        let at = self.push(key, start);
        let tail = end.wrapping_sub(start);
        if tail >= self.wide_from {
            self.close_marks(at, end, start, start, tail);
        }
        let (c, ws) = (self.cell(at), self.layout.widths());
        // SAFETY: `c < cap` (`push`), and `size` and `tail` hold `cap` cells (`cells`).
        unsafe {
            Self::put_cell(self.cells.size, c, ws.size, 1);
            Self::put_cell(self.cells.tail, c, ws.tail, tail);
        }
        at
    }

    /// `node`'s key given the bits `field` where its bits `mask` are none (a field set after the node was made, where
    /// it has none): `key` and `set_key` at once.
    #[inline]
    pub fn set_field(&mut self, node: usize, mask: u32, field: u32) {
        if node == self.chain_at || node < self.base {
            let k = self.key(node);
            if k & mask == 0 {
                self.set_key(node, k | field);
            }
            return;
        }
        self.field_here(node, mask, field);
    }

    #[inline(always)]
    fn field_here(&mut self, node: usize, mask: u32, field: u32) {
        assert!(node < self.n, "node {node} past len {}", self.n);
        let c = self.cell(node);
        assert!(c < self.cap, "node {node} past the window");
        // SAFETY: `c < cap`, and `keys` holds `cap` cells (`cells`).
        let k = unsafe { *self.cells.keys.add(c) };
        if k & mask == 0 {
            self.uncode_from(node);
            // SAFETY: as above.
            unsafe { *self.cells.keys.add(c) = k | field };
        }
    }

    /// `node`'s key made `f` of it: `key` and `set_key` at once, one read and one write of its cell.
    #[inline(always)]
    pub fn update_key(&mut self, node: usize, f: impl FnOnce(u32) -> u32) {
        if node == self.chain_at || node < self.base {
            let k = self.key(node);
            return self.set_key(node, f(k));
        }
        assert!(node < self.n, "node {node} past len {}", self.n);
        let c = self.cell(node);
        assert!(c < self.cap, "node {node} past the window");
        self.uncode_from(node);
        // SAFETY: `c < cap`, and `keys` holds `cap` cells (`cells`).
        unsafe {
            let at = self.cells.keys.add(c);
            *at = f(*at);
        }
    }

    /// `node` closed at `end`, or at its start where that is later (a node of no token), as `close`: its key, read before.
    /// `key`, `start` and `close` at once.
    #[inline(always)]
    pub fn close_from(&mut self, node: usize, end: u32) -> u32 {
        if node == self.chain_at || node < self.base {
            let k = self.key(node);
            let e = end.max(self.start(node));
            self.close(node, e);
            return k;
        }
        self.close_from_here(node, end)
    }

    #[inline(always)]
    fn close_from_here(&mut self, node: usize, end: u32) -> u32 {
        let c = self.cell(node);
        let (k, s) = (self.keys[c], self.starts[c]);
        self.close_at(node, end.max(s), self.n);
        k
    }

    /// A node of key `key` put over node `at`, open (an operator found after its left operand, as `insert`): it takes
    /// `at`'s key's bits `mask`, and those become `bits` (the wrapped node's field). `key`, `set_key`, `start` and
    /// `insert` at once.
    #[inline(always)]
    pub fn wrap(&mut self, at: usize, mask: u32, bits: u32, key: u32) {
        if at == self.chain_at || at < self.base {
            let k = self.key(at);
            self.set_key(at, k & !mask | bits);
            let start = self.start(at);
            self.insert(at, key | (k & mask), start);
            return;
        }
        self.wrap_here(at, mask, bits, key);
    }

    #[inline(always)]
    fn wrap_here(&mut self, at: usize, mask: u32, bits: u32, key: u32) {
        let c = self.cell(at);
        let (k, start) = (self.keys[c], self.starts[c]);
        self.uncode_from(at);
        self.keys[c] = k & !mask | bits;
        self.insert_node(at, key | (k & mask), start);
    }

    /// Whether the tape holds no chain: a parse that opens none (tier 2's), whose calls are then the `plain_` ones, each
    /// of a node past its last commit (in the window: `cell` checks it).
    fn plain(&self) -> bool {
        self.chain_at == usize::MAX && self.chains.is_empty()
    }

    /// `key`, on a tape with no chain held, of a node not passed on (`plain`): neither checked.
    #[inline(always)]
    pub fn plain_key(&self, node: usize) -> u32 {
        debug_assert!(self.plain());
        self.keys[self.cell(node)]
    }

    /// `start`, on a plain tape.
    #[inline(always)]
    pub fn plain_start(&self, node: usize) -> u32 {
        debug_assert!(self.plain());
        self.starts[self.cell(node)]
    }

    /// `set_key`, on a plain tape.
    #[inline(always)]
    pub fn plain_set_key(&mut self, node: usize, key: u32) {
        debug_assert!(self.plain());
        self.uncode_from(node);
        let c = self.cell(node);
        self.keys[c] = key;
    }

    /// `set_start`, on a plain tape.
    #[inline(always)]
    pub fn plain_set_start(&mut self, node: usize, start: u32) {
        debug_assert!(self.plain() && self.is_open(node));
        let c = self.cell(node);
        self.starts[c] = start;
    }

    /// `close`, on a plain tape.
    #[inline(always)]
    pub fn plain_close(&mut self, node: usize, end: u32) {
        debug_assert!(self.plain());
        self.close_at(node, end, self.n);
    }

    /// `push_leaf`, on a plain tape.
    #[inline(always)]
    pub fn plain_leaf(&mut self, key: u32, start: u32, end: u32) -> usize {
        debug_assert!(self.plain());
        self.leaf_here(key, start, end)
    }

    /// `set_field`, on a plain tape.
    #[inline(always)]
    pub fn plain_field(&mut self, node: usize, mask: u32, field: u32) {
        debug_assert!(self.plain());
        self.field_here(node, mask, field);
    }

    /// `close_from`, on a plain tape.
    #[inline(always)]
    pub fn plain_close_from(&mut self, node: usize, end: u32) -> u32 {
        debug_assert!(self.plain());
        self.close_from_here(node, end)
    }

    /// `size`, on a plain tape.
    #[inline(always)]
    pub fn plain_size(&self, node: usize) -> u32 {
        debug_assert!(self.plain());
        self.size_here(node)
    }

    /// `end`, on a plain tape.
    #[inline(always)]
    pub fn plain_end(&self, node: usize) -> u32 {
        debug_assert!(self.plain());
        self.end_here(node)
    }

    /// `truncate`, on a plain tape.
    #[inline]
    pub fn plain_truncate(&mut self, len: usize) {
        debug_assert!(self.plain());
        if len < self.n {
            self.truncate_here(len);
        }
    }

    /// `wrap`, on a plain tape.
    #[inline(always)]
    pub fn plain_wrap(&mut self, at: usize, mask: u32, bits: u32, key: u32) {
        debug_assert!(self.plain());
        self.wrap_here(at, mask, bits, key);
    }

    /// `node`'s key changed (a field set after it was made, a kind found later).
    #[inline(always)]
    pub fn set_key(&mut self, node: usize, key: u32) {
        if node == self.chain_at || node < self.base {
            return self.set_key_apart(node, key);
        }
        self.uncode_from(node);
        assert!(node < self.n, "node {node} past len {}", self.n);
        let c = self.cell(node);
        assert!(c < self.cap, "node {node} past the window");
        // SAFETY: `c < cap`, and `keys` holds `cap` cells (`cells`).
        unsafe { *self.cells.keys.add(c) = key };
    }

    /// `set_key` of a chain's node (its wrap's, held) or of a node passed on.
    #[cold]
    #[inline(never)]
    fn set_key_apart(&mut self, node: usize, key: u32) {
        if node == self.chain_at && let Some(h) = self.held_last_mut() {
            h.key = key;
            return;
        }
        if node < self.base {
            return self.retag_passed(node, key);
        }
        self.uncode_from(node);
        let c = self.cell(node);
        self.keys[c] = key;
    }

    /// A node at `at`, before the nodes from there on, which move up one: a node found after
    /// the first of its children (an operator after its left operand). It is open: its close
    /// gives its size. The code column from `at` on is written again at the commit.
    pub fn insert(&mut self, at: usize, key: u32, start: u32) {
        if at == self.chain_at {
            self.held.push(Held { key, start, nodes: 0, end: 0 });
            return;
        }
        self.insert_node(at, key, start);
    }

    /// `insert` on the tape, a chain at `at` or not (a leaf: a chain's wraps go before it): the node it put in.
    fn insert_node(&mut self, at: usize, key: u32, start: u32) -> usize {
        // Before the window: the tape is not format 16's (`edit_before_passed`), and the node goes at the window's
        // start, so that the parse's nodes count as it counts them.
        let at = if at < self.base {
            self.edit_before_passed(at);
            self.base
        } else {
            at
        };
        if at == self.n {
            return self.push(key, start);
        }
        if self.n - self.base == self.cap {
            self.grow();
        }
        let node = at;
        let (at, n, ws) = (self.cell(at), self.cell(self.n), self.layout.widths());
        // Most inserts wrap a leaf or a short subtree (a call's function, an operator's left operand): 58% of
        // C++'s move one node, 93% fewer than 16 (decision 0313). `shift_up`'s window holds 16 nodes of every
        // column, so those are one fixed-size copy each, not a call to `memmove`.
        let shift = |column: &mut [u8], width: u8| {
            let w = usize::from(width);
            shift_up::<u8, 64>(column, at * w, n * w, w);
        };
        shift(&mut self.size, ws.size);
        shift(&mut self.tail, ws.tail);
        shift_up::<u32, 16>(&mut self.keys, at, n, 1);
        shift_up::<u32, 16>(&mut self.starts, at, n, 1);
        self.n += 1;
        self.keys[at] = key;
        self.starts[at] = start;
        Self::put(&mut self.size, at, ws.size, 0);
        Self::put(&mut self.tail, at, ws.tail, 0);
        self.uncode_from(node);
        for m in self.marks.iter_mut().filter(|m| m[0] as usize >= node) {
            m[0] += 1;
        }
        node
    }

    /// A chain at node `at`: the nodes wrapped there one after another (`a + b + c`, `a.b.c`), each
    /// inserted at `at` before the last. Until the chain ends, each `insert` at `at` is held, not
    /// put on the tape, and `at` names the last held one (for `key`, `set_key` and `close`); the
    /// nodes after `at` stay where they are. `end_chain` puts them all on the tape in one move, so a
    /// chain of k wraps over n nodes costs n + k, where an insert each cost k times n. What is opened
    /// at `at` before the first wrap is the chain's own (a member chain inside an operand).
    /// Returns the chain's depth, which `end_chain` takes.
    pub fn open_chain(&mut self, at: usize) -> usize {
        debug_assert!(at <= self.n);
        let depth = self.chains.len();
        // An outer chain at the same node holds no wraps yet: they come after this chain ends.
        debug_assert!(self.chains.last().is_none_or(|&[a, base]| a != at || base == self.held.len()));
        self.chains.push([at, self.held.len()]);
        self.chain_at = at;
        depth
    }

    /// Ends the chains from `depth` on (`open_chain`'s), innermost first: their wraps put on the
    /// tape at their nodes, the last held outermost, each closed as it was.
    pub fn end_chain(&mut self, depth: usize) {
        while self.chains.len() > depth {
            let [at, base] = self.chains.pop().expect("a chain");
            self.chain_at = self.chains.last().map_or(usize::MAX, |c| c[0]);
            self.put_held(at, base);
        }
    }

    /// Where the innermost chain holds a wrap at `node`: the end of the last held one's subtree
    /// on the tape (its children's; the tape's end while it is open).
    #[inline]
    pub fn held_end(&self, node: usize) -> Option<usize> {
        if node != self.chain_at {
            return None;
        }
        self.held_last().map(|h| if h.nodes != 0 { h.nodes as usize } else { self.n })
    }

    #[inline]
    fn held_last(&self) -> Option<&Held> {
        let &[_, base] = self.chains.last()?;
        self.held[base..].last()
    }

    #[inline]
    fn held_last_mut(&mut self) -> Option<&mut Held> {
        let &[_, base] = self.chains.last()?;
        self.held[base..].last_mut()
    }

    /// `close` of the innermost chain's node: its last held wrap's, kept for `end_chain`. False
    /// when the chain holds none (the node is on the tape).
    fn close_held(&mut self, end: u32) -> bool {
        let n = self.n as u32;
        match self.held_last_mut() {
            Some(h) => {
                h.nodes = n;
                h.end = end;
                true
            }
            None => false,
        }
    }

    /// The wraps held from `base` on, put at `at` in one move: the last held first (outermost).
    /// Each closes as it would have: at its close the tape had `nodes` nodes, and every wrap held
    /// moved those up by the k wraps now before them.
    fn put_held(&mut self, at: usize, from: usize) {
        let k = self.held.len() - from;
        if k == 0 {
            return;
        }
        // Before the window: as `insert_node`.
        let at = if at < self.base {
            self.edit_before_passed(at);
            self.base
        } else {
            at
        };
        while self.n + k - self.base > self.cap {
            self.grow();
        }
        let (c, n, ws) = (self.cell(at), self.cell(self.n), self.layout.widths());
        let shift = |column: &mut [u8], width: u8| {
            let w = usize::from(width);
            column.copy_within(c * w..n * w, (c + k) * w);
        };
        shift(&mut self.size, ws.size);
        shift(&mut self.tail, ws.tail);
        self.keys.copy_within(c..n, c + k);
        self.starts.copy_within(c..n, c + k);
        self.n += k;
        self.uncode_from(at);
        for m in self.marks.iter_mut().filter(|m| m[0] as usize >= at) {
            m[0] += k as u32;
        }
        for j in 0..k {
            let h = self.held[from + j];
            let node = at + k - 1 - j;
            let cell = self.cell(node);
            self.keys[cell] = h.key;
            self.starts[cell] = h.start;
            Self::put(&mut self.size, cell, ws.size, 0);
            Self::put(&mut self.tail, cell, ws.tail, 0);
            if h.nodes != 0 {
                self.close_at(node, h.end, h.nodes as usize + k);
            }
        }
        self.held.truncate(from);
    }

    /// Where the writer is: what `rewind` goes back to.
    #[inline]
    pub fn checkpoint(&self) -> Checkpoint {
        Checkpoint { n: self.n, chains: self.chains.len(), held: self.held.len() }
    }

    /// Back to `c` (a parse that did not hold): the nodes, chains and wraps since taken back.
    pub fn rewind(&mut self, c: Checkpoint) {
        self.chains.truncate(c.chains);
        self.chain_at = self.chains.last().map_or(usize::MAX, |c| c[0]);
        self.held.truncate(c.held);
        self.truncate(c.n);
    }

    /// A closed leaf at `at`, before the nodes from there on, which move up one: a token whose
    /// place is known before its parent knows whether the tape stores it (a held token, written at
    /// its parent's close). The nodes before `at` that are closed do not contain it.
    pub fn insert_leaf(&mut self, at: usize, key: u32, start: u32, end: u32) {
        let at = self.insert_node(at, key, start);
        let ws = self.layout.widths();
        // A leaf is its own last descendant: its tail is from its start either way.
        let tail = end.wrapping_sub(start);
        if tail >= self.wide_from {
            self.close_marks(at, end, start, start, tail);
        }
        let c = self.cell(at);
        Self::put(&mut self.size, c, ws.size, 1);
        Self::put(&mut self.tail, c, ws.tail, tail);
    }

    /// Closed leaves put in at once, as `insert_leaf` would put each in turn: `leaves[j]` before
    /// the node at `leaves[j].at` of the tape as it is now (`at` not decreasing; leaves at one
    /// place in their order). One backward pass: each node after the first place moves once, by
    /// the leaves before it, where an insert each moved it once a leaf.
    pub fn insert_leaves(&mut self, leaves: &[Leaf]) {
        let k = leaves.len();
        match k {
            0 => return,
            1 => {
                let l = leaves[0];
                return self.insert_leaf(l.at as usize, l.key, l.start, l.end);
            }
            _ => {}
        }
        debug_assert!(leaves.windows(2).all(|w| w[0].at <= w[1].at));
        if (leaves[0].at as usize) < self.base {
            // Before the window: as `insert_node`, each such leaf at the window's start.
            self.edit_before_passed(leaves[0].at as usize);
            let base = self.base as u32;
            let moved: Vec<Leaf> = leaves.iter().map(|l| Leaf { at: l.at.max(base), ..*l }).collect();
            return self.insert_leaves(&moved);
        }
        debug_assert!(leaves.iter().all(|l| l.at as usize <= self.n));
        while self.n + k - self.base > self.cap {
            self.grow();
        }
        let (n, ws, base) = (self.cell(self.n), self.layout.widths(), self.base);
        let (wz, wt) = (usize::from(ws.size), usize::from(ws.tail));
        // From the last place down: the nodes from leaf j's place to the next leaf's go up by
        // j + 1, then leaf j goes at its place moved up by the j leaves before it.
        let mut to = n;
        for (j, l) in leaves.iter().enumerate().rev() {
            let at = l.at as usize - base;
            let by = j + 1;
            if at < to && to == n {
                // The top run: `shift_up`'s window may write past it, where nothing is yet.
                shift_up::<u8, 64>(&mut self.size, at * wz, to * wz, by * wz);
                shift_up::<u8, 64>(&mut self.tail, at * wt, to * wt, by * wt);
                shift_up::<u32, 16>(&mut self.keys, at, to, by);
                shift_up::<u32, 16>(&mut self.starts, at, to, by);
            } else if at < to {
                // A run below one already moved: exactly its nodes.
                self.size.copy_within(at * wz..to * wz, (at + by) * wz);
                self.tail.copy_within(at * wt..to * wt, (at + by) * wt);
                self.keys.copy_within(at..to, at + by);
                self.starts.copy_within(at..to, at + by);
            }
            to = at;
        }
        self.n += k;
        self.uncode_from(leaves[0].at as usize);
        // A mark's node moves up by the leaves at or before it.
        for m in self.marks.iter_mut() {
            m[0] += leaves.partition_point(|l| l.at <= m[0]) as u32;
        }
        for (j, l) in leaves.iter().enumerate() {
            let node = l.at as usize + j;
            let c = node - base;
            self.keys[c] = l.key;
            self.starts[c] = l.start;
            // A leaf is its own last descendant: its tail is from its start either way.
            let tail = l.end.wrapping_sub(l.start);
            if tail >= self.wide_from {
                self.close_marks(node, l.end, l.start, l.start, tail);
            }
            Self::put(&mut self.size, c, ws.size, 1);
            Self::put(&mut self.tail, c, ws.tail, tail);
        }
    }

    /// `node`'s start, given after it was pushed (a node put before its first child, whose start
    /// it takes; an empty node's). `node` is open: no closed node's tail is measured from it.
    #[inline]
    pub fn set_start(&mut self, node: usize, start: u32) {
        debug_assert!(self.is_open(node));
        if node < self.base {
            return self.set_start_passed(node, start);
        }
        let c = self.cell(node);
        self.starts[c] = start;
    }

    /// The nodes from `len` on taken back (a parse that did not hold).
    pub fn truncate(&mut self, len: usize) {
        if len >= self.n {
            return;
        }
        // Before the window: as `insert_node`, the nodes taken back to the window's start.
        let len = if len < self.base {
            self.edit_before_passed(len);
            self.base
        } else {
            len
        };
        self.truncate_here(len);
    }

    #[inline(always)]
    fn truncate_here(&mut self, len: usize) {
        self.n = len;
        self.uncode_from(len);
        self.marks.retain(|m| (m[0] as usize) < len);
        self.wide_from = if self.marks.is_empty() { 0x10000 } else { 0 };
    }

    /// The end of `keys_by(f)`: a parser that holds a node's slot in the bits from `CLASS_SHIFT` while it parses and
    /// its classes from its slot and kind once its kind is final (the interpreter's code table, decision 0698). The
    /// nodes passed on to format 16 (`commit`) are numbered by their keys then, `keys_by`'s `f` of each: this call
    /// commits the last, and numbers the keys as they are after it.
    pub fn map_code_keys(&mut self, _f: impl Fn(u32) -> u32) {
        self.commit();
        if let Ok(s) = &mut self.sixteen {
            s.key_of = |k| k;
            s.numbers.clear();
        }
    }

    /// Each node passed on to format 16 numbered by `f` of its key until `map_code_keys` (decision 0698's slots, in a
    /// writer that passes its nodes on at each commit, decision 0434).
    pub fn keys_by(&mut self, f: fn(u32) -> u32) {
        if let Ok(s) = &mut self.sixteen {
            s.key_of = f;
            s.numbers.clear();
        }
    }

    /// The tape in format 16 or 16z and its presence, where the writer writes it (`to`; decision 0434 §2): the nodes
    /// not yet passed on given to the ops, then their `finish`. `Redo` where the writer's widths did not keep every
    /// size and end exactly; `Ok(Err)` where the writer writes no tape, or the nodes are not a format 16 tape (a code
    /// the language's table lacks, an edit before a commit, a node past format 16's bounds).
    pub fn finish_16(&mut self) -> Result<Result<f16::Finished, String>, Redo> {
        self.finish_16_laid(None)
    }

    /// `finish_16`, the tape's auxiliary index laid in its home where `lay` builds one (`f16::ops::Writer::finish_laid`).
    pub fn finish_16_laid(&mut self, lay: Option<f16::LayAux<'_>>) -> Result<Result<f16::Finished, String>, Redo> {
        debug_assert!(self.chains.is_empty(), "a chain not ended");
        self.commit();
        let w = self.layout.widths();
        let has = |what: u8| self.marks.iter().any(|m| m[1] == u32::from(what));
        // Sizes past their width, an end before the last descendant's start (tails from it), or a tail past its
        // width: not kept exactly.
        // A cell held a size of at most the window's nodes.
        let size = w.size.max(width_for(self.widest.max(self.n - self.base) as u32));
        let from_start = w.from_start || has(EARLY);
        let tail = if from_start == w.from_start && has(TAIL_WIDE) { 4 } else { w.tail };
        let want = Widths { size, tail, from_start };
        if want != w {
            return Err(Redo(want));
        }
        let mut s = match std::mem::replace(&mut self.sixteen, Err("the writer was finished".into())) {
            Ok(s) => s,
            Err(e) => return Ok(Err(e)),
        };
        if let Some(bad) = s.bad.take() {
            return Ok(Err(bad));
        }
        if let Some(node) = s.lost.get() {
            return Ok(Err(format!("node {node} read after its commit")));
        }
        s.close_to(self.n);
        Ok(s.w.finish_laid(lay))
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::tape::{CodeTable, Entry, Tape};

    /// Each node: its code, its subtree's end, its parent, its start and its end.
    type Row = (u32, usize, Option<usize>, u64, u64);

    /// Format 17's windows given a run at a time (`pass_window17`, `writer16::State::run17`) write the bytes, and the
    /// record of the nodes, that the node-at-a-time ops write: trees of wide families (steps and places past their
    /// bytes, named by a node before), deep ones, gaps and lengths past a byte, codes past the cutoff, lines dense
    /// and sparse, and commits anywhere, so nodes stay open across windows; with places and lines held or not.
    /// A thread's numbers of keys (`ThreadNumbers`) are kept from document to document while their numbering is the
    /// same one, and asked again of another: each document's codes are its own numbering's, whatever the thread's last
    /// document was numbered by.
    #[test]
    fn thread_numbers_are_each_documents_numbering() {
        static LANG: std::sync::OnceLock<f16::Lang> = std::sync::OnceLock::new();
        let lang = LANG.get_or_init(|| {
            let entries = (0..600u16).map(|k| Entry { kind: k % 300, field: k % 7, flags: 0, alias: None, classes: Vec::new() }).collect();
            f16::Lang::new(CodeTable::new(entries), [1, 1, 1], 1).unwrap()
        });
        let same: Numbering = std::sync::Arc::new(|k: u32| (k < 600).then_some(k));
        let other: Numbering = std::sync::Arc::new(|k: u32| (k < 600).then_some(599 - k));
        let source = b"a b c d e f g h";
        let keys = [5u32, 7, 9, 11, 13];
        let write = |number: &Numbering, format: Format| {
            let target = Sixteen { lang, terminators: newlines::Terminators::Lf, tag: 1, z: false, g17: format.g17(), named: None, blocks: true, number: number.clone(), room: None, writers: None, sha256: None, rooms: None };
            let mut w = Writer::new(Widths::guess(source.len()), 8).to(Ok(target), source);
            let root = w.push(keys[0], 0);
            for (q, &key) in keys[1..].iter().enumerate() {
                let at = 2 * q as u32 + 2;
                w.push_leaf(key, at, at + 1);
                w.commit();
            }
            w.close(root, source.len() as u32);
            w.finish_16().expect("a tape").expect("format 16").nodes.expect("the record").code
        };
        for format in [Format::F17P, Format::F16] {
            for (number, flipped) in [(&same, false), (&other, true), (&same, false), (&same, false), (&other, true)] {
                let want: Vec<u32> = keys.iter().map(|&k| if flipped { 599 - k } else { k }).collect();
                assert_eq!(&write(number, format)[..], &want[..], "{format:?}");
            }
        }
    }

    #[test]
    fn format17_runs_are_the_node_ops() {
        static LANG: std::sync::OnceLock<f16::Lang> = std::sync::OnceLock::new();
        let lang = LANG.get_or_init(|| {
            let entries = (0..600u16).map(|k| Entry { kind: k % 300, field: k % 7, flags: 0, alias: None, classes: Vec::new() }).collect();
            f16::Lang::new(CodeTable::new(entries), [1, 1, 1], 1).unwrap()
        });
        let named: std::sync::Arc<[u64]> = (0..10).map(|w| if w % 2 == 0 { 0x5555_5555_5555_5555 } else { 0xffff_0000_ffff_0000 }).collect();
        let mut rng = 0x2545_f491_4f6c_dd1du64;
        let mut next = move |m: u64| {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            rng % m.max(1)
        };
        type Node = (u32, u32, u32, usize);
        fn node(next: &mut dyn FnMut(u64) -> u64, out: &mut Vec<Node>, pos: &mut u32, depth: u32) {
            let at = out.len();
            *pos += if next(20) == 0 { 256 + next(70_000) as u32 } else { next(6) as u32 };
            out.push((next(600) as u32, *pos, 0, 0));
            let kids = if depth > 60 || out.len() > 30_000 {
                0
            } else {
                match next(20) {
                    0..=9 => 0,
                    10..=14 => next(4),
                    15..=17 => 1,
                    18 => next(40),
                    _ => 250 + next(500),
                }
            };
            for _ in 0..kids {
                node(next, out, pos, depth + 1);
            }
            *pos += if next(30) == 0 { 300 + next(5000) as u32 } else { next(4) as u32 };
            out[at].2 = *pos;
            out[at].3 = out.len() - at;
        }
        for round in 0..24 {
            let mut nodes = Vec::new();
            let mut pos = 0;
            node(&mut next, &mut nodes, &mut pos, 0);
            let len = pos as usize + 1;
            let every = [1, 3, 40, 1_000][round % 4] as u64;
            let source: Vec<u8> = (0..len).map(|i| if (i as u64 * 2_654_435_761).is_multiple_of(every.max(2)) { b'\n' } else { b'x' }).collect();
            let commits: Vec<bool> = (0..nodes.len()).map(|_| next(8) == 0).collect();
            for (places, lines) in [(true, true), (true, false), (false, true), (false, false)] {
                let write = |node_at_a_time: bool| {
                    NODE_AT_A_TIME.with(|c| c.set(node_at_a_time));
                    let target = Sixteen { lang, terminators: newlines::Terminators::Lf, tag: 1, z: false, g17: Some(f16::g17::Holds { places, lines }), named: Some(named.clone()), blocks: true, number: std::sync::Arc::new(|k: u32| (k < 600).then_some(k)), room: None, writers: None, sha256: None, rooms: None };
                    let mut widths = Widths::guess(len);
                    let f = loop {
                        let mut w = Writer::new(widths, nodes.len()).to(Ok(target.clone()), &source);
                        let mut open: Vec<(usize, usize, u32)> = Vec::new();
                        for (i, &(key, start, end, size)) in nodes.iter().enumerate() {
                            while open.last().is_some_and(|o| o.1 <= i) {
                                let (id, _, end) = open.pop().unwrap();
                                w.close(id, end);
                            }
                            let id = w.push(key, start);
                            open.push((id, i + size, end));
                            if commits[i] {
                                w.commit();
                            }
                        }
                        while let Some((id, _, end)) = open.pop() {
                            w.close(id, end);
                        }
                        match w.finish_16() {
                            Ok(f) => break f.unwrap(),
                            Err(Redo(want)) => widths = want,
                        }
                    };
                    NODE_AT_A_TIME.with(|c| c.set(false));
                    let r = f.nodes.expect("the record of the nodes");
                    (f.tape.as_bytes().to_vec(), (r.code, r.end, r.start, r.stop))
                };
                let (want, got) = (write(true), write(false));
                assert!(want.0 == got.0, "round {round}, places {places}, lines {lines}: the tapes differ at byte {:?} ({} nodes)", want.0.iter().zip(&got.0).position(|(a, b)| a != b), nodes.len());
                assert!(want.1 == got.1, "round {round}, places {places}, lines {lines}: the records differ");
            }
        }
    }

    /// A language whose table holds kinds 0 to 15 in fields 0 to 7, each numbered its kind and 16 its field.
    fn lang() -> &'static f16::Lang {
        static LANG: std::sync::OnceLock<f16::Lang> = std::sync::OnceLock::new();
        LANG.get_or_init(|| {
            let entries = (0..8).flat_map(|field| (0..16).map(move |kind| Entry { kind, field, flags: 0, alias: None, classes: Vec::new() })).collect();
            f16::Lang::new(CodeTable::new(entries), [1, 1, 1], 1).unwrap()
        })
    }

    /// Format 16 (16z where `z`) in `lang`, each key numbered its kind and 16 its field: a key of no field, its kind.
    fn target(z: bool) -> Target {
        let number = |k: u32| {
            let (kind, field) = (k & 0x3ff, k >> KIND_BITS & 0x3f);
            (k >> 16 == 0 && kind < 16 && field < 8).then_some(kind + 16 * field)
        };
        Ok(Sixteen { lang: lang(), terminators: newlines::Terminators::Lf, tag: 1, z, g17: None, named: None, blocks: true, number: std::sync::Arc::new(number), room: None, writers: None, sha256: None, rooms: None })
    }

    /// The rows of the tape `w` finishes.
    fn rows(w: &mut Writer, z: bool) -> Result<Vec<Row>, Redo> {
        fn of<T: Tape>(t: &T) -> Vec<Row> {
            (0..t.len()).map(|i| (t.code(i), t.subtree_end(i), t.parent(i), t.start(i), t.end(i))).collect()
        }
        let f = w.finish_16()?.unwrap();
        Ok(match f.tape {
            f16::Written::F16(t) => of(&t.reader(lang()).unwrap()),
            f16::Written::F17(_) => unreachable!("17 was not asked for"),
            f16::Written::F16Z(t) => {
                assert!(z);
                let cache = f16::ZCache::of([&t]);
                of(&t.reader(lang(), Some(&cache)).unwrap())
            }
        })
    }

    /// The rows of nodes in preorder, each its key, start, end and subtree size.
    fn tree(nodes: &[(u32, u64, u64, usize)]) -> Vec<Row> {
        let mut open: Vec<(usize, usize)> = Vec::new();
        let mut out = Vec::new();
        for (i, &(key, start, end, size)) in nodes.iter().enumerate() {
            while open.last().is_some_and(|&(_, e)| e <= i) {
                open.pop();
            }
            out.push((key, i + size, open.last().map(|&(p, _)| p), start, end));
            open.push((i, i + size));
        }
        out
    }

    /// Leaves put in at once (`insert_leaves`) give the tape an insert each gives, runs between
    /// them long and short, leaves at one place, at the end, a wide tail among them.
    #[test]
    fn leaves_inserted_at_once_are_an_insert_each() {
        let src = vec![b' '; 200_000];
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for _ in 0..300 {
            let n = 1 + (next() % 60) as usize;
            let k = 1 + (next() % 8) as usize;
            let mut places: Vec<u32> = (0..k).map(|_| 1 + (next() % n as u64) as u32).collect();
            places.sort();
            let leaves: Vec<Leaf> = places
                .iter()
                .enumerate()
                .map(|(j, &at)| {
                    // Before node `at` (at 10 at) and past the one before it (ended by 10 at - 9), in order: a
                    // format 16 tape's starts never go back in preorder.
                    let start = 10 * at - 8 + j as u32;
                    let end = if next() % 9 == 0 { start + 70_000 } else { start + 1 };
                    Leaf { key: key(4 + j as u16, 0, 0), start, end, at }
                })
                .collect();
            let build = |batch: bool| {
                let mut w = Widths::guess(src.len());
                loop {
                    let mut o = Writer::new(w, 8).to(target(false), &src);
                    let r = o.push(key(1, 0, 0), 0);
                    for i in 1..n {
                        let x = o.push(key(2, 0, 0), 10 * i as u32);
                        o.close(x, 10 * i as u32 + 1);
                    }
                    if batch {
                        o.insert_leaves(&leaves);
                    } else {
                        for (j, l) in leaves.iter().enumerate() {
                            o.insert_leaf(l.at as usize + j, l.key, l.start, l.end);
                        }
                    }
                    o.close(r, 199_999);
                    o.commit();
                    match rows(&mut o, false) {
                        Ok(t) => break t,
                        // Wider columns where the guess was short (the wide tails).
                        Err(Redo(wider)) => w = wider,
                    }
                }
            };
            let got = build(true);
            assert_eq!(build(false), got, "{places:?} over {n}");
            assert_eq!(got.len(), n + k);
        }
    }

    /// A leaf written at once (`push_leaf`), a field set where there is none (`set_field`), a wrap (`wrap`) and its close
    /// (`close_from`) give the tape the calls they join give: wide tails among the leaves, a field set where one is and
    /// where none is, a wrap closed past its leaf and at its start.
    #[test]
    fn a_leaf_at_once_and_a_field_are_the_calls_they_join() {
        // A table of kinds 0 to 15 under fields 0 to 7, a key numbered `kind + 16 * field`.
        static LANG: std::sync::OnceLock<f16::Lang> = std::sync::OnceLock::new();
        let lang = LANG.get_or_init(|| {
            let entries = (0..8).flat_map(|field| (0..16).map(move |kind| Entry { kind, field, flags: 0, alias: None, classes: Vec::new() })).collect();
            f16::Lang::new(CodeTable::new(entries), [1, 1, 1], 1).unwrap()
        });
        let number = |k: u32| (k >> 16 == 0 && k & 0x3ff < 16 && k >> 10 < 8).then(|| (k & 0x3ff) + 16 * (k >> 10));
        let target = || Ok(Sixteen { lang, terminators: newlines::Terminators::Lf, tag: 1, z: false, g17: None, named: None, blocks: true, number: std::sync::Arc::new(number), room: None, writers: None, sha256: None, rooms: None });
        let src = vec![b' '; 200_000];
        // 0: the calls joined; 1: the joined calls; 2: the plain ones (no chain, no node passed on).
        let build = |way: u8| {
            let joined = way > 0;
            let mut w = Widths::guess(src.len());
            loop {
                let mut o = Writer::new(w, 8).to(target(), &src);
                let r = o.push(key(1, 0, 0), 0);
                for i in 0..40u32 {
                    let (s, e) = (10 * i, if i % 7 == 3 { 10 * i + 70_000 } else { 10 * i + 3 });
                    let k = key(2 + (i % 3) as u16, if i % 5 == 0 { 3 } else { 0 }, 0);
                    let x = if way == 2 {
                        o.plain_leaf(k, s, e)
                    } else if joined {
                        o.push_leaf(k, s, e)
                    } else {
                        let x = o.push(k, s);
                        o.close(x, e);
                        x
                    };
                    let field = u32::from(1 + (i % 4) as u16) << 10;
                    if way == 2 {
                        o.plain_field(x, 0x3f << 10, field);
                    } else if joined {
                        o.set_field(x, 0x3f << 10, field);
                    } else if o.key(x) >> 10 & 0x3f == 0 {
                        let k = o.key(x);
                        o.set_key(x, k | field);
                    }
                    // A wrap over the leaf, closed past it or at its start (a later end, an earlier one).
                    if i % 3 == 1 {
                        let wk = key(9, 0, 0);
                        let end = if i % 2 == 0 { e + 4 } else { s };
                        if way == 2 {
                            o.plain_wrap(x, 0x3f << 10, 5 << 10, wk);
                            let _ = o.plain_close_from(x, end);
                        } else if joined {
                            o.wrap(x, 0x3f << 10, 5 << 10, wk);
                            let _ = o.close_from(x, end);
                        } else {
                            let k = o.key(x);
                            o.set_key(x, k & !(0x3f << 10) | 5 << 10);
                            let st = o.start(x);
                            o.insert(x, wk | (k & (0x3f << 10)), st);
                            let e2 = end.max(o.start(x));
                            o.close(x, e2);
                        }
                    }
                }
                o.close(r, 199_999);
                match o.finish_16() {
                    Ok(t) => {
                        let t = t.unwrap();
                        let f16::Written::F16(t) = t.tape else { panic!("format 16") };
                        let r = t.reader(lang).unwrap();
                        break (0..r.len()).map(|i| (r.code(i), r.subtree_end(i), r.parent(i), r.start(i), r.end(i))).collect::<Vec<Row>>();
                    }
                    Err(Redo(wider)) => w = wider,
                }
            }
        };
        let joined = build(0);
        assert!(joined.len() > 40, "every leaf and wrap on the tape");
        assert_eq!(joined, build(1));
        assert_eq!(joined, build(2));
    }

    /// A leaf put in later, between closed nodes (`insert_leaf`), gives the tape written in order.
    #[test]
    fn a_leaf_inserted_later_is_the_tape_in_order() {
        let src = vec![b' '; 100];
        let w = Widths::guess(src.len());
        // In order: root(a(x), ",", b(y)).
        let mut o = Writer::new(w, 8).to(target(false), &src);
        let r = o.push(key(1, 0, 0), 0);
        let a = o.push(key(2, 0, 0), 0);
        let x = o.push(key(3, 0, 0), 0);
        o.close(x, 3);
        o.close(a, 3);
        let c = o.push(key(4, 0, 0), 4);
        o.close(c, 5);
        let b = o.push(key(2, 0, 0), 6);
        let y = o.push(key(3, 0, 0), 6);
        o.close(y, 9);
        o.close(b, 9);
        o.close(r, 9);
        o.commit();
        // The comma held, then put in at its place before the root closes.
        let mut l = Writer::new(w, 8).to(target(false), &src);
        let r = l.push(key(1, 0, 0), 0);
        let a = l.push(key(2, 0, 0), 0);
        let x = l.push(key(3, 0, 0), 0);
        l.close(x, 3);
        l.close(a, 3);
        let b = l.push(key(2, 0, 0), 6);
        let y = l.push(key(3, 0, 0), 6);
        l.close(y, 9);
        l.close(b, 9);
        l.insert_leaf(3, key(4, 0, 0), 4, 5);
        l.close(r, 9);
        l.commit();
        let want = tree(&[(1, 0, 9, 6), (2, 0, 3, 2), (3, 0, 3, 1), (4, 4, 5, 1), (2, 6, 9, 2), (3, 6, 9, 1)]);
        assert_eq!(rows(&mut o, false).unwrap(), want);
        assert_eq!(rows(&mut l, false).unwrap(), want);
    }

    /// A parser's writer gives the tree its edits make: a rewind, a node put before its first child, a key changed.
    /// Committed as it goes, the nodes are passed to the format 16 writer's ops before the edits that reach them: a
    /// close, a retag (decision 0434 §2).
    #[test]
    fn a_parsers_writer_finishes_as_its_edits_make_the_tree() {
        let src = vec![b' '; 100];
        let make = |target: Target, commit: bool| {
            let mut l = Writer::new(Widths::guess(src.len()), 8).to(target, &src);
            let r = l.push(key(1, 0, 0), 0);
            let held = l.checkpoint();
            let t = l.push(key(9, 0, 0), 0);
            l.close(t, 1);
            l.rewind(held);
            let x = l.push(key(3, 0, 0), 0);
            l.close(x, 3);
            // An operator found after its left operand: put before it, closed over both operands.
            l.insert(x, key(2, 0, 0), 0);
            let y = l.push(key(3, 0, 0), 6);
            l.close(y, 9);
            if commit {
                l.commit();
            }
            l.close(x, 9);
            l.set_key(x, key(5, 0, 0));
            let c = l.push(key(4, 0, 0), 9);
            l.close(c, 10);
            l.close(r, 10);
            l
        };
        let want = tree(&[(1, 0, 10, 5), (5, 0, 9, 3), (3, 0, 3, 1), (3, 6, 9, 1), (4, 9, 10, 1)]);
        for (z, commit) in [(false, false), (true, false), (false, true), (true, true)] {
            assert_eq!(rows(&mut make(target(z), commit), z).unwrap(), want, "16z {z}, committed {commit}");
        }
        // A writer with no target writes no tape, and says why.
        let e = make(Err("no table".into()), true).finish_16().unwrap().err().expect("no tape");
        assert_eq!(e, "no table");
    }

    /// A format 16 writer's columns hold the window, the nodes since the last commit: a file of many statements
    /// keeps them at their first cells, and its tape is the tree. The parse reads its open ancestors after a commit;
    /// a read of a node given back, or an edit before the window, says the tape is not format 16's (`finish_16`'s
    /// reason; decision 0434 §2).
    #[test]
    fn a_format_16_writers_columns_are_the_window() {
        let statements = 3 * WINDOW / 4;
        let src = vec![b' '; 4 * statements + 1];
        // A module of statements, each an expression statement over two names, committed as it ends.
        let make = |target: Target, misread: bool, misedit: bool| {
            let mut l = Writer::new(Widths::guess(src.len()), 8).to(target, &src);
            let module = l.push(key(1, 0, 0), 0);
            for s in 0..statements {
                let at = (4 * s) as u32;
                let st = l.push(key(2, 0, 0), at);
                let a = l.push(key(3, 0, 0), at);
                l.close(a, at + 1);
                let b = l.push(key(3, 0, 0), at + 2);
                l.close(b, at + 3);
                // The parse reads its open ancestors after the commits: the module's start and key.
                assert_eq!((l.key(module), l.start(module), l.is_open(module)), (key(1, 0, 0), 0, true));
                l.close(st, at + 3);
                l.commit();
                if s == 2 && misread {
                    l.end(st);
                }
                if s == 2 && misedit {
                    l.insert_leaf(st, key(3, 0, 0), at, at);
                }
            }
            l.close(module, src.len() as u32);
            l
        };
        let mut nodes = vec![(1, 0, src.len() as u64, 1 + 3 * statements)];
        for s in 0..statements as u64 {
            nodes.extend([(2, 4 * s, 4 * s + 3, 3), (3, 4 * s, 4 * s + 1, 1), (3, 4 * s + 2, 4 * s + 3, 1)]);
        }
        let want = tree(&nodes);
        // A large file's guess is cut to the window.
        assert_eq!(Writer::new(Widths::guess(1 << 20), 1 << 16).to(target(false), &src).cap, WINDOW);
        for z in [false, true] {
            let mut w = make(target(z), false, false);
            // Made for 8 nodes: the cells it began with hold every statement's.
            assert_eq!(w.cap, MIN_CELLS, "the columns stay at the window");
            assert_eq!(rows(&mut w, z).unwrap(), want, "16z {z}");
            for (misread, misedit, why) in [(true, false, "read after its commit"), (false, true, "before the last commit")] {
                let mut w = make(target(z), misread, misedit);
                let e = w.finish_16().unwrap().err().expect("not format 16's");
                assert!(e.contains(why), "{e}");
            }
        }
    }
}
