//! Cone-local and head working relations (`LocalRel`, `LocalRels`): flat columnar storage directly on
//! `facts_base::Rows` (blocks) with hash deduplication, consumer-demanded key-led / hash-led orders, and
//! round-by-round `lo..hi` delta tracking for semi-naive recursion (no delta tables, no sketches, no store entries).
//!
//! - `HeadRole::Streamed` heads never allocate a `LocalRel` (they stream chunk-to-chunk directly into their consumer).
//! - `HeadRole::Local` heads live here for the duration of a cone (diamonds, internal recursion) and are dropped when
//!   the cone finishes.
//! - `HeadRole::Exit` heads freeze zero-copy via `into_held` and are handed to `RunAt::publish_exit`.

use std::cmp::Ordering;
use std::sync::Arc;

use rerail_blocks::block::{Block, kind as block_kind};
use rerail_blocks::order::Laid;
use rerail_blocks::vector::Vector;
use rerail_logic_core::code_rule_dsl::facts::rows::{Life, Part, Rows};

use crate::plan_at::held::HeldRel;
use crate::{HeadInfo, HeadRole, Lattice};

/// The lattice top constant matching `rerail_run::code_rule_dsl::logic::native::TOP` (`1 << 62`).
const LAT_TOP: i64 = 4611686018427387904;

/// Built-in lattice join operations (S8) supported in `LocalRel` without setfix code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LatticeOp {
    Min,
    Max,
    BitOr,
    BitAnd,
    ShortlexMin,
}

impl LatticeOp {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "min" | "int_min" => Some(LatticeOp::Min),
            "max" | "int_max" => Some(LatticeOp::Max),
            "bitor" | "or" | "bit_or" => Some(LatticeOp::BitOr),
            "bitand" | "and" | "bit_and" => Some(LatticeOp::BitAnd),
            "shortlex_min" => Some(LatticeOp::ShortlexMin),
            _ => None,
        }
    }

    #[inline]
    fn top(self) -> i64 {
        match self {
            LatticeOp::Min => -LAT_TOP,
            LatticeOp::Max => LAT_TOP,
            LatticeOp::BitOr => -1,
            LatticeOp::BitAnd => 0,
            LatticeOp::ShortlexMin => LAT_TOP,
        }
    }

    #[inline]
    fn join(self, old: i64, new: i64, text_of: &dyn Fn(i64) -> String) -> i64 {
        match self {
            LatticeOp::Min => old.min(new),
            LatticeOp::Max => old.max(new),
            LatticeOp::BitOr => old | new,
            LatticeOp::BitAnd => old & new,
            LatticeOp::ShortlexMin => {
                if old == LAT_TOP || new == LAT_TOP {
                    return LAT_TOP;
                }
                let a = text_of(old);
                let b = text_of(new);
                match a.chars().count().cmp(&b.chars().count()).then_with(|| a.as_bytes().cmp(b.as_bytes())) {
                    Ordering::Greater => new,
                    _ => old,
                }
            }
        }
    }

    #[inline]
    fn widen_val(self, old: i64, new: i64) -> i64 {
        match self {
            LatticeOp::Min => if new < old { -LAT_TOP } else { new },
            LatticeOp::Max => if new > old { LAT_TOP } else { new },
            LatticeOp::BitOr => -1,
            LatticeOp::BitAnd => 0,
            LatticeOp::ShortlexMin => new,
        }
    }
}

/// Per-key lattice state on a `LocalRel` (append-only: superseded rows are marked dead in `LocalRel::dead`).
struct LatticeState {
    keys: usize,
    op: LatticeOp,
    widen: Option<u32>,
    /// Key hash -> active row ids (usually length 1).
    by_key: std::collections::HashMap<u64, Vec<u32>>,
    /// Per-row change count (indexed by row id) for widening.
    changes: Vec<u32>,
}

/// Open-addressed deduplication table for a `LocalRel`, matching `join_site::head::Seen`'s 64-bit hash
/// (`rerail_blocks::SEED` + `mix`).
#[derive(Default)]
struct Dedup {
    table: Vec<u64>,
    n: usize,
}

impl Dedup {
    #[inline(always)]
    fn hash_row(row: &[i64]) -> u64 {
        match row.len() {
            1 => rerail_blocks::mix(rerail_blocks::SEED, row[0]),
            2 => rerail_blocks::mix(rerail_blocks::mix(rerail_blocks::SEED, row[0]), row[1]),
            3 => rerail_blocks::mix(
                rerail_blocks::mix(rerail_blocks::mix(rerail_blocks::SEED, row[0]), row[1]),
                row[2],
            ),
            4 => rerail_blocks::mix(
                rerail_blocks::mix(
                    rerail_blocks::mix(rerail_blocks::mix(rerail_blocks::SEED, row[0]), row[1]),
                    row[2],
                ),
                row[3],
            ),
            _ => row.iter().copied().fold(rerail_blocks::SEED, rerail_blocks::mix),
        }
    }

    #[inline(always)]
    fn place(tag: u64) -> usize {
        (tag.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 32) as usize
    }

    #[inline]
    fn reserve(&mut self, more: usize) {
        let need = (self.n + more) * 2;
        if need > self.table.len() {
            let cap = need.next_power_of_two().max(256);
            self.grow_to(cap);
        }
    }

    fn grow(&mut self) {
        let cap = (self.table.len() * 2).max(256);
        self.grow_to(cap);
    }

    fn grow_to(&mut self, cap: usize) {
        let old = std::mem::replace(&mut self.table, vec![0u64; cap]);
        let mask = cap - 1;
        for e in old {
            if e != 0 {
                let mut i = Self::place(e >> 32) & mask;
                while self.table[i] != 0 {
                    i = (i + 1) & mask;
                }
                self.table[i] = e;
            }
        }
    }

    /// Returns `Some(existing_id)` if an equal row is already present, else inserts `id` and returns `None`.
    #[inline(always)]
    fn find_or_insert(&mut self, h: u64, id: u32, eq: impl FnMut(u32) -> bool) -> Option<u32> {
        if (self.n + 1) * 2 > self.table.len() {
            self.grow();
        }
        self.find_or_insert_reserved(h, id, eq)
    }

    /// Branch-free inner-loop variant when the caller has already called `reserve` for the whole batch.
    #[inline(always)]
    fn find_or_insert_reserved(&mut self, h: u64, id: u32, mut eq: impl FnMut(u32) -> bool) -> Option<u32> {
        debug_assert!((self.n + 1) * 2 <= self.table.len());
        let mask = self.table.len() - 1;
        let tag = h >> 32;
        let mut i = Self::place(tag) & mask;
        loop {
            let e = self.table[i];
            if e == 0 {
                self.table[i] = (tag << 32) | u64::from(id + 1);
                self.n += 1;
                return None;
            }
            if (e >> 32) == tag {
                let q = (e as u32) - 1;
                if eq(q) {
                    return Some(q);
                }
            }
            i = (i + 1) & mask;
        }
    }
}

/// 32-bit key hash matching the standing 32-bit hash convention (`rerail_blocks::SEED` + `mix`, folded to `u32`).
#[inline]
pub fn key_hash32(vals: &[i64]) -> u32 {
    let h = vals.iter().copied().fold(rerail_blocks::SEED, rerail_blocks::mix);
    (h ^ (h >> 32)) as u32
}

/// C-ABI / GPU-compatible view over a shared-block `LocalOrder`, exposing raw pointers into the order's single
/// `rerail_blocks::Block` so CPU Rust, Cranelift SIMD JIT, and GPU UKL kernels probe the exact same bytes zero-copy.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LocalOrderView {
    pub ids_ptr: *const u32,
    pub hashes_ptr: *const u32,
    pub fences_ptr: *const i64,
    pub prints_ptr: *const u8,
    pub len: u32,
    pub fences_len: u32,
    pub printed: u32,
    pub hashed: u32,
}

/// Fixed 64-byte header stored at `block.header().root` inside a shared-block `LocalOrder` (`rerail_blocks::Block`).
///
/// Every byte offset (`ids_off`, `hashes_off`, `fences_off`, `prints_off`) is relative to byte 0 of the `Block`, so
/// both CPU code and GPU UKL kernels (`Metal` / `CUDA` / `OpenCL` / `WGSL` / `ukl_vec` CPU SIMD) read the exact same
/// `Block::device_buffer()` zero-copy without rebuilding indices per side.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LocalOrderHeader {
    pub len: u32,
    pub fences_len: u32,
    pub printed: u32,
    pub hashed: u32,
    pub ids_off: u32,
    pub hashes_off: u32,
    pub fences_off: u32,
    pub prints_off: u32,
    pub ncols: u32,
    pub total_bytes: u32,
    pub cols: [u16; 8],
    pub _pad: [u32; 2],
}
const _: () = assert!(core::mem::size_of::<LocalOrderHeader>() == 64);
// SAFETY: `LocalOrderHeader` is `#[repr(C)]` with only integer fields and zero uninitialized padding.
unsafe impl rerail_blocks::Pod for LocalOrderHeader {}

/// Single shared `rerail_blocks::Block` holding a `LocalOrder`'s header, `ids`, `hashes`, `fences`, and `prints`.
/// Cloning is O(1) (`Arc::clone`).
#[derive(Clone)]
pub struct LocalOrderBlock {
    block: Arc<Block>,
    header_off: usize,
    header: LocalOrderHeader,
}

impl std::fmt::Debug for LocalOrderBlock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LocalOrderBlock")
            .field("header_off", &self.header_off)
            .field("header", &self.header)
            .finish()
    }
}

impl LocalOrderBlock {
    fn alloc_layout(
        cols: &[usize],
        len: usize,
        hashed: usize,
        fences_len: usize,
        printed: usize,
    ) -> (Block, usize, LocalOrderHeader) {
        let ids_bytes = len * core::mem::size_of::<u32>();
        let hashes_bytes = if hashed > 0 { len * core::mem::size_of::<u32>() } else { 0 };
        let fences_bytes = fences_len * core::mem::size_of::<i64>();
        let prints_bytes = if printed > 0 { len } else { 0 };
        // Reserve enough pages for Block::Header (64) + LocalOrderHeader (64) + 8-byte aligned sections + headroom.
        let need = 256 + ids_bytes + hashes_bytes + fences_bytes + prints_bytes + 128;
        let block = Block::anon(block_kind::FACTS, need);
        let hdr_off = block.alloc(core::mem::size_of::<LocalOrderHeader>(), 64);
        let ids_off = if len > 0 { block.alloc(ids_bytes, 8) } else { 0 };
        let hashes_off = if hashes_bytes > 0 { block.alloc(hashes_bytes, 8) } else { 0 };
        let fences_off = if fences_bytes > 0 { block.alloc(fences_bytes, 8) } else { 0 };
        let prints_off = if prints_bytes > 0 { block.alloc(prints_bytes, 8) } else { 0 };
        let total_bytes = block.used() as u32;
        let mut cols_arr = [0u16; 8];
        for (i, &c) in cols.iter().take(8).enumerate() {
            cols_arr[i] = c as u16;
        }
        let header = LocalOrderHeader {
            len: len as u32,
            fences_len: fences_len as u32,
            printed: printed as u32,
            hashed: hashed as u32,
            ids_off: ids_off as u32,
            hashes_off: hashes_off as u32,
            fences_off: fences_off as u32,
            prints_off: prints_off as u32,
            ncols: cols.len().min(8) as u32,
            total_bytes,
            cols: cols_arr,
            _pad: [0; 2],
        };
        // SAFETY: `hdr_off` was just allocated for `LocalOrderHeader` inside this uniquely owned `block`.
        unsafe {
            let hp = block.ptr::<LocalOrderHeader>(hdr_off);
            hp.write(header);
            block.set_root(hp);
        }
        (block, hdr_off, header)
    }

    /// Constructs an empty 0-row shared `LocalOrderBlock` so GPU UKL kernels probing an empty relation (e.g. `Anti`
    /// join or `Agg::Count`) read `len == 0` directly from a valid `Block::device_buffer`.
    pub fn empty(cols: &[usize]) -> Self {
        let (block, header_off, header) = Self::alloc_layout(cols, 0, 0, 0, 0);
        LocalOrderBlock { block: Arc::new(block), header_off, header }
    }

    #[inline]
    pub fn block(&self) -> &Arc<Block> {
        &self.block
    }

    #[inline]
    pub fn header_off(&self) -> usize {
        self.header_off
    }

    #[inline]
    pub fn header(&self) -> LocalOrderHeader {
        self.header
    }

    #[inline]
    pub fn ids(&self) -> &[u32] {
        let n = self.header.len as usize;
        if n == 0 {
            &[]
        } else {
            // SAFETY: `ids_off..ids_off + n * 4` was initialized before publishing `LocalOrderBlock`.
            unsafe { core::slice::from_raw_parts(self.block.ptr::<u32>(self.header.ids_off as usize), n) }
        }
    }

    #[inline]
    pub fn hashes(&self) -> &[u32] {
        let n = if self.header.hashed > 0 { self.header.len as usize } else { 0 };
        if n == 0 {
            &[]
        } else {
            // SAFETY: `hashes_off..hashes_off + n * 4` was initialized before publishing `LocalOrderBlock`.
            unsafe { core::slice::from_raw_parts(self.block.ptr::<u32>(self.header.hashes_off as usize), n) }
        }
    }

    #[inline]
    pub fn fences(&self) -> &[i64] {
        let n = self.header.fences_len as usize;
        if n == 0 {
            &[]
        } else {
            // SAFETY: `fences_off..fences_off + n * 8` was initialized before publishing `LocalOrderBlock`.
            unsafe { core::slice::from_raw_parts(self.block.ptr::<i64>(self.header.fences_off as usize), n) }
        }
    }

    #[inline]
    pub fn prints(&self) -> &[u8] {
        let n = if self.header.printed > 0 { self.header.len as usize } else { 0 };
        if n == 0 {
            &[]
        } else {
            // SAFETY: `prints_off..prints_off + n` was initialized before publishing `LocalOrderBlock`.
            unsafe { core::slice::from_raw_parts(self.block.ptr::<u8>(self.header.prints_off as usize), n) }
        }
    }
}

/// A consumer-demanded or first order maintained over a `LocalRel`'s rows.
///
/// Backed by a single shared `rerail_blocks::Block` (`LocalOrderBlock`) holding a 64-byte `LocalOrderHeader` plus
/// `ids`, `hashes`, `fences`, and `prints`, so CPU Rust, Cranelift SIMD JIT, and GPU UKL kernels (`Block::device_buffer`)
/// all probe the exact same memory zero-copy without rebuilding indices per side.
#[derive(Clone, Debug)]
pub struct LocalOrder {
    /// Columns in order (for hash-led orders, the first `hashed` columns are hashed).
    pub cols: Vec<usize>,
    /// Number of leading key columns hashed (`0` = pure key-led sorted order).
    pub hashed: usize,
    /// Single shared `rerail_blocks::Block` holding header + `ids` + `hashes` + `fences` + `prints`.
    slab: Option<LocalOrderBlock>,
    /// Number of leading key columns included in `prints`.
    pub printed: usize,
    /// Number of rows from `LocalRel` currently indexed in `ids`.
    pub upto: u32,
}

impl LocalOrder {
    pub fn key_led(cols: Vec<usize>) -> Self {
        let printed = cols.len().min(1);
        LocalOrder { cols, hashed: 0, slab: None, printed, upto: 0 }
    }

    pub fn key_led_with_keys(cols: Vec<usize>, nkeys: usize) -> Self {
        let printed = nkeys.min(cols.len());
        LocalOrder { cols, hashed: 0, slab: None, printed, upto: 0 }
    }

    pub fn hash_led(cols: Vec<usize>, hashed: usize) -> Self {
        LocalOrder { cols, hashed, slab: None, printed: 0, upto: 0 }
    }

    /// Underlying shared `rerail_blocks::Block` (bindable zero-copy via `Block::device_buffer` on Metal/CUDA/OpenCL/CPU).
    #[inline]
    pub fn block(&self) -> Option<&Arc<Block>> {
        self.slab.as_ref().map(LocalOrderBlock::block)
    }

    /// Full shared-block handle (`Block` + `LocalOrderHeader` offset & copy) for GPU/UKL binding.
    #[inline]
    pub fn order_block(&self) -> Option<&LocalOrderBlock> {
        self.slab.as_ref()
    }

    #[inline]
    pub fn ids(&self) -> &[u32] {
        self.slab.as_ref().map_or(&[], LocalOrderBlock::ids)
    }

    #[inline]
    pub fn hashes(&self) -> &[u32] {
        self.slab.as_ref().map_or(&[], LocalOrderBlock::hashes)
    }

    #[inline]
    pub fn fences(&self) -> &[i64] {
        self.slab.as_ref().map_or(&[], LocalOrderBlock::fences)
    }

    #[inline]
    pub fn prints(&self) -> &[u8] {
        self.slab.as_ref().map_or(&[], LocalOrderBlock::prints)
    }

    /// Returns a C-ABI / GPU-compatible pointer view over this shared-block order.
    #[inline]
    pub fn view(&self) -> LocalOrderView {
        let ids = self.ids();
        let hashes = self.hashes();
        let fences = self.fences();
        let prints = self.prints();
        LocalOrderView {
            ids_ptr: ids.as_ptr(),
            hashes_ptr: hashes.as_ptr(),
            fences_ptr: fences.as_ptr(),
            prints_ptr: prints.as_ptr(),
            len: ids.len() as u32,
            fences_len: fences.len() as u32,
            printed: self.printed as u32,
            hashed: self.hashed as u32,
        }
    }

    /// Whether this order answers a probe on `keys` (leading columns match `keys` as a set, and every hashed column is
    /// in `keys`).
    pub fn answers(&self, keys: &[usize]) -> bool {
        if keys.is_empty() || keys.len() > self.cols.len() {
            return false;
        }
        self.cols[..self.hashed].iter().all(|c| keys.contains(c))
            && keys.iter().all(|c| self.cols[..keys.len()].contains(c))
    }

    /// Updates this order to cover rows `0..n` of `rows` (width `k`), incrementally sorting only new rows `upto..n`
    /// and merging with the already-sorted `0..upto` prefix in linear time.
    pub fn sync(&mut self, rows: &Rows, k: usize, n: u32) {
        if self.upto >= n || k == 0 || self.cols.is_empty() {
            return;
        }
        let cols = &self.cols;
        let hashed = self.hashed;
        let prev = self.upto;
        let new_n = (n - prev) as usize;
        let total = n as usize;
        if hashed > 0 {
            let mut key_cols: Vec<Vec<i64>> = cols[..hashed]
                .iter()
                .map(|&c| {
                    let mut v = vec![0i64; new_n];
                    rows.read_range(c, prev, &mut v);
                    v
                })
                .collect();
            let mut delta: Vec<(u32, u32)> = (0..new_n)
                .map(|i| {
                    let mut h = rerail_blocks::SEED;
                    for kc in &key_cols {
                        h = rerail_blocks::mix(h, kc[i]);
                    }
                    (((h ^ (h >> 32)) as u32), prev + i as u32)
                })
                .collect();
            key_cols.clear();
            let cmp_hash = |&(ha, a): &(u32, u32), &(hb, b): &(u32, u32)| {
                ha.cmp(&hb).then_with(|| {
                    for &c in cols {
                        let ord = rows.get(a, c).cmp(&rows.get(b, c));
                        if ord != Ordering::Equal {
                            return ord;
                        }
                    }
                    a.cmp(&b)
                })
            };
            delta.sort_unstable_by(cmp_hash);
            let (block, hdr_off, header) = LocalOrderBlock::alloc_layout(cols, total, hashed, 0, 0);
            // SAFETY: `ids_off` and `hashes_off` hold `total` `u32`s inside our uniquely owned `block`.
            let (ids_dst, hashes_dst) = unsafe {
                (
                    core::slice::from_raw_parts_mut(block.ptr::<u32>(header.ids_off as usize), total),
                    core::slice::from_raw_parts_mut(block.ptr::<u32>(header.hashes_off as usize), total),
                )
            };
            if prev == 0 {
                for (pos, (h32, id)) in delta.into_iter().enumerate() {
                    hashes_dst[pos] = h32;
                    ids_dst[pos] = id;
                }
            } else {
                let old_ids = self.ids();
                let old_hashes = self.hashes();
                let old_len = old_ids.len();
                let (mut i, mut j, mut out) = (0usize, 0usize, 0usize);
                while i < old_len && j < delta.len() {
                    let a = (old_hashes[i], old_ids[i]);
                    let b = delta[j];
                    if cmp_hash(&a, &b) != Ordering::Greater {
                        hashes_dst[out] = a.0;
                        ids_dst[out] = a.1;
                        i += 1;
                    } else {
                        hashes_dst[out] = b.0;
                        ids_dst[out] = b.1;
                        j += 1;
                    }
                    out += 1;
                }
                while i < old_len {
                    hashes_dst[out] = old_hashes[i];
                    ids_dst[out] = old_ids[i];
                    i += 1;
                    out += 1;
                }
                while j < delta.len() {
                    hashes_dst[out] = delta[j].0;
                    ids_dst[out] = delta[j].1;
                    j += 1;
                    out += 1;
                }
            }
            self.slab = Some(LocalOrderBlock { block: Arc::new(block), header_off: hdr_off, header });
        } else {
            // Bulk-read leading columns of new rows once so comparisons stay in registers/L1 cache, incrementally
            // merging with the already-sorted `0..prev` prefix into a single shared `rerail_blocks::Block`.
            let mut col0 = vec![0i64; new_n];
            rows.read_range(cols[0], prev, &mut col0);
            let p = self.printed.min(cols.len());
            let fences_len = total.div_ceil(rerail_blocks::order::FENCE);
            let (block, hdr_off, header) = LocalOrderBlock::alloc_layout(cols, total, 0, fences_len, p);
            // SAFETY: sections hold `total`, `fences_len`, and `total` elements inside our uniquely owned `block`.
            let (ids_dst, fences_dst, prints_dst) = unsafe {
                (
                    core::slice::from_raw_parts_mut(block.ptr::<u32>(header.ids_off as usize), total),
                    core::slice::from_raw_parts_mut(block.ptr::<i64>(header.fences_off as usize), fences_len),
                    if p > 0 {
                        core::slice::from_raw_parts_mut(block.ptr::<u8>(header.prints_off as usize), total)
                    } else {
                        &mut []
                    },
                )
            };
            if cols.len() == 1 {
                let mut delta: Vec<(i64, u32)> = col0.into_iter().enumerate().map(|(i, v)| (v, prev + i as u32)).collect();
                delta.sort_unstable();
                let mut pos = 0usize;
                let mut emit = |v0: i64, id: u32| {
                    if pos.is_multiple_of(rerail_blocks::order::FENCE) {
                        fences_dst[pos / rerail_blocks::order::FENCE] = v0;
                    }
                    ids_dst[pos] = id;
                    if p == 1 {
                        prints_dst[pos] = rerail_blocks::order::print_vals(core::iter::once(v0));
                    }
                    pos += 1;
                };
                if prev == 0 {
                    for (v0, id) in delta {
                        emit(v0, id);
                    }
                } else {
                    let old_ids = self.ids();
                    let (mut i, mut j) = (0usize, 0usize);
                    let old_len = old_ids.len();
                    let c0 = cols[0];
                    let mut cur_old = if old_len > 0 { (rows.get(old_ids[0], c0), old_ids[0]) } else { (0, 0) };
                    while i < old_len && j < delta.len() {
                        if cur_old <= delta[j] {
                            emit(cur_old.0, cur_old.1);
                            i += 1;
                            if i < old_len {
                                let id = old_ids[i];
                                cur_old = (rows.get(id, c0), id);
                            }
                        } else {
                            let (v0, id) = delta[j];
                            emit(v0, id);
                            j += 1;
                        }
                    }
                    while i < old_len {
                        emit(cur_old.0, cur_old.1);
                        i += 1;
                        if i < old_len {
                            let id = old_ids[i];
                            cur_old = (rows.get(id, c0), id);
                        }
                    }
                    for &(v0, id) in &delta[j..] {
                        emit(v0, id);
                    }
                }
            } else {
                // Bulk-read col1 as well: arity-2 relations sort 100% in registers with zero `rows.get`, and wider
                // relations resolve almost all tie-breaks from L1 cache.
                let mut col1 = vec![0i64; new_n];
                rows.read_range(cols[1], prev, &mut col1);
                let mut delta: Vec<(i64, i64, u32)> = col0
                    .into_iter()
                    .zip(col1)
                    .enumerate()
                    .map(|(i, (v0, v1))| (v0, v1, prev + i as u32))
                    .collect();
                let rest = &cols[2..];
                let cmp_triple = |&(a0, a1, a): &(i64, i64, u32), &(b0, b1, b): &(i64, i64, u32)| {
                    a0.cmp(&b0).then_with(|| a1.cmp(&b1)).then_with(|| {
                        for &c in rest {
                            let ord = rows.get(a, c).cmp(&rows.get(b, c));
                            if ord != Ordering::Equal {
                                return ord;
                            }
                        }
                        a.cmp(&b)
                    })
                };
                if rest.is_empty() {
                    delta.sort_unstable();
                } else {
                    delta.sort_unstable_by(cmp_triple);
                }
                let mut pos = 0usize;
                let mut emit = |v0: i64, v1: i64, id: u32| {
                    if pos.is_multiple_of(rerail_blocks::order::FENCE) {
                        fences_dst[pos / rerail_blocks::order::FENCE] = v0;
                    }
                    ids_dst[pos] = id;
                    if p == 1 {
                        prints_dst[pos] = rerail_blocks::order::print_vals(core::iter::once(v0));
                    } else if p == 2 {
                        prints_dst[pos] = rerail_blocks::order::print_vals([v0, v1].into_iter());
                    } else if p > 2 {
                        let it = [v0, v1].into_iter().chain(cols[2..p].iter().map(|&c| rows.get(id, c)));
                        prints_dst[pos] = rerail_blocks::order::print_vals(it);
                    }
                    pos += 1;
                };
                if prev == 0 {
                    for (v0, v1, id) in delta {
                        emit(v0, v1, id);
                    }
                } else {
                    let old_ids = self.ids();
                    let (mut i, mut j) = (0usize, 0usize);
                    let old_len = old_ids.len();
                    let (c0, c1) = (cols[0], cols[1]);
                    let mut cur_old = if old_len > 0 {
                        let id = old_ids[0];
                        (rows.get(id, c0), rows.get(id, c1), id)
                    } else {
                        (0, 0, 0)
                    };
                    while i < old_len && j < delta.len() {
                        if cmp_triple(&cur_old, &delta[j]) != Ordering::Greater {
                            emit(cur_old.0, cur_old.1, cur_old.2);
                            i += 1;
                            if i < old_len {
                                let id = old_ids[i];
                                cur_old = (rows.get(id, c0), rows.get(id, c1), id);
                            }
                        } else {
                            let (v0, v1, id) = delta[j];
                            emit(v0, v1, id);
                            j += 1;
                        }
                    }
                    while i < old_len {
                        emit(cur_old.0, cur_old.1, cur_old.2);
                        i += 1;
                        if i < old_len {
                            let id = old_ids[i];
                            cur_old = (rows.get(id, c0), rows.get(id, c1), id);
                        }
                    }
                    for &(v0, v1, id) in &delta[j..] {
                        emit(v0, v1, id);
                    }
                }
            }
            self.slab = Some(LocalOrderBlock { block: Arc::new(block), header_off: hdr_off, header });
        }
        self.upto = n;
    }

    /// Probes for all row ids matching `key` on `cols[..key.len()]` (for hash-led orders, `key.len() >= hashed`),
    /// optionally restricted to `id_range` (e.g. `delta` `lo..hi` for semi-naive rounds).
    pub fn probe(&self, rows: &Rows, key: &[i64], id_range: Option<(u32, u32)>, out: &mut Vec<u32>) {
        let ids = self.ids();
        if ids.is_empty() || key.len() > self.cols.len() {
            return;
        }
        let m = key.len();
        let (lo, hi) = if self.hashed > 0 {
            debug_assert!(m >= self.hashed, "hash-led probe requires all hashed key columns");
            let hashes = self.hashes();
            let h32 = key_hash32(&key[..self.hashed]);
            let lo = hashes.partition_point(|&h| h < h32);
            if lo == hashes.len() || hashes[lo] != h32 {
                return;
            }
            let hi = if lo + 1 == hashes.len() || hashes[lo + 1] != h32 {
                lo + 1
            } else {
                lo + 1 + hashes[lo + 1..].partition_point(|&h| h == h32)
            };
            // Narrow within the equal-hash bucket by exact key columns.
            let cols = &self.cols[..m];
            if hi - lo == 1 {
                if cmp_key(rows, ids[lo], cols, key) == Ordering::Equal {
                    (lo, hi)
                } else {
                    return;
                }
            } else {
                let sub = &ids[lo..hi];
                let a = sub.partition_point(|&id| cmp_key(rows, id, cols, key) == Ordering::Less);
                if a == sub.len() || cmp_key(rows, sub[a], cols, key) != Ordering::Equal {
                    return;
                }
                let b = a + 1 + sub[a + 1..].partition_point(|&id| cmp_key(rows, id, cols, key) == Ordering::Equal);
                (lo + a, lo + b)
            }
        } else {
            rerail_blocks::order::find(ids.len(), self.fences(), self.prints(), self.printed, key, |pos, q| {
                cmp_key(rows, ids[pos], &self.cols[..q], &key[..q])
            })
        };
        match id_range {
            None => out.extend_from_slice(&ids[lo..hi]),
            Some((rlo, rhi)) => {
                for &id in &ids[lo..hi] {
                    if id >= rlo && id < rhi {
                        out.push(id);
                    }
                }
            }
        }
    }

    /// Returns whether at least one row id matches `key` on `cols[..key.len()]` (within `id_range` if set),
    /// without materializing matched IDs into a `Vec`.
    #[inline]
    pub fn exists(&self, rows: &Rows, key: &[i64], id_range: Option<(u32, u32)>) -> bool {
        let ids = self.ids();
        if ids.is_empty() || key.len() > self.cols.len() {
            return false;
        }
        let m = key.len();
        let (lo, hi) = if self.hashed > 0 {
            debug_assert!(m >= self.hashed, "hash-led probe requires all hashed key columns");
            let hashes = self.hashes();
            let h32 = key_hash32(&key[..self.hashed]);
            let lo = hashes.partition_point(|&h| h < h32);
            if lo == hashes.len() || hashes[lo] != h32 {
                return false;
            }
            let hi = if lo + 1 == hashes.len() || hashes[lo + 1] != h32 {
                lo + 1
            } else {
                lo + 1 + hashes[lo + 1..].partition_point(|&h| h == h32)
            };
            let cols = &self.cols[..m];
            if hi - lo == 1 {
                if cmp_key(rows, ids[lo], cols, key) == Ordering::Equal {
                    (lo, hi)
                } else {
                    return false;
                }
            } else {
                let sub = &ids[lo..hi];
                let a = sub.partition_point(|&id| cmp_key(rows, id, cols, key) == Ordering::Less);
                if a == sub.len() || cmp_key(rows, sub[a], cols, key) != Ordering::Equal {
                    return false;
                }
                if id_range.is_none() {
                    return true;
                }
                let b = a + 1 + sub[a + 1..].partition_point(|&id| cmp_key(rows, id, cols, key) == Ordering::Equal);
                (lo + a, lo + b)
            }
        } else {
            rerail_blocks::order::find(ids.len(), self.fences(), self.prints(), self.printed, key, |pos, q| {
                cmp_key(rows, ids[pos], &self.cols[..q], &key[..q])
            })
        };
        match id_range {
            None => lo < hi,
            Some((rlo, rhi)) => ids[lo..hi].iter().any(|&id| id >= rlo && id < rhi),
        }
    }

    /// Key-led ranged probe: matches `key` on `cols[..key.len()]` and filters `cols[key.len()]` within
    /// `lo_bound` (`Some((val, inclusive))`) and `hi_bound` (`Some((val, inclusive))`).
    pub fn probe_ranged(
        &self,
        rows: &Rows,
        key: &[i64],
        lo_bound: Option<(i64, bool)>,
        hi_bound: Option<(i64, bool)>,
        id_range: Option<(u32, u32)>,
        out: &mut Vec<u32>,
    ) {
        let ids = self.ids();
        if ids.is_empty() || self.hashed > 0 || key.len() >= self.cols.len() {
            return;
        }
        let m = key.len();
        let rcol = self.cols[m];
        let (a, b) = rerail_blocks::order::find(ids.len(), self.fences(), self.prints(), self.printed, key, |pos, q| {
            cmp_key(rows, ids[pos], &self.cols[..q], &key[..q])
        });
        let slice = &ids[a..b];
        let start = match lo_bound {
            None => 0,
            Some((v, true)) => slice.partition_point(|&id| rows.get(id, rcol) < v),
            Some((v, false)) => slice.partition_point(|&id| rows.get(id, rcol) <= v),
        };
        let end = match hi_bound {
            None => slice.len(),
            Some((v, true)) => start + slice[start..].partition_point(|&id| rows.get(id, rcol) <= v),
            Some((v, false)) => start + slice[start..].partition_point(|&id| rows.get(id, rcol) < v),
        };
        match id_range {
            None => out.extend_from_slice(&slice[start..end]),
            Some((rlo, rhi)) => {
                for &id in &slice[start..end] {
                    if id >= rlo && id < rhi {
                        out.push(id);
                    }
                }
            }
        }
    }
}

#[inline(always)]
fn cmp_key(rows: &Rows, id: u32, cols: &[usize], key: &[i64]) -> Ordering {
    match (cols, key) {
        (&[c0], &[k0]) => rows.get(id, c0).cmp(&k0),
        (&[c0, c1], &[k0, k1]) => {
            let ord = rows.get(id, c0).cmp(&k0);
            if ord != Ordering::Equal { ord } else { rows.get(id, c1).cmp(&k1) }
        }
        _ => {
            for (&c, &v) in cols.iter().zip(key) {
                let ord = rows.get(id, c).cmp(&v);
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            Ordering::Equal
        }
    }
}

/// Compact per-round chained hash index covering ONLY `range = (lo, hi)` (the active semi-naive `delta`), keyed on
/// `cols`. Built in O(hi - lo) linear time on the first `HeadDelta` probe of a round and reused across rounds without
/// syncing or re-sorting the full `0..round_start` relation orders.
struct DeltaIndex {
    range: (u32, u32),
    cols: Vec<usize>,
    head: Vec<u32>,
    next: Vec<u32>,
    mask: usize,
    /// Reusable column-read scratch buffers across semi-naive rounds (dropped with `LocalRel` in `into_held`).
    scratch_cols: Vec<Vec<i64>>,
}

impl DeltaIndex {
    #[inline(always)]
    fn hash_vals(vals: &[i64]) -> u64 {
        match vals.len() {
            1 => rerail_blocks::mix(rerail_blocks::SEED, vals[0]),
            2 => rerail_blocks::mix(rerail_blocks::mix(rerail_blocks::SEED, vals[0]), vals[1]),
            _ => {
                let mut h = rerail_blocks::SEED;
                for &v in vals {
                    h = rerail_blocks::mix(h, v);
                }
                h
            }
        }
    }

    fn rebuild(&mut self, rows: &Rows, lo: u32, hi: u32) {
        let len = (hi - lo) as usize;
        let buckets = (len * 2).next_power_of_two().max(32);
        self.head.clear();
        self.head.resize(buckets, u32::MAX);
        self.next.clear();
        self.next.resize(len, u32::MAX);
        let mask = buckets - 1;
        self.mask = mask;
        self.range = (lo, hi);
        if self.scratch_cols.len() < self.cols.len() {
            self.scratch_cols.resize_with(self.cols.len(), Vec::new);
        }
        match self.cols.as_slice() {
            &[c0] => {
                let col0 = &mut self.scratch_cols[0];
                col0.resize(len, 0);
                rows.read_range(c0, lo, col0);
                // Insert in reverse so bucket chains walk in ascending `lo..hi` row-id order.
                for i in (0..len).rev() {
                    let h = rerail_blocks::mix(rerail_blocks::SEED, col0[i]);
                    let b = (h as usize) & mask;
                    self.next[i] = self.head[b];
                    self.head[b] = i as u32;
                }
            }
            &[c0, c1] => {
                let (s0, s1) = self.scratch_cols.split_at_mut(1);
                let col0 = &mut s0[0];
                let col1 = &mut s1[0];
                col0.resize(len, 0);
                col1.resize(len, 0);
                rows.read_range(c0, lo, col0);
                rows.read_range(c1, lo, col1);
                for i in (0..len).rev() {
                    let h = rerail_blocks::mix(rerail_blocks::mix(rerail_blocks::SEED, col0[i]), col1[i]);
                    let b = (h as usize) & mask;
                    self.next[i] = self.head[b];
                    self.head[b] = i as u32;
                }
            }
            cols => {
                for (ci, &c) in cols.iter().enumerate() {
                    let v = &mut self.scratch_cols[ci];
                    v.resize(len, 0);
                    rows.read_range(c, lo, v);
                }
                let ncols = cols.len();
                for i in (0..len).rev() {
                    let mut h = rerail_blocks::SEED;
                    for cv in &self.scratch_cols[..ncols] {
                        h = rerail_blocks::mix(h, cv[i]);
                    }
                    let b = (h as usize) & mask;
                    self.next[i] = self.head[b];
                    self.head[b] = i as u32;
                }
            }
        }
    }

    fn probe(&self, rows: &Rows, key_vals: &[i64], out: &mut Vec<u32>) {
        let h = Self::hash_vals(key_vals);
        let mut cur = self.head[(h as usize) & self.mask];
        let lo = self.range.0;
        match self.cols.as_slice() {
            &[c0] => {
                let k0 = key_vals[0];
                while cur != u32::MAX {
                    let id = lo + cur;
                    if rows.get(id, c0) == k0 {
                        out.push(id);
                    }
                    cur = self.next[cur as usize];
                }
            }
            &[c0, c1] => {
                let (k0, k1) = (key_vals[0], key_vals[1]);
                while cur != u32::MAX {
                    let id = lo + cur;
                    if rows.get(id, c0) == k0 && rows.get(id, c1) == k1 {
                        out.push(id);
                    }
                    cur = self.next[cur as usize];
                }
            }
            cols => {
                while cur != u32::MAX {
                    let id = lo + cur;
                    if cols.iter().zip(key_vals).all(|(&c, &v)| rows.get(id, c) == v) {
                        out.push(id);
                    }
                    cur = self.next[cur as usize];
                }
            }
        }
    }
}

/// One materialized working relation inside a component or cone (`HeadRole::Local` or `HeadRole::Exit`).
pub struct LocalRel {
    pub name: String,
    pub k: usize,
    pub types: Vec<u8>,
    pub role: HeadRole,
    pub rows: Rows,
    pub n: u32,
    /// Dead-row bitset (used when lattice folding supersedes an earlier value for a key).
    pub dead: Vector<u64>,
    pub ndead: u32,
    /// Semi-naive round delta range `lo..hi` (rows added in the last completed round).
    pub delta: (u32, u32),
    /// Row count at the start of the current round (before new writes).
    pub round_start: u32,
    kept: bool,
    ordered: bool,
    /// Planned first order columns (empty for 0-arity relations).
    pub first_order: Vec<usize>,
    /// Recorded order runs (`Laid`) of `0..n`.
    pub laid: Laid,
    /// Consumer-demanded / producer-written orders over this relation.
    pub orders: Vec<LocalOrder>,
    /// Per-round delta-only hash indexes keyed on probed columns (used by `probe_delta`).
    delta_indexes: Vec<DeltaIndex>,
    dedup: Dedup,
    /// True when rows `0..n` were written directly into a `Part` (e.g. via `Emit<ToHead>`) without populating `dedup`;
    /// rebuilt lazily on the next `push_unique` / `push_chunk_unique` / `push_dense_unique` call.
    dedup_stale: bool,
    /// Maximum rows allowed before stopping/cutting (decision 0462, `u32::MAX` = uncapped).
    pub row_cap: u32,
    /// Set once an insert was rejected because `n >= row_cap`.
    pub capped: bool,
    lattice: Option<LatticeState>,
    /// Scratch row buffer reused by batched unique inserts.
    scratch: Vec<i64>,
}

impl LocalRel {
    /// Creates an empty working relation for `info` with planned `first_order` and any extra `orders`.
    pub fn new(info: &HeadInfo, first_order: &[usize], extra_orders: &[(&[usize], usize)]) -> Self {
        let life = if info.kept && info.role == HeadRole::Exit { Life::Kept } else { Life::Run };
        let k = info.k;
        let first: Vec<usize> = if !first_order.is_empty() {
            first_order.to_vec()
        } else if (info.ordered || info.kept) && k > 0 {
            (0..k).collect()
        } else {
            Vec::new()
        };
        let mut orders = Vec::new();
        if k > 0 {
            if !first.is_empty() {
                orders.push(LocalOrder::key_led(first.clone()));
            }
            for &(cols, hashed) in extra_orders {
                let ord = if hashed > 0 { LocalOrder::hash_led(cols.to_vec(), hashed) } else { LocalOrder::key_led(cols.to_vec()) };
                if !orders.iter().any(|o| o.cols == ord.cols && o.hashed == ord.hashed) {
                    orders.push(ord);
                }
            }
        }
        let lattice = info.lattice.as_ref().and_then(|l: &Lattice| {
            let op = LatticeOp::from_name(&l.name)?;
            Some(LatticeState { keys: l.keys, op, widen: l.widen, by_key: std::collections::HashMap::new(), changes: Vec::new() })
        });
        LocalRel {
            name: info.name.clone(),
            k,
            types: info.types.clone(),
            role: info.role,
            rows: Rows::living(k, life),
            n: 0,
            dead: Vector::new(),
            ndead: 0,
            delta: (0, 0),
            round_start: 0,
            kept: info.kept && info.role == HeadRole::Exit,
            ordered: info.ordered,
            first_order: first,
            laid: Laid::no_rows(),
            orders,
            delta_indexes: Vec::new(),
            dedup: Dedup::default(),
            dedup_stale: false,
            row_cap: u32::MAX,
            capped: false,
            lattice,
            scratch: Vec::new(),
        }
    }

    #[inline]
    pub fn set_row_cap(&mut self, cap: usize) {
        self.row_cap = cap.min(u32::MAX as usize) as u32;
    }

    /// Merges all live rows from a morsel/worker `other` into `self`, preserving uniqueness and width caps.
    /// Used by both multi-window CPU morsels and hybrid CPU+GPU execution over shared `Facts` blocks.
    pub fn merge_from(&mut self, other: &LocalRel) -> u32 {
        debug_assert_eq!(self.k, other.k);
        if other.n == 0 {
            return 0;
        }
        if self.k == 0 {
            return if self.push_unique(&[]).is_some() { 1 } else { 0 };
        }
        let k = self.k;
        let total = other.n as usize;
        let mut added = 0u32;
        if other.ndead == 0 {
            const B: usize = 256;
            let mut bufs: Vec<[i64; B]> = vec![[0i64; B]; k];
            let mut at = 0usize;
            while at < total && !self.capped {
                let len = (total - at).min(B);
                for (c, buf) in bufs.iter_mut().enumerate().take(k) {
                    other.rows.read_range(c, at as u32, &mut buf[..len]);
                }
                let slices: Vec<&[i64]> = bufs.iter().map(|b| &b[..len]).collect();
                added += self.push_dense_unique(&slices, len);
                at += len;
            }
        } else {
            let mut row = vec![0i64; k];
            for id in 0..other.n {
                if self.capped {
                    break;
                }
                if !other.is_dead(id) {
                    for (c, slot) in row.iter_mut().enumerate() {
                        *slot = other.rows.get(id, c);
                    }
                    if self.push_unique(&row).is_some() {
                        added += 1;
                    }
                }
            }
        }
        added
    }

    #[inline]
    pub fn is_lattice(&self) -> bool {
        self.lattice.is_some()
    }

    #[inline]
    pub fn is_dead(&self, id: u32) -> bool {
        if self.ndead == 0 {
            return false;
        }
        self.dead.get((id as usize) >> 6).is_some_and(|&w| (w >> (id & 63)) & 1 != 0)
    }

    #[inline]
    fn mark_dead(&mut self, id: u32) {
        let wi = (id as usize) >> 6;
        if self.dead.len() <= wi {
            self.dead.resize(wi + 1, 0);
        }
        let mask = 1u64 << (id & 63);
        if self.dead[wi] & mask == 0 {
            self.dead[wi] |= mask;
            self.ndead += 1;
        }
    }

    /// Inserts or folds `row` into a lattice head (S8): joins the value column (`k - 1`) for key `row[..keys]`,
    /// superseding the old row (marked dead) and appending the improved row so `delta` carries it to the next round.
    pub fn fold_row(&mut self, row: &[i64], text_of: &dyn Fn(i64) -> String) -> Option<u32> {
        let Some(lat) = self.lattice.as_mut() else {
            return self.push_unique(row);
        };
        debug_assert_eq!(row.len(), self.k);
        debug_assert!(lat.keys < self.k);
        let keys = lat.keys;
        let vcol = self.k - 1;
        let op = lat.op;
        let widen = lat.widen;
        let kh = Dedup::hash_row(&row[..keys]);
        let rows = &self.rows;
        let existing = lat.by_key.get(&kh).and_then(|bucket| {
            bucket.iter().copied().find(|&id| (0..keys).all(|c| rows.get(id, c) == row[c]))
        });
        match existing {
            None => {
                if self.n >= self.row_cap {
                    self.capped = true;
                    return None;
                }
                let id = self.n;
                self.rows.extend_from_slice(row);
                self.n += 1;
                let lat = self.lattice.as_mut().unwrap();
                lat.by_key.entry(kh).or_default().push(id);
                // First value counts as 1 change (matching `setfix.rs` line 1697 `changes + 1`).
                lat.changes.push(1);
                Some(id)
            }
            Some(old_id) => {
                let old_val = self.rows.get(old_id, vcol);
                let top = op.top();
                let mut joined = if old_val == top { top } else { op.join(old_val, row[vcol], text_of) };
                if joined == old_val {
                    return None;
                }
                let prev_changes = self.lattice.as_ref().unwrap().changes[old_id as usize];
                if widen.is_some_and(|w| prev_changes >= w) {
                    joined = op.widen_val(old_val, joined);
                    if joined == old_val {
                        return None;
                    }
                }
                self.mark_dead(old_id);
                let mut updated = row.to_vec();
                updated[vcol] = joined;
                let new_id = self.n;
                self.rows.extend_from_slice(&updated);
                self.n += 1;
                let lat = self.lattice.as_mut().unwrap();
                if let Some(bucket) = lat.by_key.get_mut(&kh)
                    && let Some(slot) = bucket.iter_mut().find(|id| **id == old_id)
                {
                    *slot = new_id;
                }
                lat.changes.push(prev_changes + 1);
                Some(new_id)
            }
        }
    }

    pub fn len(&self) -> u32 {
        self.n
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    #[inline]
    pub fn get(&self, id: u32, col: usize) -> i64 {
        self.rows.get(id, col)
    }

    /// Zero-copy adoption of a freshly written, already-deduplicated `Part` (e.g. from `Emit<ToHead>` / `HeadOut`)
    /// when this `LocalRel` is empty and non-lattice. Avoids intermediate `Out` copies and redundant hashing.
    pub fn append_fresh_part(&mut self, part: Part, n: u32) {
        debug_assert_eq!(self.n, 0, "append_fresh_part requires an empty LocalRel");
        debug_assert!(self.lattice.is_none(), "append_fresh_part is for non-lattice heads");
        if n == 0 {
            return;
        }
        self.rows.append_part(part);
        self.n = n;
        self.dedup_stale = true;
    }

    /// Lazily populates `self.dedup` from `0..self.n` if an earlier `append_fresh_part` bypassed `dedup`.
    #[inline]
    fn ensure_dedup_synced(&mut self) {
        if !self.dedup_stale {
            return;
        }
        self.dedup_stale = false;
        let n = self.n as usize;
        if n == 0 || self.k == 0 {
            return;
        }
        self.dedup.reserve(n);
        let k = self.k;
        let rows = &self.rows;
        match k {
            1 => {
                let mut c0 = vec![0i64; n];
                rows.read_range(0, 0, &mut c0);
                for (i, &v0) in c0.iter().enumerate() {
                    let h = rerail_blocks::mix(rerail_blocks::SEED, v0);
                    let _ = self.dedup.find_or_insert(h, i as u32, |_| false);
                }
            }
            2 => {
                let mut c0 = vec![0i64; n];
                let mut c1 = vec![0i64; n];
                rows.read_range(0, 0, &mut c0);
                rows.read_range(1, 0, &mut c1);
                for i in 0..n {
                    let h = rerail_blocks::mix(rerail_blocks::mix(rerail_blocks::SEED, c0[i]), c1[i]);
                    let _ = self.dedup.find_or_insert(h, i as u32, |_| false);
                }
            }
            _ => {
                let mut row = vec![0i64; k];
                for id in 0..self.n {
                    for (c, slot) in row.iter_mut().enumerate() {
                        *slot = rows.get(id, c);
                    }
                    let h = Dedup::hash_row(&row);
                    let _ = self.dedup.find_or_insert(h, id, |_| false);
                }
            }
        }
    }

    /// Inserts `row` if not already present. Returns `Some(new_id)` if inserted, `None` if duplicate.
    #[inline]
    pub fn push_unique(&mut self, row: &[i64]) -> Option<u32> {
        debug_assert_eq!(row.len(), self.k);
        if self.n >= self.row_cap {
            self.capped = true;
            return None;
        }
        if self.k == 0 {
            if self.n > 0 {
                return None;
            }
            self.n = 1;
            return Some(0);
        }
        self.ensure_dedup_synced();
        let h = Dedup::hash_row(row);
        let id = self.n;
        let rows = &self.rows;
        let dup = match self.k {
            1 => {
                let r0 = row[0];
                self.dedup.find_or_insert(h, id, |q| rows.get(q, 0) == r0).is_some()
            }
            2 => {
                let (r0, r1) = (row[0], row[1]);
                self.dedup.find_or_insert(h, id, |q| rows.get(q, 0) == r0 && rows.get(q, 1) == r1).is_some()
            }
            3 => {
                let (r0, r1, r2) = (row[0], row[1], row[2]);
                self.dedup
                    .find_or_insert(h, id, |q| rows.get(q, 0) == r0 && rows.get(q, 1) == r1 && rows.get(q, 2) == r2)
                    .is_some()
            }
            4 => {
                let (r0, r1, r2, r3) = (row[0], row[1], row[2], row[3]);
                self.dedup
                    .find_or_insert(h, id, |q| {
                        rows.get(q, 0) == r0 && rows.get(q, 1) == r1 && rows.get(q, 2) == r2 && rows.get(q, 3) == r3
                    })
                    .is_some()
            }
            _ => self.dedup.find_or_insert(h, id, |q| row.iter().enumerate().all(|(c, &v)| rows.get(q, c) == v)).is_some(),
        };
        if dup {
            return None;
        }
        self.rows.extend_from_slice(row);
        self.n += 1;
        Some(id)
    }

    /// Inserts all `len` dense rows from columnar slices `cols` (one slice per head column, each at least `len` long).
    /// Batches dedup and appends all new unique rows in a single `Rows::extend_from_slice` call.
    pub fn push_dense_unique(&mut self, cols: &[&[i64]], len: usize) -> u32 {
        debug_assert_eq!(cols.len(), self.k);
        if len == 0 {
            return 0;
        }
        if self.n >= self.row_cap {
            self.capped = true;
            return 0;
        }
        if self.k == 0 {
            return if self.push_unique(&[]).is_some() { 1 } else { 0 };
        }
        self.ensure_dedup_synced();
        let cap_room = (self.row_cap - self.n) as usize;
        self.dedup.reserve(len.min(cap_room));
        let k = self.k;
        let base_n = self.n;
        let mut batch = std::mem::take(&mut self.scratch);
        batch.clear();
        batch.reserve(len.min(cap_room) * k);
        let mut added = 0u32;
        let rows = &self.rows;
        match k {
            1 => {
                let c0 = cols[0];
                for &v0 in c0.iter().take(len) {
                    let h = rerail_blocks::mix(rerail_blocks::SEED, v0);
                    let id = base_n + added;
                    if id >= self.row_cap {
                        self.capped = true;
                        break;
                    }
                    let dup = self
                        .dedup
                        .find_or_insert_reserved(h, id, |q| {
                            if q < base_n { rows.get(q, 0) == v0 } else { batch[(q - base_n) as usize] == v0 }
                        })
                        .is_some();
                    if !dup {
                        batch.push(v0);
                        added += 1;
                    }
                }
            }
            2 => {
                let (c0, c1) = (cols[0], cols[1]);
                for r in 0..len {
                    let (v0, v1) = (c0[r], c1[r]);
                    let h = rerail_blocks::mix(rerail_blocks::mix(rerail_blocks::SEED, v0), v1);
                    let id = base_n + added;
                    if id >= self.row_cap {
                        self.capped = true;
                        break;
                    }
                    let dup = self
                        .dedup
                        .find_or_insert_reserved(h, id, |q| {
                            if q < base_n {
                                rows.get(q, 0) == v0 && rows.get(q, 1) == v1
                            } else {
                                let off = (q - base_n) as usize * 2;
                                batch[off] == v0 && batch[off + 1] == v1
                            }
                        })
                        .is_some();
                    if !dup {
                        batch.push(v0);
                        batch.push(v1);
                        added += 1;
                    }
                }
            }
            3 => {
                let (c0, c1, c2) = (cols[0], cols[1], cols[2]);
                for r in 0..len {
                    let (v0, v1, v2) = (c0[r], c1[r], c2[r]);
                    let h = rerail_blocks::mix(
                        rerail_blocks::mix(rerail_blocks::mix(rerail_blocks::SEED, v0), v1),
                        v2,
                    );
                    let id = base_n + added;
                    if id >= self.row_cap {
                        self.capped = true;
                        break;
                    }
                    let dup = self
                        .dedup
                        .find_or_insert_reserved(h, id, |q| {
                            if q < base_n {
                                rows.get(q, 0) == v0 && rows.get(q, 1) == v1 && rows.get(q, 2) == v2
                            } else {
                                let off = (q - base_n) as usize * 3;
                                batch[off] == v0 && batch[off + 1] == v1 && batch[off + 2] == v2
                            }
                        })
                        .is_some();
                    if !dup {
                        batch.push(v0);
                        batch.push(v1);
                        batch.push(v2);
                        added += 1;
                    }
                }
            }
            4 => {
                let (c0, c1, c2, c3) = (cols[0], cols[1], cols[2], cols[3]);
                for r in 0..len {
                    let (v0, v1, v2, v3) = (c0[r], c1[r], c2[r], c3[r]);
                    let h = rerail_blocks::mix(
                        rerail_blocks::mix(
                            rerail_blocks::mix(rerail_blocks::mix(rerail_blocks::SEED, v0), v1),
                            v2,
                        ),
                        v3,
                    );
                    let id = base_n + added;
                    if id >= self.row_cap {
                        self.capped = true;
                        break;
                    }
                    let dup = self
                        .dedup
                        .find_or_insert_reserved(h, id, |q| {
                            if q < base_n {
                                rows.get(q, 0) == v0
                                    && rows.get(q, 1) == v1
                                    && rows.get(q, 2) == v2
                                    && rows.get(q, 3) == v3
                            } else {
                                let off = (q - base_n) as usize * 4;
                                batch[off] == v0
                                    && batch[off + 1] == v1
                                    && batch[off + 2] == v2
                                    && batch[off + 3] == v3
                            }
                        })
                        .is_some();
                    if !dup {
                        batch.push(v0);
                        batch.push(v1);
                        batch.push(v2);
                        batch.push(v3);
                        added += 1;
                    }
                }
            }
            _ => {
                for r in 0..len {
                    let mut h = rerail_blocks::SEED;
                    for col in cols {
                        h = rerail_blocks::mix(h, col[r]);
                    }
                    let id = base_n + added;
                    if id >= self.row_cap {
                        self.capped = true;
                        break;
                    }
                    let dup = self
                        .dedup
                        .find_or_insert_reserved(h, id, |q| {
                            if q < base_n {
                                cols.iter().enumerate().all(|(c, col)| rows.get(q, c) == col[r])
                            } else {
                                let off = (q - base_n) as usize * k;
                                cols.iter().enumerate().all(|(c, col)| batch[off + c] == col[r])
                            }
                        })
                        .is_some();
                    if !dup {
                        for col in cols {
                            batch.push(col[r]);
                        }
                        added += 1;
                    }
                }
            }
        }
        if added > 0 {
            self.rows.extend_from_slice(&batch);
            self.n += added;
        }
        self.scratch = batch;
        added
    }

    /// Inserts all live rows from columnar slices `cols` (one slice per head column) masked by `live` bitwords.
    /// Returns the number of new distinct rows added.
    pub fn push_chunk_unique(&mut self, cols: &[&[i64]], live: &[u64]) -> u32 {
        debug_assert_eq!(cols.len(), self.k);
        if self.n >= self.row_cap {
            self.capped = true;
            return 0;
        }
        if self.k == 0 {
            if live.iter().any(|&w| w != 0) && self.push_unique(&[]).is_some() {
                return 1;
            }
            return 0;
        }
        let nlive: usize = live.iter().map(|w| w.count_ones() as usize).sum();
        if nlive == 0 {
            return 0;
        }
        self.ensure_dedup_synced();
        let cap_room = (self.row_cap - self.n) as usize;
        self.dedup.reserve(nlive.min(cap_room));
        let k = self.k;
        let base_n = self.n;
        let mut batch = std::mem::take(&mut self.scratch);
        batch.clear();
        batch.reserve(nlive.min(cap_room) * k);
        let mut added = 0u32;
        let rows = &self.rows;
        'outer: for (wi, &word) in live.iter().enumerate() {
            let mut m = word;
            let base = wi * 64;
            while m != 0 {
                let b = m.trailing_zeros() as usize;
                m &= m - 1;
                let r = base + b;
                let id = base_n + added;
                if id >= self.row_cap {
                    self.capped = true;
                    break 'outer;
                }
                match k {
                    1 => {
                        let v0 = cols[0][r];
                        let h = rerail_blocks::mix(rerail_blocks::SEED, v0);
                        let dup = self
                            .dedup
                            .find_or_insert_reserved(h, id, |q| {
                                if q < base_n { rows.get(q, 0) == v0 } else { batch[(q - base_n) as usize] == v0 }
                            })
                            .is_some();
                        if !dup {
                            batch.push(v0);
                            added += 1;
                        }
                    }
                    2 => {
                        let (v0, v1) = (cols[0][r], cols[1][r]);
                        let h = rerail_blocks::mix(rerail_blocks::mix(rerail_blocks::SEED, v0), v1);
                        let dup = self
                            .dedup
                            .find_or_insert_reserved(h, id, |q| {
                                if q < base_n {
                                    rows.get(q, 0) == v0 && rows.get(q, 1) == v1
                                } else {
                                    let off = (q - base_n) as usize * 2;
                                    batch[off] == v0 && batch[off + 1] == v1
                                }
                            })
                            .is_some();
                        if !dup {
                            batch.push(v0);
                            batch.push(v1);
                            added += 1;
                        }
                    }
                    3 => {
                        let (v0, v1, v2) = (cols[0][r], cols[1][r], cols[2][r]);
                        let h = rerail_blocks::mix(
                            rerail_blocks::mix(rerail_blocks::mix(rerail_blocks::SEED, v0), v1),
                            v2,
                        );
                        let dup = self
                            .dedup
                            .find_or_insert_reserved(h, id, |q| {
                                if q < base_n {
                                    rows.get(q, 0) == v0 && rows.get(q, 1) == v1 && rows.get(q, 2) == v2
                                } else {
                                    let off = (q - base_n) as usize * 3;
                                    batch[off] == v0 && batch[off + 1] == v1 && batch[off + 2] == v2
                                }
                            })
                            .is_some();
                        if !dup {
                            batch.push(v0);
                            batch.push(v1);
                            batch.push(v2);
                            added += 1;
                        }
                    }
                    4 => {
                        let (v0, v1, v2, v3) = (cols[0][r], cols[1][r], cols[2][r], cols[3][r]);
                        let h = rerail_blocks::mix(
                            rerail_blocks::mix(
                                rerail_blocks::mix(rerail_blocks::mix(rerail_blocks::SEED, v0), v1),
                                v2,
                            ),
                            v3,
                        );
                        let dup = self
                            .dedup
                            .find_or_insert_reserved(h, id, |q| {
                                if q < base_n {
                                    rows.get(q, 0) == v0
                                        && rows.get(q, 1) == v1
                                        && rows.get(q, 2) == v2
                                        && rows.get(q, 3) == v3
                                } else {
                                    let off = (q - base_n) as usize * 4;
                                    batch[off] == v0
                                        && batch[off + 1] == v1
                                        && batch[off + 2] == v2
                                        && batch[off + 3] == v3
                                }
                            })
                            .is_some();
                        if !dup {
                            batch.push(v0);
                            batch.push(v1);
                            batch.push(v2);
                            batch.push(v3);
                            added += 1;
                        }
                    }
                    _ => {
                        let mut h = rerail_blocks::SEED;
                        for col in cols {
                            h = rerail_blocks::mix(h, col[r]);
                        }
                        let dup = self
                            .dedup
                            .find_or_insert_reserved(h, id, |q| {
                                if q < base_n {
                                    cols.iter().enumerate().all(|(c, col)| rows.get(q, c) == col[r])
                                } else {
                                    let off = (q - base_n) as usize * k;
                                    cols.iter().enumerate().all(|(c, col)| batch[off + c] == col[r])
                                }
                            })
                            .is_some();
                        if !dup {
                            for col in cols {
                                batch.push(col[r]);
                            }
                            added += 1;
                        }
                    }
                }
            }
        }
        if added > 0 {
            self.rows.extend_from_slice(&batch);
            self.n += added;
        }
        self.scratch = batch;
        added
    }

    /// Ensures an order answering `keys` exists (creating one on demand for internal cone probes) and syncs it to `0..n`.
    /// Returns its index in `self.orders`.
    pub fn ensure_order(&mut self, keys: &[usize], hashed: bool) -> usize {
        self.ensure_order_upto(keys, hashed, self.n)
    }

    /// Ensures an order answering `keys` exists and syncs it to `0..upto` (used during semi-naive recursive rounds with
    /// `upto = self.round_start` so emitting new rows mid-round never triggers repeated full re-sorts).
    pub fn ensure_order_upto(&mut self, keys: &[usize], hashed: bool, upto: u32) -> usize {
        if let Some(i) = self.orders.iter().position(|o| o.answers(keys) && (o.hashed > 0) == hashed) {
            self.orders[i].sync(&self.rows, self.k, upto);
            return i;
        }
        let mut cols: Vec<usize> = keys.to_vec();
        for c in 0..self.k {
            if !cols.contains(&c) {
                cols.push(c);
            }
        }
        let mut ord = if hashed {
            LocalOrder::hash_led(cols, keys.len())
        } else {
            LocalOrder::key_led_with_keys(cols, keys.len())
        };
        ord.sync(&self.rows, self.k, upto);
        self.orders.push(ord);
        self.orders.len() - 1
    }

    /// Probes ONLY the active semi-naive `delta = (lo, hi)` rows matching `key_vals` on `key_cols` without syncing
    /// or re-sorting any full `0..round_start` relation order. Builds a compact O(hi - lo) chained hash index on
    /// first probe of the round and reuses its buffers across rounds.
    pub fn probe_delta(&mut self, key_cols: &[usize], key_vals: &[i64], matches: &mut Vec<u32>) {
        let (lo, hi) = self.delta;
        if lo >= hi {
            return;
        }
        if key_cols.is_empty() {
            matches.extend(lo..hi);
            return;
        }
        let len = (hi - lo) as usize;
        if len <= 16 {
            for id in lo..hi {
                if key_cols.iter().zip(key_vals).all(|(&c, &v)| self.rows.get(id, c) == v) {
                    matches.push(id);
                }
            }
            return;
        }
        let idx = if let Some(i) = self.delta_indexes.iter().position(|d| d.cols == key_cols) {
            i
        } else {
            self.delta_indexes.push(DeltaIndex {
                range: (0, 0),
                cols: key_cols.to_vec(),
                head: Vec::new(),
                next: Vec::new(),
                mask: 0,
                scratch_cols: Vec::new(),
            });
            self.delta_indexes.len() - 1
        };
        let di = &mut self.delta_indexes[idx];
        if di.range != (lo, hi) {
            di.rebuild(&self.rows, lo, hi);
        }
        di.probe(&self.rows, key_vals, matches);
    }

    /// Syncs all existing orders to `0..n`.
    pub fn sync_orders(&mut self) {
        for o in &mut self.orders {
            o.sync(&self.rows, self.k, self.n);
        }
    }

    /// Closes the current round: sets `delta = (round_start, n)` and advances `round_start = n`.
    /// Orders are synced lazily on demand by `ensure_order` / `ensure_order_upto` / `into_held`, avoiding O(rounds * N)
    /// order rebuilds for recursive relations that are only scanned via `HeadDelta` and never probed.
    /// Returns `true` if any new rows were produced in this round.
    pub fn advance_round(&mut self) -> bool {
        let lo = self.round_start;
        let hi = self.n;
        self.delta = (lo, hi);
        self.round_start = hi;
        hi > lo
    }

    /// Closes the current round without eagerly re-syncing `orders`: sets `delta = (round_start, n)` and advances
    /// `round_start = n`. Probe sites (`ensure_order` / `ensure_order_upto` / `into_held`) sync orders lazily on
    /// demand, avoiding O(rounds * rows) re-sorts and allocations for scan-only recursive relations.
    pub fn advance_round_lazy(&mut self) -> bool {
        let lo = self.round_start;
        let hi = self.n;
        self.delta = (lo, hi);
        self.round_start = hi;
        hi > lo
    }

    /// Freezes this relation into a `HeldRel` for publishing a `HeadRole::Exit` head to `RunAt::publish_exit`,
    /// freezing zero-copy whenever `ndead == 0` and rows already lie in `<= 64` natural ascending runs on
    /// `first_order` (avoiding wasted sorts/copies), while sorting explicitly `ordered`/`kept` or heavily
    /// scrambled relations into a single canonical `OneRun`.
    pub fn into_held(mut self) -> HeldRel {
        let k = self.k;
        let natural_runs = |rows: &Rows, n: u32, cols: &[usize], max_runs: usize| -> Option<Vec<(u32, u32, Vec<usize>)>> {
            if n == 0 || cols.is_empty() {
                return Some(Vec::new());
            }
            let mut runs = Vec::new();
            let mut r0 = 0u32;
            for id in 1..n {
                let mut gt = false;
                for &c in cols {
                    let a = rows.get(id - 1, c);
                    let b = rows.get(id, c);
                    if a < b {
                        break;
                    }
                    if a > b {
                        gt = true;
                        break;
                    }
                }
                if gt {
                    if runs.len() + 1 >= max_runs {
                        return None;
                    }
                    runs.push((r0, id, cols.to_vec()));
                    r0 = id;
                }
            }
            runs.push((r0, n, cols.to_vec()));
            Some(runs)
        };
        let max_natural = if self.ordered || self.kept { 1 } else { 64 };
        let (rows, n, lying) = if self.n == 0 || k == 0 {
            let n = self.n as usize;
            (self.rows.freeze(n), n, Vec::new())
        } else if self.ndead == 0
            && !self.first_order.is_empty()
            && let Some(runs) = natural_runs(&self.rows, self.n, &self.first_order, max_natural)
        {
            let n = self.n as usize;
            (self.rows.freeze(n), n, runs)
        } else if !self.first_order.is_empty() {
            let order_cols = self.first_order.clone();
            let already_synced = self
                .orders
                .iter()
                .position(|o| o.hashed == 0 && o.upto == self.n && o.cols.starts_with(&order_cols));
            let live_n = (self.n - self.ndead) as usize;
            let mut out = Rows::living(k, if self.kept { Life::Kept } else { Life::Run });
            const GATHER_BATCH: usize = 1024;
            if already_synced.is_none() && self.ndead == 0 && (k == 1 || k == 2 || k == 3) {
                // Direct contiguous tuple sort: avoids building and dropping a throwaway `LocalOrderBlock`
                // (`Block::anon` mmap + fences + prints) and eliminates random gather cache misses.
                let mut lying_cols = order_cols.clone();
                for c in 0..k {
                    if !lying_cols.contains(&c) {
                        lying_cols.push(c);
                    }
                }
                let total = self.n as usize;
                let mut batch = Vec::with_capacity(GATHER_BATCH * k);
                match k {
                    1 => {
                        let mut c0 = vec![0i64; total];
                        self.rows.read_range(0, 0, &mut c0);
                        c0.sort_unstable();
                        out.extend_from_slice(&c0);
                    }
                    2 => {
                        const READ_CHUNK: usize = 4096;
                        let (o0, o1) = (lying_cols[0], lying_cols[1]);
                        let mut k0 = [0i64; READ_CHUNK];
                        let mut k1 = [0i64; READ_CHUNK];
                        let mut pairs: Vec<(i64, i64)> = Vec::with_capacity(total);
                        let mut at = 0usize;
                        while at < total {
                            let len = (total - at).min(READ_CHUNK);
                            self.rows.read_range(o0, at as u32, &mut k0[..len]);
                            self.rows.read_range(o1, at as u32, &mut k1[..len]);
                            for i in 0..len {
                                pairs.push((k0[i], k1[i]));
                            }
                            at += len;
                        }
                        pairs.sort_unstable();
                        for chunk in pairs.chunks(GATHER_BATCH) {
                            batch.clear();
                            if o0 == 0 {
                                for &(a, b) in chunk {
                                    batch.push(a);
                                    batch.push(b);
                                }
                            } else {
                                for &(a, b) in chunk {
                                    batch.push(b);
                                    batch.push(a);
                                }
                            }
                            out.extend_from_slice(&batch);
                        }
                    }
                    3 => {
                        const READ_CHUNK: usize = 4096;
                        let (o0, o1, o2) = (lying_cols[0], lying_cols[1], lying_cols[2]);
                        let mut k0 = [0i64; READ_CHUNK];
                        let mut k1 = [0i64; READ_CHUNK];
                        let mut k2 = [0i64; READ_CHUNK];
                        let mut triples: Vec<(i64, i64, i64)> = Vec::with_capacity(total);
                        let mut at = 0usize;
                        while at < total {
                            let len = (total - at).min(READ_CHUNK);
                            self.rows.read_range(o0, at as u32, &mut k0[..len]);
                            self.rows.read_range(o1, at as u32, &mut k1[..len]);
                            self.rows.read_range(o2, at as u32, &mut k2[..len]);
                            for i in 0..len {
                                triples.push((k0[i], k1[i], k2[i]));
                            }
                            at += len;
                        }
                        triples.sort_unstable();
                        let mut row = [0i64; 3];
                        for chunk in triples.chunks(GATHER_BATCH) {
                            batch.clear();
                            for &(a, b, c) in chunk {
                                row[o0] = a;
                                row[o1] = b;
                                row[o2] = c;
                                batch.extend_from_slice(&row);
                            }
                            out.extend_from_slice(&batch);
                        }
                    }
                    _ => unreachable!(),
                }
                let lying = if live_n > 0 { vec![(0u32, live_n as u32, lying_cols)] } else { Vec::new() };
                (out.freeze(live_n), live_n, lying)
            } else {
                let oi = if let Some(i) = already_synced {
                    i
                } else if let Some(i) = self.orders.iter().position(|o| o.hashed == 0 && o.cols.starts_with(&order_cols)) {
                    self.orders[i].sync(&self.rows, k, self.n);
                    i
                } else {
                    let mut cols = order_cols.clone();
                    for c in 0..k {
                        if !cols.contains(&c) {
                            cols.push(c);
                        }
                    }
                    let mut ord = LocalOrder::key_led_with_keys(cols, order_cols.len());
                    ord.sync(&self.rows, k, self.n);
                    self.orders.push(ord);
                    self.orders.len() - 1
                };
                let sorted_ids = self.orders[oi].ids();
                let lying_cols = self.orders[oi].cols.clone();
                let mut batch = Vec::with_capacity(GATHER_BATCH * k);
                if self.ndead == 0 && k == 2 {
                    let total = self.n as usize;
                    let mut c0 = vec![0i64; total];
                    let mut c1 = vec![0i64; total];
                    self.rows.read_range(0, 0, &mut c0);
                    self.rows.read_range(1, 0, &mut c1);
                    for chunk in sorted_ids.chunks(GATHER_BATCH) {
                        batch.clear();
                        for &id in chunk {
                            let idx = id as usize;
                            batch.push(c0[idx]);
                            batch.push(c1[idx]);
                        }
                        out.extend_from_slice(&batch);
                    }
                } else if self.ndead == 0 && k == 1 {
                    let total = self.n as usize;
                    let mut c0 = vec![0i64; total];
                    self.rows.read_range(0, 0, &mut c0);
                    for chunk in sorted_ids.chunks(GATHER_BATCH) {
                        batch.clear();
                        for &id in chunk {
                            batch.push(c0[id as usize]);
                        }
                        out.extend_from_slice(&batch);
                    }
                } else {
                    for &id in sorted_ids {
                        if self.is_dead(id) {
                            continue;
                        }
                        for c in 0..k {
                            batch.push(self.rows.get(id, c));
                        }
                        if batch.len() >= GATHER_BATCH * k {
                            out.extend_from_slice(&batch);
                            batch.clear();
                        }
                    }
                    if !batch.is_empty() {
                        out.extend_from_slice(&batch);
                    }
                }
                let lying = if live_n > 0 { vec![(0u32, live_n as u32, lying_cols)] } else { Vec::new() };
                (out.freeze(live_n), live_n, lying)
            }
        } else if self.ndead == 0 {
            let n = self.n as usize;
            let lying = if n > 0 && k > 0 {
                if n == 1 {
                    vec![(0u32, 1u32, (0..k).collect())]
                } else {
                    let mut cols: Vec<usize> = Vec::with_capacity(k);
                    let mut used = vec![false; k];
                    'next_col: loop {
                        for (c, slot) in used.iter_mut().enumerate().take(k) {
                            if *slot {
                                continue;
                            }
                            let mut nondec = true;
                            for i in 1..self.n {
                                let same_prefix = cols.iter().all(|&p| self.rows.get(i - 1, p) == self.rows.get(i, p));
                                if same_prefix && self.rows.get(i, c) < self.rows.get(i - 1, c) {
                                    nondec = false;
                                    break;
                                }
                            }
                            if nondec {
                                cols.push(c);
                                *slot = true;
                                continue 'next_col;
                            }
                        }
                        break;
                    }
                    if cols.is_empty() { Vec::new() } else { vec![(0u32, self.n, cols)] }
                }
            } else {
                Vec::new()
            };
            (self.rows.freeze(n), n, lying)
        } else {
            let live_n = (self.n - self.ndead) as usize;
            let mut out = Rows::living(k, if self.kept { Life::Kept } else { Life::Run });
            let mut row = vec![0i64; k];
            for id in 0..self.n {
                if self.is_dead(id) {
                    continue;
                }
                for (c, slot) in row.iter_mut().enumerate() {
                    *slot = self.rows.get(id, c);
                }
                out.extend_from_slice(&row);
            }
            (out.freeze(live_n), live_n, Vec::new())
        };
        HeldRel {
            name: Some(self.name),
            k,
            base: false,
            types: self.types,
            rows,
            n,
            ndead: 0,
            dead: Vector::new(),
            lying,
            kept: Vec::new(),
            sketches: Vec::new(),
            view: None,
            keyed: None,
            from: None,
            start: None,
            shared_orders: std::sync::Arc::default(),
        }
    }
}

/// Collection of working head relations for a component or cone (`None` for `HeadRole::Streamed` heads, which never
/// materialize).
pub struct LocalRels {
    rels: Vec<Option<LocalRel>>,
}

impl LocalRels {
    /// Allocates `LocalRel`s for all `Exit` and `Local` heads (skipping `Streamed` heads), using each head's planned
    /// first order from `first_orders` and any producer-written extra orders.
    pub fn for_heads(heads: &[HeadInfo], first_orders: &[Vec<usize>], producer_writes: &[crate::ProducerWrite]) -> Self {
        let rels = heads
            .iter()
            .enumerate()
            .map(|(i, info)| {
                if info.role == HeadRole::Streamed {
                    return None;
                }
                let first = first_orders.get(i).map(Vec::as_slice).unwrap_or(&[]);
                let extra: Vec<(&[usize], usize)> = producer_writes
                    .iter()
                    .filter(|w| w.rel == i)
                    .map(|w| {
                        let hashed = if w.form == rerail_logic_core::code_rule_dsl::logic::access::Form::WaveHashOrder { w.cols.len() } else { 0 };
                        (w.cols.as_slice(), hashed)
                    })
                    .collect();
                Some(LocalRel::new(info, first, &extra))
            })
            .collect();
        LocalRels { rels }
    }

    pub fn get(&self, i: usize) -> Option<&LocalRel> {
        self.rels.get(i)?.as_ref()
    }

    pub fn get_mut(&mut self, i: usize) -> Option<&mut LocalRel> {
        self.rels.get_mut(i)?.as_mut()
    }

    /// Sets the width cap on all materialized heads (decision 0462).
    pub fn set_row_cap_all(&mut self, cap: usize) {
        for r in self.rels.iter_mut().flatten() {
            r.set_row_cap(cap);
        }
    }

    /// Returns names of any heads that hit `row_cap`.
    pub fn capped_heads(&self) -> Vec<String> {
        self.rels.iter().flatten().filter(|r| r.capped).map(|r| r.name.clone()).collect()
    }

    /// Advances the semi-naive round across all materialized relations; returns `true` if any relation grew.
    pub fn advance_all(&mut self) -> bool {
        let mut any = false;
        for r in self.rels.iter_mut().flatten() {
            if r.advance_round() {
                any = true;
            }
        }
        any
    }

    /// Takes head `i` and freezes it zero-copy into a `HeldRel` for `RunAt::publish_exit`.
    pub fn take_exit(&mut self, i: usize) -> Option<HeldRel> {
        self.rels.get_mut(i)?.take().map(LocalRel::into_held)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(name: &str, k: usize, role: HeadRole) -> HeadInfo {
        HeadInfo { name: name.into(), k, types: vec![b'i'; k], role, ordered: false, kept: false, lattice: None }
    }

    #[test]
    fn dedup_chunk_push_orders_and_delta_rounds() {
        let heads = vec![info("reach", 2, HeadRole::Exit), info("tmp", 2, HeadRole::Streamed)];
        let mut locals = LocalRels::for_heads(&heads, &[vec![0, 1], vec![0, 1]], &[]);
        assert!(locals.get(1).is_none(), "Streamed head allocates no LocalRel");
        let r = locals.get_mut(0).unwrap();

        // Round 0: chunk push with duplicates and dead lane bits.
        let c0 = [1i64, 2, 1, 3];
        let c1 = [10i64, 20, 10, 30];
        // Live bits: lanes 0, 1, 2 (duplicate of 0), lane 3 masked out.
        let added = r.push_chunk_unique(&[&c0, &c1], &[0b0111]);
        assert_eq!(added, 2);
        assert_eq!(r.len(), 2);
        assert!(r.advance_round());
        assert_eq!(r.delta, (0, 2));

        // Probe key-led order and hash-led order.
        let key_ix = r.ensure_order(&[0], false);
        let hash_ix = r.ensure_order(&[1], true);
        let mut out = Vec::new();
        r.orders[key_ix].probe(&r.rows, &[2], None, &mut out);
        assert_eq!(out, vec![1]);
        out.clear();
        r.orders[hash_ix].probe(&r.rows, &[10], None, &mut out);
        assert_eq!(out, vec![0]);

        // Round 1: add one more row, check delta range filtering.
        assert_eq!(r.push_unique(&[2, 25]), Some(2));
        assert_eq!(r.push_unique(&[2, 20]), None);
        assert!(r.advance_round());
        assert_eq!(r.delta, (2, 3));

        // Orders sync lazily on demand (`ensure_order`).
        assert_eq!(r.ensure_order(&[0], false), key_ix);
        out.clear();
        r.orders[key_ix].probe(&r.rows, &[2], Some(r.delta), &mut out);
        assert_eq!(out, vec![2]);

        // Ranged probe on col 1 for key col 0 = 2.
        out.clear();
        r.orders[key_ix].probe_ranged(&r.rows, &[2], Some((21, true)), Some((30, true)), None, &mut out);
        assert_eq!(out, vec![2]);

        // Round 2: no new rows => fixpoint.
        assert!(!r.advance_round());

        // Zero-copy freeze into HeldRel for exit publishing.
        let held = locals.take_exit(0).unwrap();
        assert_eq!(held.n, 3);
        assert_eq!(held.k, 2);
        assert_eq!(held.name.as_deref(), Some("reach"));
    }

    #[test]
    fn lazy_rounds_streaming_merge_and_delta_index() {
        let heads = vec![info("tc", 2, HeadRole::Exit)];
        let mut locals = LocalRels::for_heads(&heads, &[vec![0, 1]], &[]);
        let r = locals.get_mut(0).unwrap();

        // Round 0: tiny delta (<= 16 rows) hits linear fast path without syncing full orders.
        for i in 0..8i64 {
            assert!(r.push_unique(&[i % 3, i * 100]).is_some());
        }
        assert!(r.advance_round_lazy());
        assert_eq!(r.delta, (0, 8));
        assert_eq!(r.orders[0].upto, 0, "advance_round_lazy must not eagerly sync orders");

        let mut out = Vec::new();
        r.probe_delta(&[0], &[1], &mut out);
        assert_eq!(out, vec![1, 4, 7]);
        assert_eq!(r.orders[0].upto, 0, "probe_delta must not sync full orders");

        // Round 1: larger delta (> 16 rows) builds DeltaIndex and walks in ascending id order.
        for i in 8..40i64 {
            assert!(r.push_unique(&[i % 5, i]).is_some());
        }
        assert!(r.advance_round_lazy());
        assert_eq!(r.delta, (8, 40));
        out.clear();
        r.probe_delta(&[0], &[3], &mut out);
        let expected: Vec<u32> = (8..40u32).filter(|&i| (i as i64) % 5 == 3).collect();
        assert_eq!(out, expected);

        // Two-column delta probe.
        out.clear();
        r.probe_delta(&[0, 1], &[3, 18], &mut out);
        assert_eq!(out, vec![18]);
        assert_eq!(r.orders[0].upto, 0, "probe_delta must leave full orders unsynced");

        // Now sync full order in two steps to exercise streaming merge (prev == 0 then prev > 0).
        let oi = r.ensure_order_upto(&[0], false, 20);
        assert_eq!(r.orders[oi].upto, 20);
        let oi2 = r.ensure_order_upto(&[0], false, 40);
        assert_eq!(oi, oi2);
        assert_eq!(r.orders[oi].upto, 40);
        out.clear();
        r.orders[oi].probe(&r.rows, &[2], None, &mut out);
        out.sort_unstable();
        let expected_full: Vec<u32> = (0..8u32)
            .filter(|&i| (i as i64) % 3 == 2)
            .chain((8..40u32).filter(|&i| (i as i64) % 5 == 2))
            .collect();
        assert_eq!(out, expected_full);
    }
}
