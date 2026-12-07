//! A trace's blocks (decision 0736; *0736: Operations* §7 and §10; *Delta-first engine primitives* §11–§12): the
//! run's δ runs, and the layers `consolidate` and `merge` write from them, each layer its own block.
//!
//! **A trace** is one relation's history: a chain of frozen layer blocks, newest first. The host holds only the newest
//! layer's block id. Two states are read (the user, 2026-11-24): the committed chain (before), and the chain with the
//! run's new layer on it (after). The before state stays readable while the next layer is written: that is a new
//! block.
//!
//! **δ runs** (`Runs`, a scratch block): a run's `(row, diff)` pairs as its operations write them, each writer
//! claiming its place with one atomic add (host threads or a GPU's); past the capacity a claim writes nothing and
//! counts what was needed, and the run is redone at that size (shape 12).
//!
//! **A layer** (P§12: "a layer is one `blocks::relation::Relation`: rows added, kills of rows below, its indexes, its
//! partition digests, its statistics"; P§13: `Relation` "Keep"): in its block, a `Relation` whose own rows are the rows
//! the layer added, in the trace's canonical order (its relation records no change: its kills of rows below are
//! `gone`'s); it continues the layer below by that block's id and its descriptor's offset there
//! (`Relation::try_continue_far`), so its ids follow the ones below. Its indexes are the relation's: the row index and a hashed index per `Hash` (`build_indexes`),
//! sorted orders per `Order` (`Relation::add_order`, `blocks::order`'s search), Bloom filters per `Bloom` (in the
//! block). Its statistics are each column's `blocks::sketch` of the state it ends (`Relation::sketches`). Beside it,
//! two small relations: `parts` (each partition it changed: its digest's move and counts) and `gone` (its kills by
//! partition). Its header names the three and is written last: a layer is read only once committed.
//!
//! **Reads** (`relation::View::chain`, P§12's `Version`: `relation::View` generalized from a base and one delta to n
//! layers, one definition): a trace's state at a layer, read in place through a launch's descriptor table, as
//! `bistate::Read`; its change since another state, `bistate::Bistate`, read in the change's size.

use crate::bistate::{ColStats, ColumnIndex, Flips, Since, WordIndex};
// A trace's state and its reads in place: the floor's (`rerail_delta_core::trace`).
pub use rerail_delta_core::trace::{ChainError, ChainFlips, Delta, MAX_BELOW, MAX_LAYERS, Member, ProbeIter, Ranges, Scan, State};
use crate::gens::{BODY_AT, Id, Table, word};
use crate::relation::{Relation, View};

// The shape's words, its bounds and the δ runs block: the floor's one definition (`rerail_delta_core::runs`).
pub use rerail_delta_core::runs::{
    CHANGED_AT, CLAIMED_AT, DIGEST_LO_AT, IndexW, MAX_COLS, MAX_IX, MAX_KEY, NONE, RUNS_MAGIC, RUNS_MAGIC_AT, Runs, RunsHead, ShapeW, begin_runs, clear_runs_index, init_runs, runs_bytes, runs_index, runs_cap, runs_claim_in, runs_set_in,
};
// A layer's format and its reads: the floor's one definition (`rerail_delta_core::layer`).
pub use rerail_delta_core::layer::{
    COMMITTED, ENC_DICT, ENC_OPEN, ENC_PACKED, ENC_RANGED, IX_BLOOM, IX_FENCES, IX_HASH, IX_ORDER, IX_PERM, IX_PRINTS, LAYER_BODY, LAYER_MAGIC, Layer,
    LayerHead, OPEN, OwnRows, RETAIN_RUN, bloom_key, partition_point,
};
use rerail_delta_core::runs::NEEDED_AT;
/// A column's type: its width in the block.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColType {
    I32,
    I64,
}

impl ColType {
    pub fn width(self) -> usize {
        match self {
            ColType::I32 => 4,
            ColType::I64 => 8,
        }
    }
}

/// An index a trace's shape asks for (P§11.2).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum IndexSpec {
    /// A hashed index of the layer's relation: its rows grouped by the key's hash (`Relation`'s buckets).
    Hash(Vec<u16>),
    /// The rows' ids in the key's order (`blocks::order`'s form, given to the relation: `Relation::add_order`), with
    /// fences and prints when asked.
    Order { key: Vec<u16>, fences: bool, prints: bool },
    /// Packed's permutation (`blocks::packed`): an index of the Packed encoding, refused with it.
    Perm(Vec<u16>),
    /// A Bloom filter of the key (`blocks::bloom`), in the layer's block.
    Bloom(Vec<u16>),
}

/// How a trace's layers are stored (P§12): chosen for cost, never changing what the rows are.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Encoding {
    Open,
    Packed,
    Ranged,
    Dict,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Placement {
    RunBlock,
    KeptFile,
    PinnedSlab,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Retention {
    Run,
    Cache,
    History,
}

/// A trace's shape (P§12).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Shape {
    pub columns: Vec<ColType>,
    /// The canonical order: every column once, the partition first.
    pub order: Vec<u16>,
    pub indexes: Vec<IndexSpec>,
    pub partition: Option<u16>,
    /// The columns that hold an id local to the row's partition: a node of its document's tape, which renumbers on any
    /// edit of it (P§9's L9). Such a row is read and written only by an operator of that partition alone (a
    /// single-file wave); what crosses partitions holds symbols, content, paths and values.
    pub local: Vec<u16>,
    /// A recursive relation's level column (0364).
    pub levels: bool,
    pub encoding: Encoding,
    pub placement: Placement,
    pub retention: Retention,
}

impl Shape {
    /// A run's trace of `columns`, sorted in `order`, partitioned by `partition`, stored open in the run's blocks.
    pub fn run(columns: Vec<ColType>, order: Vec<u16>, partition: Option<u16>) -> Shape {
        Shape {
            columns,
            order,
            indexes: Vec::new(),
            partition,
            local: Vec::new(),
            levels: false,
            encoding: Encoding::Open,
            placement: Placement::RunBlock,
            retention: Retention::Run,
        }
    }

    /// The shape with columns `local` holding ids local to the row's partition (L9).
    pub fn with_local(mut self, local: &[u16]) -> Shape {
        self.local = local.to_vec();
        self
    }

    /// The shape as its blocks hold it, or why it cannot be stored. What is not built yet is refused by name.
    pub fn encode(&self) -> Result<ShapeW, String> {
        let a = self.columns.len();
        if a == 0 || a > MAX_COLS {
            return Err(format!("a trace's relation has 1 to {MAX_COLS} columns, not {a}"));
        }
        let mut seen = [false; MAX_COLS];
        if self.order.len() != a || self.order.iter().any(|&c| (c as usize) >= a || std::mem::replace(&mut seen[c as usize], true)) {
            return Err(format!("the canonical order {:?} is not every one of the {a} columns once", self.order));
        }
        if let Some(p) = self.partition
            && self.order[0] != p
        {
            return Err(format!("rows are grouped by partition first (P§11.2): the order starts with column {p}"));
        }
        if let Some(p) = self.partition
            && self.columns[p as usize] != ColType::I32
        {
            return Err(format!("the partition column {p} is a module's or a document's id: 32 bits"));
        }
        // L9: an id local to a partition is a column of a partitioned relation, and not its partition (which names it).
        if let Some(&c) = self.local.iter().find(|&&c| c as usize >= a || self.partition.is_none_or(|p| p == c)) {
            return Err(format!("column {c} holds an id local to its row's partition (L9): the relation is partitioned, by another column, and has it ({a} columns, partition {:?})", self.partition));
        }
        // A recursive relation's level (0364): "a level per row, as a column of its relations", its last, 32 bits, and
        // last in the canonical order, so a key's rows lie together and its probe is a prefix. A rewrite is a kill and
        // an add (0364 §4); consolidate refuses a key live at two levels.
        if self.levels {
            let l = a - 1;
            if a < 2 || self.columns[l] != ColType::I32 || self.order[l] as usize != l || self.partition == Some(l as u16) {
                return Err(format!(
                    "a level column (0364) is the relation's last, 32 bits, last in the canonical order, and not its \
                     partition: column {l} of {:?}, order {:?}",
                    self.columns, self.order
                ));
            }
        }
        // Its layers' own rows: open (the relation's rows chunks), or written once in the fewest bits, read in place:
        // `packed::Packed` (a column an `IntCol`, the smallest of `col`'s), `Dict` (the same, `DICT` taken where
        // smallest: `col::for_reads`), or `ranged::Columns` (a column cut in ranges, each its own encoding).
        let encoding = match self.encoding {
            Encoding::Open => ENC_OPEN,
            Encoding::Packed => ENC_PACKED,
            Encoding::Ranged => ENC_RANGED,
            Encoding::Dict => ENC_DICT,
        };
        // Where its layers' blocks lie: the run's memory, a kept file (`blocks::kept`'s place: the traces'
        // directory, mapped where it lies), or a pinned slab (the device's, read in place).
        let placement = match self.placement {
            Placement::RunBlock => 0,
            Placement::KeptFile => 1,
            Placement::PinnedSlab => 2,
        };
        let retention = match self.retention {
            Retention::Run => RETAIN_RUN,
            Retention::Cache => {
                return Err("a cache is not a trace's layers: it is one state, blocks mutated in place, never frozen \
                            (P§11.3): an operator's cache (delta_exec::cache)"
                    .into());
            }
            Retention::History => {
                return Err("retention History keeps named frontiers, and a trace holds two states: \"no Frontier, at, \
                            between, fork or pins\" (the user's answer, 2026-11-25, in the rebuild plan)"
                    .into());
            }
        };
        if self.indexes.len() > MAX_IX {
            return Err(format!("at most {MAX_IX} indexes beside the canonical order"));
        }
        let mut w = ShapeW {
            arity: a as u32,
            partition: self.partition.map_or(NONE, u32::from),
            levels: u32::from(self.levels),
            encoding,
            placement,
            retention,
            nidx: self.indexes.len() as u32,
            pad: 0,
            types: [0; MAX_COLS],
            order: [0; MAX_COLS],
            indexes: [IndexW { kind: 0, ncols: 0, cols: [0; MAX_KEY] }; MAX_IX],
        };
        for (i, t) in self.columns.iter().enumerate() {
            w.types[i] = (*t == ColType::I64) as u8;
        }
        for (i, &c) in self.order.iter().enumerate() {
            w.order[i] = c as u8;
        }
        for (i, ix) in self.indexes.iter().enumerate() {
            let (kind, key) = match ix {
                IndexSpec::Order { key, fences, prints } => (IX_ORDER | if *fences { IX_FENCES } else { 0 } | if *prints { IX_PRINTS } else { 0 }, key),
                IndexSpec::Perm(key) => {
                    // Packed's permutation (`packed::PIndex`): an index of a packed layer, on one column its order
                    // does not lead.
                    if !matches!(self.encoding, Encoding::Packed | Encoding::Dict) {
                        return Err(format!("index {i}: Perm is packed's permutation (P§12), an index of a Packed or Dict layer"));
                    }
                    if key.len() != 1 || self.order.first() == key.first() {
                        return Err(format!("index {i}: a permutation is on one column the order does not lead, not {key:?}"));
                    }
                    (IX_PERM, key)
                }
                IndexSpec::Hash(key) => (IX_HASH, key),
                IndexSpec::Bloom(key) => (IX_BLOOM, key),
            };
            if key.is_empty() || key.len() > MAX_KEY || key.iter().any(|&c| c as usize >= a) {
                return Err(format!("index {i}'s key {key:?}"));
            }
            w.indexes[i].kind = kind;
            w.indexes[i].ncols = key.len() as u32;
            for (j, &c) in key.iter().enumerate() {
                w.indexes[i].cols[j] = c as u8;
            }
        }
        Ok(w)
    }
}

/// A Bloom filter's words for `n` keys: about ten bits a key, a power of two.
pub fn bloom_words(n: usize) -> usize {
    (n * 10).div_ceil(64).max(1).next_power_of_two()
}

/// The run's writers of a δ runs block: each push claims its place with one atomic add, then writes its cells. Many
/// writers share one write pin (host threads, or a GPU's); none takes a lock.
pub struct RunsW<'a> {
    pin: &'a crate::region::BlockPin,
    head: RunsHead,
}

impl<'a> RunsW<'a> {
    /// The writers of the runs block `pin` holds, pinned to write.
    pub fn new(pin: &'a crate::region::BlockPin) -> RunsW<'a> {
        assert!(pin.writes(), "a runs block is written through a write pin");
        let head: RunsHead = word(pin.bytes(), BODY_AT);
        assert_eq!(head.magic, RUNS_MAGIC, "a runs block");
        RunsW { pin, head }
    }

    /// Adds `row` with `diff`: its place, or `None` past the capacity (counted as needed).
    pub fn push(&self, row: &[i64], diff: i32) -> Option<u32> {
        use std::sync::atomic::{AtomicI64, AtomicU32, Ordering::Relaxed};
        let s = &self.head.shape;
        assert_eq!(row.len(), s.arity(), "a row of the trace's arity");
        let i = self.pin.atomics::<AtomicU32>(CLAIMED_AT, 1).expect("a write pin")[0].fetch_add(1, Relaxed);
        if i >= self.head.cap {
            self.pin.atomics::<AtomicU32>(NEEDED_AT, 1).expect("a write pin")[0].fetch_add(1, Relaxed);
            return None;
        }
        for (c, &v) in row.iter().enumerate() {
            let at = self.head.col_at[c] as usize;
            if s.width(c) == 8 {
                self.pin.atomics::<AtomicI64>(at + 8 * i as usize, 1).expect("a write pin")[0].store(v, Relaxed);
            } else {
                let v = i32::try_from(v).unwrap_or_else(|_| panic!("column {c} holds 32 bits: {v}"));
                self.pin.atomics::<AtomicU32>(at + 4 * i as usize, 1).expect("a write pin")[0].store(v as u32, Relaxed);
            }
        }
        self.pin.atomics::<AtomicU32>(self.head.diff_at as usize + 4 * i as usize, 1).expect("a write pin")[0].store(diff as u32, Relaxed);
        self.index(i, row, diff);
        Some(i)
    }

    /// Place `i`'s cell in column `c`, as another writer left it.
    fn cell(&self, i: u32, c: usize) -> i64 {
        use std::sync::atomic::{AtomicI64, AtomicU32, Ordering::Relaxed};
        let at = self.head.col_at[c] as usize;
        if self.head.shape.width(c) == 8 {
            self.pin.atomics::<AtomicI64>(at + 8 * i as usize, 1).expect("a write pin")[0].load(Relaxed)
        } else {
            i64::from(self.pin.atomics::<AtomicU32>(at + 4 * i as usize, 1).expect("a write pin")[0].load(Relaxed) as i32)
        }
    }

    /// Place `i`'s value indexed (AD-004), as `runs_set_in` indexes it, by atomics: its cells written before its key
    /// is taken (a fence), its slot claimed by compare-and-swap, a slot another place holds compared by that place's
    /// cells, its diff added to the slot's net, its digest's move added to the block's (the low word's carry into the
    /// high one).
    fn index(&self, i: u32, row: &[i64], diff: i32) {
        use std::sync::atomic::{AtomicU32, Ordering::{Relaxed, SeqCst}, fence};
        let h = &self.head;
        let word = |at: usize| &self.pin.atomics::<AtomicU32>(at, 1).expect("a write pin")[0];
        fence(SeqCst);
        let d = rerail_delta_core::hash::row_digest(row.iter().copied());
        let same = |p: u32| {
            fence(SeqCst);
            (0..row.len()).all(|c| self.cell(p, c) == row[c])
        };
        let mask = h.mask as usize;
        let mut s = (d as usize) & mask;
        let first = loop {
            let key = word(h.keys_at as usize + 4 * s);
            let cur = match key.load(Relaxed) {
                0 => match key.compare_exchange(0, i + 1, SeqCst, SeqCst) {
                    Ok(_) => break true,
                    Err(seen) => seen,
                },
                k => k,
            };
            if same(cur - 1) {
                break false;
            }
            s = (s + 1) & mask;
        };
        // The value's first place, linked into its key's bucket on each key column (`RunsHead::kix_at`).
        if first {
            for (c, &kix) in h.kix_at.iter().enumerate().take(row.len()) {
                if kix != 0 {
                    let b = kix as usize + 4 * rerail_delta_core::runs::key_slot(row[c], h.mask);
                    let old = word(b).swap(i + 1, Relaxed);
                    word(rerail_delta_core::runs::key_next_at(kix, h.mask) as usize + 4 * i as usize).store(old, Relaxed);
                }
            }
        }
        word(h.slot_at as usize + 4 * i as usize).store(s as u32, Relaxed);
        word(rerail_delta_core::runs::INDEXED_AT).fetch_max(i + 1, Relaxed);
        // Its row's bounds, a row added: each word's min or max taken only when it moves it.
        if diff > 0 {
            for (c, &v) in row.iter().enumerate() {
                let (lo, hi) = rerail_delta_core::runs::bound_words(v, h.shape.width(c));
                let at = rerail_delta_core::runs::BOUNDS_AT + 16 * c;
                for (j, x, min) in [(0, lo, true), (1, lo, false), (2, hi, true), (3, hi, false)] {
                    let w = word(at + 4 * j);
                    let cur = w.load(Relaxed);
                    if min && x < cur {
                        w.fetch_min(x, Relaxed);
                    } else if !min && x > cur {
                        w.fetch_max(x, Relaxed);
                    }
                }
            }
        }
        let was = word(h.nets_at as usize + 4 * s).fetch_add(diff as u32, Relaxed) as i32;
        word(rerail_delta_core::runs::CHANGED_AT).fetch_add(rerail_delta_core::runs::changed_by(was, diff) as u32, Relaxed);
        let g = rerail_delta_core::runs::pair_digest(d, diff);
        let lo = word(rerail_delta_core::runs::DIGEST_LO_AT).fetch_add(g as u32, Relaxed);
        let carry = u32::from(lo.checked_add(g as u32).is_none());
        word(rerail_delta_core::runs::DIGEST_HI_AT).fetch_add(((g >> 32) as u32).wrapping_add(carry), Relaxed);
    }
}

// ---- layers -------------------------------------------------------------------------------------------------------

/// A splitmix64 step: a shuffle's and a test's random numbers.
pub fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// The bytes a layer block keeps room for past its body, for `n` rows of `shape`: its relations' chunks (each a power
/// of two, rows growing by doubling), their indexes and orders, its Bloom filters and its sketches.
pub fn layer_room(shape: &ShapeW, n: usize) -> usize {
    let a = shape.arity();
    let width: usize = (0..a).map(|c| shape.width(c)).sum();
    (1 << 20) + n * (4 * width + 32 * (MAX_IX + 2) + 4 * 24) + a * (64 << 10)
}

/// The `Spec::min_log` that holds `n` rows in one chunk: the first group's quarter (`rows::chunk_of`).
fn one_chunk(n: usize) -> u32 {
    (n.max(1).next_power_of_two().trailing_zeros() + 2).max(crate::rows::MIN_LOG)
}

/// A layer relation's spec, fixed (no heap: the phases that write a layer hold it on their stack, `layer_write`): its
/// columns' widths, its sort column, its hashed indexes' keys, and the chunk size that holds its rows.
#[derive(Clone, Copy, Debug)]
pub struct LayerSpec {
    widths: [u32; MAX_COLS],
    arity: usize,
    sort: Option<u16>,
    keys: [[u16; MAX_KEY]; MAX_IX + 1],
    key_len: [usize; MAX_IX + 1],
    nkeys: usize,
    min_log: u32,
}

impl LayerSpec {
    fn of(widths: &[u32], sort: Option<u16>, n: usize) -> LayerSpec {
        let mut w = [0; MAX_COLS];
        // The layer's column widths, its spec.
        w[..widths.len()].copy_from_slice(widths);
        LayerSpec { widths: w, arity: widths.len(), sort, keys: [[0; MAX_KEY]; MAX_IX + 1], key_len: [0; MAX_IX + 1], nkeys: 0, min_log: one_chunk(n) }
    }

    fn push_key(&mut self, key: impl Iterator<Item = u16>) {
        let k = self.nkeys;
        for (j, c) in key.enumerate() {
            self.keys[k][j] = c;
            self.key_len[k] = j + 1;
        }
        self.nkeys += 1;
    }

    /// The layer's rows: the shape's columns at their widths, sorted on its canonical order's first column (the
    /// partition, when it has one; its rows written in the whole order, which the sort keeps), a hashed index for each
    /// `Hash` index (P§11.2), and its row index (every column: the next layer finds a row's live copy by it). Room for
    /// `n` rows in one chunk.
    pub fn rows(shape: &ShapeW, n: usize) -> LayerSpec {
        let a = shape.arity();
        let widths: [u32; MAX_COLS] = core::array::from_fn(|c| if c < a { col_width(if shape.width(c) == 8 { ColType::I64 } else { ColType::I32 }) } else { 0 });
        let mut s = LayerSpec::of(&widths[..a], Some(u16::from(shape.order()[0])), n);
        for x in (0..shape.nidx as usize).filter(|&x| shape.index_kind(x) & IX_HASH != 0) {
            s.push_key(shape.index_key(x).iter().map(|&c| u16::from(c)));
        }
        let every = |k: &[u16]| k.len() == a && k.iter().enumerate().all(|(j, &c)| c as usize == j);
        if a <= MAX_KEY && !(0..s.nkeys).any(|k| every(s.key(k))) {
            s.push_key(0..a as u16);
        }
        s
    }

    /// `parts`: the partition (signed 32 bits), its digest's move, rows added, rows gone, its first own row's place
    /// among the layer's, its first kill's place in `gone`; sorted on the partition.
    pub fn parts(n: usize) -> LayerSpec {
        LayerSpec::of(&[crate::rows::I32, 8, 4, 4, 4, 4], Some(0), n)
    }

    /// `gone`: the partition, the id killed; sorted on the partition, in one chunk (a partition's ids are a slice).
    pub fn gone(n: usize) -> LayerSpec {
        LayerSpec::of(&[crate::rows::I32, 4], Some(0), n)
    }

    /// Its columns, as a relation is made with them.
    pub fn cols(&self) -> crate::relation::Cols<'_> {
        crate::relation::Cols { widths: &self.widths[..self.arity], sort: self.sort, min_log: self.min_log }
    }

    pub fn sort(&self) -> Option<u16> {
        self.sort
    }

    /// Its hashed indexes' count, and index `x`'s key.
    pub fn nkeys(&self) -> usize {
        self.nkeys
    }

    pub fn key(&self, x: usize) -> &[u16] {
        &self.keys[x][..self.key_len[x]]
    }
}

/// A column type's width in a relation's spec: a signed 32-bit column's `rows::I32`.
fn col_width(t: ColType) -> u32 {
    match t {
        ColType::I32 => crate::rows::I32,
        ColType::I64 => 8,
    }
}

/// A layer being written's own rows in its block: blocks' own, over the floor's `OwnRows`.
pub trait OwnRowsIn<'a> {
    fn in_block(block: &'a crate::block::Block, head: &LayerHead, rows: &'a Relation) -> OwnRows<'a>;
}

impl<'a> OwnRowsIn<'a> for OwnRows<'a> {
    /// A layer being written's own rows, in its block (its writer's phases after the rows are written or encoded).
    fn in_block(block: &'a crate::block::Block, head: &LayerHead, rows: &'a Relation) -> OwnRows<'a> {
        let start = rows.base_rows;
        let at = head.enc as usize;
        if at == 0 || head.shape.encoding == ENC_OPEN {
            return OwnRows::Open(rows);
        }
        assert!(at.is_multiple_of(8) && block.holds(block.ptr::<u8>(at)), "a layer's encoded rows lie in its block");
        // SAFETY: laid out at `at` of the block by `layer_write::encode_open`; read after its columns are written.
        unsafe {
            match head.shape.encoding {
                ENC_RANGED => OwnRows::Ranged { cols: &*block.ptr::<crate::ranged::Columns>(at), start },
                _ => OwnRows::Packed { p: &*block.ptr::<crate::packed::Packed>(at), start },
            }
        }
    }
}

/// A layer's rows as a packer reads them (`packed::RowsIn`): row `r` is own row `start + r`.
impl crate::packed::RowsIn for OwnRows<'_> {
    fn n(&self) -> usize {
        OwnRows::n(self) as usize
    }
    fn arity(&self) -> usize {
        match *self {
            OwnRows::Open(r) => r.arity as usize,
            OwnRows::Packed { p, .. } => p.arity as usize,
            OwnRows::Ranged { cols, .. } => cols.arity as usize,
        }
    }
    fn get(&self, r: usize, c: usize) -> i64 {
        OwnRows::get(self, self.start() + r as u32, c)
    }
}

/// A trace's state (`relation::View::chain`; P§12's `Version`, "its View generalized from a base and one delta to n
/// layers"): the floor's `trace::State`, which reads its chain of layers in place through the launch's descriptor
/// table, held by the view; its reads are the floor's.
impl<'a> View<'a> {
    /// The state at layer `head` (`None`: the empty state, of `arity` columns), its layers reached through `table`,
    /// each checked once (`trace::State::chain`).
    pub fn chain(table: &'a Table<'a>, head: Option<Id>, arity: usize) -> Result<View<'a>, String> {
        let s = State::chain(table, head, arity).map_err(|e| e.to_string())?;
        // A delta head (AD-004) has no relation: its state is named by its head.
        let top = head.and_then(|h| s.member(h).layer().map(|l| l.rows));
        Ok(View { base: None, top, arity: arity as u32, chain: Some(s) })
    }

    /// Its state, a trace's.
    pub fn state(&self) -> State<'a> {
        self.chain.expect("a trace's state")
    }

    /// Layer `id`, checked when the state was made.
    pub fn layer(&self, id: Id) -> Layer<'a> {
        self.state().layer(id)
    }

    /// Its layers, newest first, with their block ids.
    pub fn layers(&self) -> impl Iterator<Item = (Id, Layer<'a>)> + use<'a> {
        self.state().layers()
    }

    pub(crate) fn chain_end(&self) -> u32 {
        self.state().end()
    }

    pub(crate) fn chain_get(&self, id: u32, c: usize) -> i64 {
        self.state().get(id, c)
    }

    pub(crate) fn chain_live(&self, id: u32) -> bool {
        self.state().live(id)
    }

    pub(crate) fn chain_live_word(&self, w: WordIndex) -> u64 {
        self.state().live_word(w)
    }

    pub(crate) fn chain_since(&self) -> Option<Since<'a>> {
        self.state().since()
    }

    pub(crate) fn chain_flips_since(&self, before: Option<&View<'a>>) -> Option<Flips<'a>> {
        let b = before.and_then(|b| b.chain);
        self.state().flips_since(b.as_ref()).map(Flips::chain)
    }

    pub(crate) fn chain_new_ranges(&self, before: Option<&View<'a>>) -> Option<Ranges> {
        let b = before.and_then(|b| b.chain);
        self.state().new_ranges(b.as_ref())
    }

    pub(crate) fn chain_exact_counts_since(&self, before: Option<&View<'a>>) -> Option<(usize, usize)> {
        let b = before.and_then(|b| b.chain);
        self.state().exact_counts_since(b.as_ref())
    }

    pub(crate) fn chain_partition(&self) -> Option<ColumnIndex> {
        self.state().partition()
    }

    /// The state's statistics, from its layers; a partition's (or the empty state's) from its rows.
    pub(crate) fn chain_stats(&self, c: ColumnIndex) -> ColStats {
        self.state().stats(c).unwrap_or_else(|| crate::bistate::stats_of(self, c))
    }

    pub(crate) fn chain_matching(&self, cols: &[ColumnIndex], key: &[i64]) -> ProbeIter<'a> {
        self.state().matching(cols, key)
    }

    /// An upper bound on the rows `Read::matching(cols, key)` gives, from the indexes alone (`State::matching_bound`;
    /// a relation that is no trace's state: its rows, the scan it is probed by).
    pub fn matching_bound(&self, cols: &[ColumnIndex], key: &[i64]) -> u32 {
        if self.is_chain() { self.state().matching_bound(cols, key) } else { self.total() }
    }

    pub(crate) fn chain_scan(&self) -> Scan<'a> {
        self.state().scan()
    }

    pub(crate) fn chain_changed_parts_since(&self, before: Option<&View<'a>>, out: &mut dyn FnMut(i64)) -> bool {
        let b = before.and_then(|b| b.chain);
        self.state().changed_parts_since(b.as_ref(), out)
    }
}

/// Wrapping-sum row hash used by `LayerHead::digest` and `LayerHead::state_digest`.
#[inline]
pub fn row_digest(cells: impl IntoIterator<Item = i64>) -> u64 {
    rerail_delta_core::hash::row_digest(cells.into_iter())
}

/// Writes a single-layer committed `Layer` block (decision 0736, `Encoding::Open`) from `n` rows accessed via
/// `get_cell(row, col)`.
///
/// - When `path` is `Some(p)`, writes to a sibling temporary file, freezes (truncating to exact used bytes), and
///   atomically renames to `p` (`Placement::KeptFile`).
/// - When `path` is `None`, allocates an anonymous block and freezes it in memory (`Placement::RunBlock`).
/// - When `already_sorted` is `false`, sorts row indices into `shape.order` (which starts with `shape.partition` if
///   partitioned) and deduplicates identical adjacent rows so the layer obeys canonical set semantics.
/// - Populates `parts(part, digest, added, gone=0, first, kills_at=0)`, column `ColStats`, column `SketchW` sketches,
///   `head.digest`/`head.state_digest`, and (when `build_indexes` is `true`) every `Hash`, `Order`, and `Bloom` index
///   declared on `shape`.
pub fn write_open_layer(
    path: Option<&std::path::Path>,
    shape: &Shape,
    n: usize,
    already_sorted: bool,
    build_indexes: bool,
    get_cell: &(impl Fn(usize, usize) -> i64 + Sync),
) -> Result<crate::block::Frozen, String> {
    use crate::block::{Block, PAGE, kind};
    use crate::bloom::BloomW;
    use crate::relation::{RelationW, layer_write};
    use rerail_delta_core::hash::row_digest;
    use rerail_delta_core::pod::set_word;
    use std::sync::Arc;
    use std::sync::atomic::Ordering::Relaxed;

    if shape.encoding != Encoding::Open {
        return Err(format!("write_open_layer requires Encoding::Open, got {:?}", shape.encoding));
    }
    let shape_w = shape.encode()?;
    let arity = shape.columns.len();
    let order_cols = &shape.order;
    let part_col = shape.partition.map(usize::from);

    // Order (and deduplicate when unsorted) row indices into `shape.order`.
    let row_ids: Option<Vec<u32>> = if already_sorted || n <= 1 {
        None
    } else {
        let mut ids: Vec<u32> = (0..n as u32).collect();
        ids.sort_unstable_by(|&a, &b| {
            for &c in order_cols {
                let c = c as usize;
                match get_cell(a as usize, c).cmp(&get_cell(b as usize, c)) {
                    std::cmp::Ordering::Equal => {}
                    ord => return ord,
                }
            }
            std::cmp::Ordering::Equal
        });
        ids.dedup_by(|a, b| (0..arity).all(|c| get_cell(*a as usize, c) == get_cell(*b as usize, c)));
        Some(ids)
    };
    let live_n = row_ids.as_ref().map_or(n, Vec::len);
    let src_row = |i: usize| -> usize { row_ids.as_ref().map_or(i, |ids| ids[i] as usize) };

    // Pre-scan partition runs `(part, digest, added, first)` in canonical order.
    let mut part_entries: Vec<(i64, u64, u32, u32)> = Vec::new();
    if live_n > 0 {
        if let Some(pc) = part_col {
            let mut cur_part = get_cell(src_row(0), pc);
            let mut cur_first = 0u32;
            let mut cur_added = 0u32;
            let mut cur_digest = 0u64;
            for i in 0..live_n {
                let r = src_row(i);
                let p = get_cell(r, pc);
                if p != cur_part {
                    part_entries.push((cur_part, cur_digest, cur_added, cur_first));
                    cur_part = p;
                    cur_first = i as u32;
                    cur_added = 0;
                    cur_digest = 0;
                }
                let d = row_digest((0..arity).map(|c| get_cell(r, c)));
                cur_digest = cur_digest.wrapping_add(d);
                cur_added += 1;
            }
            part_entries.push((cur_part, cur_digest, cur_added, cur_first));
        } else {
            let mut total_digest = 0u64;
            for i in 0..live_n {
                let r = src_row(i);
                total_digest = total_digest.wrapping_add(row_digest((0..arity).map(|c| get_cell(r, c))));
            }
            part_entries.push((0, total_digest, live_n as u32, 0));
        }
    }
    let n_parts = part_entries.len();

    // Size block generously; `Block::freeze()` trims the mapping/file to exact used bytes.
    let width_bytes: usize = (0..arity).map(|c| shape_w.width(c)).sum();
    let row_chunk_bytes = live_n.max(1).next_power_of_two() * width_bytes.max(8) * 2;
    let index_bytes = if build_indexes {
        layer_room(&shape_w, live_n)
    } else {
        (1 << 20) + n_parts * 64 + arity * (64 << 10)
    };
    let reserved = (BODY_AT + LAYER_BODY + row_chunk_bytes + index_bytes + PAGE).next_multiple_of(PAGE);

    let tmp_path = path.map(|p| {
        let mut name = p.file_name().unwrap_or_default().to_os_string();
        name.push(format!(".tmp.{}.{:?}", std::process::id(), std::thread::current().id()));
        p.with_file_name(name)
    });
    if let Some(p) = path
        && let Some(parent) = p.parent()
    {
        crate::mapped::make_folder(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let block = match &tmp_path {
        Some(tmp) => Block::file(tmp, kind::FACTS, reserved).map_err(|e| format!("{}: {e}", tmp.display()))?,
        None => Block::anon(kind::FACTS, reserved),
    };
    // Reserve reference table and `LayerHead` body exactly as `delta_exec::Directory::adopt_new`.
    let (refs, fresh_refs) = block.try_alloc_fresh(BODY_AT - crate::gens::REFS_AT, 64).ok_or("layer block: no room for reference table")?;
    assert_eq!(refs, crate::gens::REFS_AT);
    let (body_at, fresh_body) = block.try_alloc_fresh(LAYER_BODY, 64).ok_or("layer block: no room for LayerHead")?;
    assert_eq!(body_at, BODY_AT);
    unsafe {
        block.zero_where_used(refs, BODY_AT - crate::gens::REFS_AT, fresh_refs);
        block.zero_where_used(body_at, LAYER_BODY, fresh_body);
    }

    let block = Arc::new(block);
    let mut blooms = [0u64; MAX_IX];
    {
        let mut pin = crate::region::pin_block(&block, "write_open_layer", true)?;
        let rp = layer_write::Part::Rows(shape_w);
        let rows_rel = layer_write::create(&block, rp, live_n, None).ok_or("layer block: no room for rows relation")?;
        let parts_rel = layer_write::create(&block, layer_write::Part::Parts, n_parts, None).ok_or("layer block: no room for parts relation")?;
        let gone_rel = layer_write::create(&block, layer_write::Part::Gone, 0, None).ok_or("layer block: no room for gone relation")?;
        if !layer_write::open_part(&mut pin, rows_rel, rp, live_n, true)
            || !layer_write::open_part(&mut pin, parts_rel, layer_write::Part::Parts, n_parts, false)
            || !layer_write::open_part(&mut pin, gone_rel, layer_write::Part::Gone, 0, false)
        {
            return Err("layer block: no room for freeze directories".into());
        }
        rows_rel.claim_own(&mut pin, live_n as u32).ok_or("layer block: no room for rows data")?;
        parts_rel.claim_own(&mut pin, n_parts as u32).ok_or("layer block: no room for parts data")?;
        gone_rel.claim_own(&mut pin, 0).ok_or("layer block: no room for gone data")?;

        for i in 0..live_n {
            let r = src_row(i);
            for c in 0..arity {
                rows_rel.put_own(&mut pin, i as u32, c, get_cell(r, c));
            }
        }
        for (pi, &(part, digest, added, first)) in part_entries.iter().enumerate() {
            let id = pi as u32;
            parts_rel.put_own(&mut pin, id, 0, part);
            parts_rel.put_own(&mut pin, id, 1, digest as i64);
            parts_rel.put_own(&mut pin, id, 2, i64::from(added));
            parts_rel.put_own(&mut pin, id, 3, 0);
            parts_rel.put_own(&mut pin, id, 4, i64::from(first));
            parts_rel.put_own(&mut pin, id, 5, 0);
        }

        let own = OwnRows::Open(rows_rel);
        for c in 0..arity {
            layer_write::stat(&mut pin, rows_rel, c, &own);
        }
        let parts_own = OwnRows::Open(parts_rel);
        for c in 0..6 {
            layer_write::stat(&mut pin, parts_rel, c, &parts_own);
        }

        if build_indexes {
            let spec = LayerSpec::rows(&shape_w, live_n);
            let scratch_bytes = (live_n * 32 + (1 << 20)).max(2 << 20);
            let mut scratch_mem = vec![0u8; scratch_bytes];
            for x in 0..spec.nkeys() {
                crate::scratch::Scratch::lend(&mut scratch_mem, |s| {
                    layer_write::index_part(&mut pin, rows_rel, rp, live_n, x, s, &own);
                });
            }
            layer_write::seal_part(&mut pin, rows_rel, rp, live_n as u32);
        } else {
            // Seal with 0 hash indexes (all directories zeroed; `Layer::new` and `InBlock` read directly).
            layer_write::seal_part(&mut pin, rows_rel, rp, live_n as u32);
            rows_rel.nindex.store(0, Relaxed);
        }
        layer_write::seal_part(&mut pin, parts_rel, layer_write::Part::Parts, n_parts as u32);
        layer_write::seal_part(&mut pin, gone_rel, layer_write::Part::Gone, 0);

        if build_indexes {
            let scratch_bytes = (live_n * 16 + (1 << 20)).max(2 << 20);
            let mut scratch_mem = vec![0u8; scratch_bytes];
            for (x, bloom_slot) in blooms.iter_mut().enumerate().take(shape_w.nidx as usize) {
                let (ix_kind, key) = (shape_w.index_kind(x), shape_w.index_key(x));
                let cols: Vec<u16> = key.iter().map(|&c| u16::from(c)).collect();
                if ix_kind & IX_BLOOM != 0 {
                    let at = crate::bloom::Bloom::try_create(&block, bloom_words(live_n)).ok_or("layer block: no room for bloom")?;
                    let b = crate::bloom::Bloom::in_block(&block, at).ok_or("layer block: bloom")?;
                    for id in own.ids() {
                        b.add_hashed(crate::bloom::hash(bloom_key(cols.iter().map(|&c| own.get(id, c as usize)))));
                    }
                    *bloom_slot = at as u64;
                } else if ix_kind & IX_ORDER != 0 {
                    crate::scratch::Scratch::lend(&mut scratch_mem, |s| {
                        let ids: &mut [u32] = s.take(live_n);
                        for (k, id) in own.ids().enumerate() {
                            ids[k] = id;
                        }
                        ids.sort_unstable_by(|&p, &q| {
                            cols.iter()
                                .map(|&c| own.get(p, c as usize))
                                .cmp(cols.iter().map(|&c| own.get(q, c as usize)))
                                .then(p.cmp(&q))
                        });
                        let fences: &mut [i64] = s.take(if ix_kind & IX_FENCES != 0 { live_n.div_ceil(crate::order::FENCE) } else { 0 });
                        for (f, &id) in fences.iter_mut().zip(ids.iter().step_by(crate::order::FENCE)) {
                            *f = own.get(id, cols[0] as usize);
                        }
                        let prints: &mut [u8] = s.take(if ix_kind & IX_PRINTS != 0 { live_n } else { 0 });
                        for (p, &id) in prints.iter_mut().zip(ids.iter()) {
                            *p = rerail_delta_core::order::print_vals(cols.iter().map(|&c| own.get(id, c as usize)));
                        }
                        rows_rel.add_order(&mut pin, &cols, ids, fences, prints).expect("layer block: room for order");
                    });
                }
            }
        }

        // Write column sketches so `LayerSource::statistics()` is O(1).
        let mut work = vec![0u64; rerail_delta_core::sketch::WORK_BYTES.div_ceil(8)];
        let work_bytes = unsafe { std::slice::from_raw_parts_mut(work.as_mut_ptr().cast::<u8>(), work.len() * 8) };
        for c in 0..arity {
            work_bytes.fill(0);
            let mut added = own.ids().map(|id| own.get(id, c));
            let mut removed = std::iter::empty::<i64>();
            if !layer_write::sketch_change(&mut pin, rows_rel, c, None, &mut added, &mut removed, work_bytes) {
                return Err("layer block: no room for column sketch".into());
            }
        }

        let at = |r: &Relation| block.offset_of(std::ptr::from_ref(r));
        let mut head = LayerHead::open(shape_w, at(rows_rel), at(parts_rel), at(gone_rel));
        head.added = live_n as u32;
        head.ngone = 0;
        head.nparts = n_parts as u32;
        head.digest = part_entries.iter().fold(0u64, |d, &(_, pd, _, _)| d.wrapping_add(pd));
        head.state_digest = head.digest;
        head.blooms = blooms;
        set_word(pin.bytes_mut().ok_or("layer block: write pin")?, BODY_AT, head);
        head.commit(pin.bytes_mut().ok_or("layer block: write pin")?);
    }

    let block = Arc::try_unwrap(block).map_err(|_| "layer block still held at freeze".to_string())?;
    let frozen = block.freeze();
    if let (Some(tmp), Some(final_path)) = (&tmp_path, path) {
        #[cfg(windows)]
        {
            // On Windows, `frozen` still holds an open file handle and `MapViewOfFile` on `tmp` (and `freeze`
            // marked it read-only), so `std::fs::rename` fails with `ERROR_ACCESS_DENIED` while `frozen` is alive
            // or if `final_path` is read-only. Drop `frozen` first to close the handle/view, clear read-only on an
            // existing destination, rename `tmp -> final_path`, and re-open `final_path` read-only.
            drop(frozen);
            if let Ok(meta) = std::fs::metadata(final_path)
                && meta.permissions().readonly()
            {
                let mut perms = meta.permissions();
                perms.set_readonly(false);
                let _ = std::fs::set_permissions(final_path, perms);
            }
            if let Err(e) = std::fs::rename(tmp, final_path) {
                if let Ok(meta) = std::fs::metadata(tmp) {
                    let mut perms = meta.permissions();
                    perms.set_readonly(false);
                    let _ = std::fs::set_permissions(tmp, perms);
                }
                let _ = std::fs::remove_file(tmp);
                return Err(format!("rename {} -> {}: {e}", tmp.display(), final_path.display()));
            }
            return Block::open_file(final_path, kind::FACTS);
        }
        #[cfg(not(windows))]
        std::fs::rename(tmp, final_path).map_err(|e| format!("rename {} -> {}: {e}", tmp.display(), final_path.display()))?;
    }
    Ok(frozen)
}
