// The format 16 writer (decision 0434 §6, 0532), written in Rust directly: the host's writer (`f16::Writer`). The
// shape is simdjson's `tape_builder` and `tape_writer`: the state's named fields, each part a buffer named by its
// offset from the state, each cell a store at its column's offset from its block. The JIT's and the device's
// writer is the same writer in CLIF (`rerail_clif::writer`); the tests hold the three to the same bytes, and the
// state's layout to `rerail_clif::writer::State`'s.
//
// It reads nothing but its state and its parts: no `crate::` path, so that it compiles where it is included.

/// A block's nodes, and a checkpoint's.
pub const Z: u32 = 1024;
pub const K: u32 = 8;
/// A side list's sub-block.
pub const BLOCK: u32 = 256;
/// The header's bytes.
pub const HEAD16: u64 = 120;
pub const MAX_NODES: u32 = 1 << 30;
pub const NONE: u32 = u32::MAX;
/// The state's flag: each node is final as it is written (no `retag` or `set_start`), so the frontier is the count
/// and a block settles once the node after it opens or its last open node closes, as after a commit each node.
pub const FINAL_AS_WRITTEN: u32 = 4;
/// The state's flag: the tape is format 17 (AD-011), each node written into its group by the ops in `g17`, which every
/// entry below sends it to; `g17::HOLDS_PLACES` and `g17::HOLDS_LINES` say what it holds.
pub const G17: u32 = 8;

mod g17;
pub use g17::{HOLDS_LINES, HOLDS_PLACES, KEPT, KEPT_CLOSE, KEPT_NODE, Run17, Vars17, rooms as rooms17};
pub const MAGIC16: u64 = u64::from_le_bytes(*b"TMPTAPB6");
pub const MAGIC16Z: u64 = u64::from_le_bytes(*b"TMPTAPBZ");
/// An open node's frame: its node (u32 at 0), its children so far (4), its last child (8), its start (u64 at 16).
pub const OPEN: u64 = 24;
/// A block's table entry: its room (u32 at 0), its side area (4), whether it is final (8).
pub const TABLE: u64 = 16;
/// A final block's laid side-list parts: for each list, its start and length in `laid` (u32s).
pub const LAID_AT: u64 = 32;
/// A side area: its head (four lists' counts, u32s; the entries each list has room for, `C`, a u32; 4 bytes more), the
/// four lists' values (`C` u64s each), then their node offsets (`C` u16s each); at its block's table entry, its byte in
/// SIDES over `SIDE_UNIT`. A writer's own have room for `Z` (`SIDE_AREA`), and only those are given back and taken
/// again; the writers from the middle make each block's for its entries alone (`State::mid_areas`, decision 0726).
pub const SIDE_HEAD: u64 = 24;
pub const SIDE_UNIT: u64 = 8;
/// The ERROR node's code: the presence's bit a fault sets (`crate::ERROR_CODE` is this one).
pub const ERROR_CODE: u16 = 0;
/// A kind word's bit that says its code is MISSING (`f16::presence::FAULT` is this one), and its kind's bits.
pub const FAULT: u32 = 1 << 15;
pub const KIND_MASK: u32 = FAULT - 1;
pub const SIDE_AREA: u64 = SIDE_HEAD + 10 * 4 * Z as u64;
/// The scratch of the writers from the middle (decision 0726's Part 2b and 2c, "the chunk's scratch"), its own
/// buffer: a head of four u32s (the entries kept so far, the room for them, the side areas' units made, the blocks),
/// each block's four lists' masks of their rows (`Z` bits each), then the entries kept (`KEPT_ENTRY` bytes each: the
/// node, its list, its value), in any order. A run past the room keeps counting: the next run is given the count.
pub const KEPT_HEAD: usize = 16;
pub const KEPT_MASKS: usize = 4 * Z as usize / 8;
pub const KEPT_ENTRY: usize = 16;

/// The scratch's bytes for `blocks` blocks and room for `room` entries.
pub const fn kept_bytes(blocks: u32, room: u32) -> usize {
    KEPT_HEAD + blocks as usize * KEPT_MASKS + room as usize * KEPT_ENTRY
}

/// The scratch at `kept` (`kept_bytes(blocks, room)` of them) set for a run: no entry, its masks clear.
///
/// # Safety
/// `kept` holds `kept_bytes(blocks, room)` bytes, aligned to 8.
pub unsafe fn kept_init(kept: *mut u8, blocks: u32, room: u32) {
    // SAFETY: the caller's.
    unsafe {
        let k = kept as usize;
        st32(k, 0);
        st32(k + 4, room);
        st32(k + 8, 0);
        st32(k + 12, blocks);
        zero(k + KEPT_HEAD, (blocks as usize * KEPT_MASKS) as u64);
    }
}

/// The entries a run kept (`kept_init`'s scratch, after it): more than its room where it ran past it.
///
/// # Safety
/// As `kept_init`'s.
pub unsafe fn kept_count(kept: *const u8) -> u32 {
    // SAFETY: the caller's.
    unsafe { ld32(kept as usize) }
}

/// 16z: a piece's entry, its kinds, the smallest piece a repeat names and LZ4 is tried on.
pub const PIECE: u64 = 32;
pub const RAW: u32 = 0;
pub const LZ4: u32 = 1;
pub const REPEAT: u32 = 2;
pub const REPEAT_MIN: u64 = 8;
pub const LZ4_MIN: u64 = 16;
/// The LZ4 compressor's tables: a hash of `1 << LZ_HASH_LOG` u32s, then a chain of 64 Ki u16s; its attempts.
pub const LZ_HASH_LOG: u32 = 15;
pub const LZ_TABLES: u32 = (4 << LZ_HASH_LOG) + 2 * 65536;
pub const LZ_ATTEMPTS: i64 = 8;

/// The failures (`State::bad`).
pub mod fail {
    pub const BOUNDS: u32 = 1;
    pub const OUTSIDE: u32 = 2;
    pub const FINAL: u32 = 3;
    pub const NOT_OPEN: u32 = 4;
    pub const NO_OPEN: u32 = 5;
    pub const UNCLOSED: u32 = 6;
    pub const NUMBER: u32 = 7;
    pub const PASSED: u32 = 8;
    /// A walk whose arrays' widths are constants (a generated parser's) on a state with others.
    pub const WIDTHS: u32 = 9;
    /// A part with no room: `FULL + its number`.
    pub const FULL: u32 = 0x100;
}

/// The parts, by their place in `State::parts`.
pub mod part {
    pub const KINDS: usize = 0;
    pub const OPEN: usize = 1;
    pub const OUT: usize = 2;
    pub const TABLE: usize = 3;
    pub const SIDES: usize = 4;
    pub const FREE: usize = 5;
    pub const LAID: usize = 6;
    pub const LAID_AT: usize = 7;
    pub const PRESENCE: usize = 8;
    pub const LINES: usize = 9;
    pub const ROOMS: usize = 10;
    pub const ROOM_FREE: usize = 11;
    pub const PIECES: usize = 12;
    pub const SEEN: usize = 13;
    pub const CKPT: usize = 14;
    pub const LZ: usize = 15;
    pub const ERRORS: usize = 16;
    /// Format 17's (AD-011, `g17`): code bytes, line groups, escape masks, kept escapes, named codes, variables.
    pub const CODES17: usize = 17;
    pub const LINES17: usize = 18;
    pub const MASKS17: usize = 19;
    pub const KEPT17: usize = 20;
    pub const NAMED17: usize = 21;
    pub const VARS17: usize = 22;
    /// Format 17's ops' table (`OPS17`), for the ops a module defines in CLIF (`rerail_clif::writer::define_ops`).
    pub const OPS17: usize = 23;
    pub const COUNT: usize = 24;
}

/// A part: where it lies (an offset from the state's address), its capacity and what it holds, in bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Part {
    pub at: i64,
    pub cap: u64,
    pub len: u64,
}

/// The record of a document's nodes a walk keeps as it writes them (`Cursor::recording`).
pub use crate::aux_index::Nodes;

/// The writer's state: the document's constants, the writer's variables, its parts (`rerail_clif::writer::State`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    /// Each array's escape (slots, gaps, lengths): its widest value, which says the value is its side list's.
    pub esc: [u64; 3],
    pub source_len: u64,
    pub prev_start: u64,
    /// The arrays' widths; the checkpoints'; the side lists' values'.
    pub w: [u32; 3],
    pub cw: u32,
    pub vw: [u32; 4],
    /// The code byte's cutoff, and the numbers a prefix byte covers.
    pub cut: u32,
    pub per: u32,
    /// A block's bytes, and where each column starts in it (codes, slots, gaps, lengths, checkpoints).
    pub stride: u32,
    pub at: [u32; 5],
    /// 1: a presence a block is kept; 2: the tape is 16z; 4: each node final as written (`FINAL_AS_WRITTEN`).
    pub flags: u32,
    pub kw: u32,
    pub fw: u32,
    pub tag: u32,
    pub mark: u32,
    pub newlines: u32,
    /// The nodes so far; the first not yet committed.
    pub n: u32,
    pub frontier: u32,
    /// The first failure, and its node.
    pub bad: u32,
    pub bad_node: u32,
    pub open_len: u32,
    pub blocks: u32,
    /// 16z: the seen pieces' buckets; the LZ4 compressor's base, last input, next index, last offset and back.
    pub zbuckets: u32,
    pub zbase: u32,
    pub zprev: u32,
    pub znext: u32,
    pub zoff: u32,
    pub zback: u32,
    pub parts: [Part; part::COUNT],
}

/// An op's result: `Err` is a failure's code, already kept (`fail`).
type R = Result<(), u32>;

fn code(r: R) -> u32 {
    match r {
        Ok(()) => 0,
        Err(c) => c,
    }
}

// ---- bytes at an address ------------------------------------------------------------------------------------

#[inline(always)]
unsafe fn ld8(a: usize) -> u32 {
    // SAFETY: the caller's: `a` is in a part.
    u32::from(unsafe { (a as *const u8).read() })
}
#[inline(always)]
unsafe fn ld16(a: usize) -> u32 {
    // SAFETY: as `ld8`'s.
    u32::from(unsafe { (a as *const u16).read_unaligned() })
}
#[inline(always)]
unsafe fn ld32(a: usize) -> u32 {
    // SAFETY: as `ld8`'s.
    unsafe { (a as *const u32).read_unaligned() }
}
#[inline(always)]
unsafe fn ld64(a: usize) -> u64 {
    // SAFETY: as `ld8`'s.
    unsafe { (a as *const u64).read_unaligned() }
}
#[inline(always)]
unsafe fn st8(a: usize, v: u32) {
    // SAFETY: as `ld8`'s.
    unsafe { (a as *mut u8).write(v as u8) }
}
#[inline(always)]
unsafe fn st16(a: usize, v: u32) {
    // SAFETY: as `ld8`'s.
    unsafe { (a as *mut u16).write_unaligned(v as u16) }
}
#[inline(always)]
unsafe fn st32(a: usize, v: u32) {
    // SAFETY: as `ld8`'s.
    unsafe { (a as *mut u32).write_unaligned(v) }
}
#[inline(always)]
unsafe fn st64(a: usize, v: u64) {
    // SAFETY: as `ld8`'s.
    unsafe { (a as *mut u64).write_unaligned(v) }
}

/// The low `w` bytes' mask, all ones from 8.
#[inline(always)]
fn mask(w: u64) -> u64 {
    if w >= 8 { u64::MAX } else { (1u64 << (8 * w)) - 1 }
}

/// The cell of `w` bytes at `a`, written as a word: `v`'s bytes, the bytes past it kept.
#[inline(always)]
unsafe fn cell_put(a: usize, w: u64, v: u64) {
    // SAFETY: the caller's: the word at `a` is in a part.
    unsafe { cell_put_masked(a, mask(w), v) }
}
#[inline(always)]
unsafe fn cell_put_masked(a: usize, m: u64, v: u64) {
    // SAFETY: as `cell_put`'s.
    unsafe { st64(a, ld64(a) & !m | v & m) }
}
#[inline(always)]
unsafe fn cell_get(a: usize, w: u64) -> u64 {
    // SAFETY: as `cell_put`'s.
    unsafe { ld64(a) & mask(w) }
}

/// `len` bytes moved down or apart, a word at a time, the last word's bytes past `len` kept.
unsafe fn copy(to: usize, from: usize, len: u64) {
    let mut k = 0u64;
    // SAFETY: the caller's: both runs, and the word past each, are in parts.
    unsafe {
        while k + 8 <= len {
            st64(to + k as usize, ld64(from + k as usize));
            k += 8;
        }
        if len != k {
            cell_put(to + k as usize, len - k, ld64(from + k as usize));
        }
    }
}

/// `len` bytes (a multiple of 8) zeroed.
unsafe fn zero(to: usize, len: u64) {
    let mut k = 0u64;
    while k < len {
        // SAFETY: the caller's.
        unsafe { st64(to + k as usize, 0) };
        k += 8;
    }
}

/// `len` bytes of `v`'s, the bytes past `len` kept.
unsafe fn fill(to: usize, len: u64, v: u64) {
    let mut k = 0u64;
    // SAFETY: the caller's.
    unsafe {
        while k + 8 <= len {
            st64(to + k as usize, v);
            k += 8;
        }
        if len != k {
            cell_put(to + k as usize, len - k, v);
        }
    }
}

// ---- the state and its parts ----------------------------------------------------------------------------------

/// A side list `q` of an area: its count's address, its offsets', its values', and its count.
#[derive(Clone, Copy)]
struct List {
    count_at: usize,
    js: usize,
    vs: usize,
    count: u32,
}

impl List {
    unsafe fn of(area: usize, q: usize) -> List {
        // SAFETY: the caller's: `area` is a side area's.
        let (count, c) = unsafe { (ld32(area + 4 * q), ld32(area + 16) as usize) };
        let h = area + SIDE_HEAD as usize;
        List { count_at: area + 4 * q, vs: h + 8 * c * q, js: h + 32 * c + 2 * c * q, count }
    }
    unsafe fn j(&self, k: u32) -> u32 {
        // SAFETY: an entry of the list's room (`Z` of them).
        unsafe { ld16(self.js + 2 * k as usize) }
    }
    unsafe fn v(&self, k: u32) -> u64 {
        // SAFETY: as `j`'s.
        unsafe { ld64(self.vs + 8 * k as usize) }
    }

    /// The first entry not below `j` (the offsets ascend).
    unsafe fn find(&self, j: u32) -> u32 {
        let (mut lo, mut hi) = (0u32, self.count);
        while lo < hi {
            let mid = (lo + hi) >> 1;
            // SAFETY: `mid` is below the count.
            if unsafe { self.j(mid) } < j { lo = mid + 1 } else { hi = mid }
        }
        lo
    }

    /// Where entry `j` goes: past the last where the last is below it (entries come in row order but for a late
    /// close or a retag), else by `find`.
    unsafe fn place(&self, j: u32) -> u32 {
        // SAFETY: the last entry is in the list.
        if self.count != 0 && unsafe { self.j(self.count - 1) } >= j {
            // SAFETY: as above.
            return unsafe { self.find(j) };
        }
        self.count
    }

    /// Whether entry `k` is `j`'s.
    unsafe fn is(&self, k: u32, j: u32) -> bool {
        // SAFETY: `k` is below the count.
        k < self.count && unsafe { self.j(k) } == j
    }

    /// Entry `(j, v)` at `k`, the ones from `k` moved up one.
    unsafe fn insert(&self, k: u32, j: u32, v: u64) {
        // SAFETY: the list's room holds `Z` entries, one past each of a block's.
        unsafe {
            let mut m = self.count;
            while m > k {
                st16(self.js + 2 * m as usize, self.j(m - 1));
                st64(self.vs + 8 * m as usize, self.v(m - 1));
                m -= 1;
            }
            st16(self.js + 2 * k as usize, j);
            st64(self.vs + 8 * k as usize, v);
            st32(self.count_at, self.count + 1);
        }
    }

    /// Entry `k` removed, the ones after it moved down one.
    unsafe fn remove(&self, k: u32) {
        let last = self.count - 1;
        // SAFETY: as `insert`'s.
        unsafe {
            for m in k..last {
                st16(self.js + 2 * m as usize, self.j(m + 1));
                st64(self.vs + 8 * m as usize, self.v(m + 1));
            }
            st32(self.count_at, last);
        }
    }
}

/// A node's block, as an op uses it: its room's address and its side area's.
#[derive(Clone, Copy)]
struct Block {
    room: usize,
    area: usize,
}

/// Where the ops that write a node's cells (an open, a leaf, a close) take the widths from: the state's (`Run`, any
/// language), or constants (`Fixed`, a language whose widths the caller knows, as a generated parser knows the one
/// it makes): then a cell is one store of its width at a constant offset, not a word read and written under the
/// state's mask. The bytes are the same.
pub trait CellWidths {
    /// Array `a`'s width (0 slots, 1 gaps, 2 lengths).
    fn w(s: &State, a: usize) -> u32;
    /// Column `r`'s offset in a block's room (1 slots, 2 gaps, 3 lengths, 4 checkpoints).
    fn at(s: &State, r: usize) -> u32;
    /// Array `a`'s escape: its widest value.
    fn esc(s: &State, a: usize) -> u64;
    /// The cell at `a` of array `k`, `v` (at most its escape `m`).
    ///
    /// # Safety
    /// As `cell_put`'s.
    unsafe fn put(s: &State, k: usize, a: usize, m: u64, v: u64);
}

/// The state's widths.
pub struct Run;

impl CellWidths for Run {
    #[inline(always)]
    fn w(s: &State, a: usize) -> u32 {
        s.w[a]
    }
    #[inline(always)]
    fn at(s: &State, r: usize) -> u32 {
        s.at[r]
    }
    #[inline(always)]
    fn esc(s: &State, a: usize) -> u64 {
        s.esc[a]
    }
    #[inline(always)]
    unsafe fn put(_: &State, _: usize, a: usize, m: u64, v: u64) {
        // SAFETY: the caller's.
        unsafe { cell_put_masked(a, m, v) }
    }
}

/// Widths known to the caller: slots `S`, gaps `G`, lengths `L` bytes, the state's own (a debug build checks).
pub struct Fixed<const S: u32, const G: u32, const L: u32>;

impl<const S: u32, const G: u32, const L: u32> Fixed<S, G, L> {
    const W: [u32; 3] = [S, G, L];
    const AT: [u32; 5] = [0, Z, Z * (1 + S), Z * (1 + S + G), Z * (1 + S + G + L)];
}

impl<const S: u32, const G: u32, const L: u32> CellWidths for Fixed<S, G, L> {
    #[inline(always)]
    fn w(s: &State, a: usize) -> u32 {
        debug_assert_eq!(s.w, Self::W, "the state's widths are the caller's");
        let _ = s;
        Self::W[a]
    }
    #[inline(always)]
    fn at(s: &State, r: usize) -> u32 {
        debug_assert_eq!(s.at[r], Self::AT[r], "the state's columns are the caller's widths'");
        let _ = s;
        Self::AT[r]
    }
    #[inline(always)]
    fn esc(_: &State, a: usize) -> u64 {
        mask(u64::from(Self::W[a]))
    }
    #[inline(always)]
    unsafe fn put(_: &State, k: usize, a: usize, m: u64, v: u64) {
        // SAFETY: the caller's; a store of the cell's width, the bytes past it kept as the masked word keeps them.
        unsafe {
            match Self::W[k] {
                1 => st8(a, v as u32),
                2 => st16(a, v as u32),
                4 => st32(a, v as u32),
                8 => st64(a, v),
                _ => cell_put_masked(a, m, v),
            }
        }
    }
}

impl State {
    /// Part `k`'s address.
    #[inline(always)]
    fn part(&self, k: usize) -> usize {
        (self as *const State as usize).wrapping_add(self.parts[k].at as usize)
    }
    fn len(&self, k: usize) -> u64 {
        self.parts[k].len
    }
    fn set_len(&mut self, k: usize, len: u64) {
        self.parts[k].len = len;
    }
    /// A part's length grown to `len`.
    fn grow(&mut self, k: usize, len: u64) {
        if self.parts[k].len < len {
            self.parts[k].len = len;
        }
    }

    /// The first failure kept; `code`.
    fn fail<T>(&mut self, code: u32, node: u32) -> Result<T, u32> {
        if self.bad == 0 {
            self.bad = code;
            self.bad_node = node;
        }
        Err(code)
    }

    /// Fails as full unless part `k` holds `need` bytes.
    fn room(&mut self, k: usize, need: u64) -> R {
        if need > self.parts[k].cap {
            return self.fail(fail::FULL + k as u32, NONE);
        }
        Ok(())
    }

    fn z(&self) -> bool {
        self.flags & 2 != 0
    }

    /// Where the blocks' rooms lie: in 16, the tape; in 16z, their own part.
    fn rooms(&self) -> usize {
        if self.z() { self.part(part::ROOMS) } else { self.part(part::OUT) }
    }

    /// Block `b`'s table entry.
    fn entry(&self, b: u32) -> usize {
        self.part(part::TABLE) + b as usize * TABLE as usize
    }

    /// Block `b`'s room and side area.
    unsafe fn block(&self, b: u32) -> Block {
        let e = self.entry(b);
        // SAFETY: the caller's: block `b` is made.
        unsafe {
            Block {
                room: self.rooms().wrapping_add(ld32(e) as usize),
                area: self.part(part::SIDES).wrapping_add((ld32(e + 4) as usize).wrapping_mul(SIDE_UNIT as usize)),
            }
        }
    }

    /// The cell of node `j` of a block at `room` in array `a`.
    fn cell(&self, room: usize, a: usize, j: u32) -> usize {
        room + self.at[a + 1] as usize + j as usize * self.w[a] as usize
    }

    // ---- a node's cells -------------------------------------------------------------------------------------

    /// Node `j` of `block`'s value `v` in array `a` (0 slots, 1 gaps, 2 lengths): its cell, or its escape and its
    /// entry in its block's side list `a + 1`. A cell written again (`set_start`) drops the entry it had.
    ///
    /// Its widths `X`'s.
    #[inline(always)]
    unsafe fn put_at_x<X: CellWidths>(&mut self, a: usize, j: u32, v: u64, block: Block) {
        let esc = X::esc(self, a);
        // SAFETY: the caller's: `block` is made, `j` a row of it.
        unsafe {
            let list = List::of(block.area, a + 1);
            if v >= esc {
                let k = list.place(j);
                if list.is(k, j) {
                    st64(list.vs + 8 * k as usize, v);
                } else {
                    list.insert(k, j, v);
                }
            } else if list.count != 0 && list.j(list.count - 1) >= j {
                let k = list.find(j);
                if list.is(k, j) {
                    list.remove(k);
                }
            }
            X::put(self, a, block.room + X::at(self, a + 1) as usize + j as usize * X::w(self, a) as usize, esc, v.min(esc));
        }
    }

    /// Node `i`'s value in array `a` (`w_put`).
    unsafe fn put(&mut self, a: usize, i: u32, v: u64) -> R {
        // SAFETY: the caller's.
        unsafe { self.put_x::<Run>(a, i, v) }
    }

    /// `put`, its widths `X`'s.
    #[inline(always)]
    unsafe fn put_x<X: CellWidths>(&mut self, a: usize, i: u32, v: u64) -> R {
        // SAFETY: the caller's: node `i`'s block is made.
        unsafe {
            let block = self.block(i / Z);
            self.put_at_x::<X>(a, i % Z, v, block);
        }
        Ok(())
    }

    /// Node `i`'s value in array `a` as written: its cell, or its side-list entry where the cell is the escape.
    unsafe fn value(&self, a: usize, i: u32) -> u64 {
        let (b, j) = (i / Z, i % Z);
        // SAFETY: as `put`'s.
        unsafe {
            let block = self.block(b);
            let v = cell_get(self.cell(block.room, a, j), u64::from(self.w[a]));
            if v < self.esc[a] {
                return v;
            }
            let list = List::of(block.area, a + 1);
            let k = list.find(j);
            if k < list.count { list.v(k) } else { v }
        }
    }

    /// Node `j` of `block`'s code: its byte, and past the cut its side-list entry.
    unsafe fn put_code_at(&mut self, j: u32, number: u32, block: Block) {
        let cut = self.cut;
        // SAFETY: as `put_at`'s.
        unsafe {
            if number < cut {
                st8(block.room + j as usize, number);
                return;
            }
            let t = number - cut;
            st8(block.room + j as usize, cut + t / self.per);
            let list = List::of(block.area, 0);
            list.insert(list.place(j), j, u64::from(t % self.per));
        }
    }

    /// Node `j`'s checkpoint: `start` at the checkpoints' width.
    unsafe fn put_checkpoint(&mut self, room: usize, j: u32, start: u64) {
        // SAFETY: the caller's.
        unsafe { self.put_checkpoint_x::<Run>(room, j, start) }
    }

    /// `put_checkpoint`, its column's offset `X`'s.
    #[inline(always)]
    unsafe fn put_checkpoint_x<X: CellWidths>(&mut self, room: usize, j: u32, start: u64) {
        let a = room + X::at(self, 4) as usize + (j / K) as usize * self.cw as usize;
        // SAFETY: as `put_at`'s.
        unsafe { cell_put(a, u64::from(self.cw), start) };
    }

    // ---- blocks -----------------------------------------------------------------------------------------------

    /// Room for block `b` (zeroed), a side area, its table entry, its presence where kept.
    unsafe fn new_block(&mut self, b: u32) -> R {
        // SAFETY: the caller's.
        unsafe { self.new_block_with(b, true) }
    }

    /// `new_block`, with a side area of room for `Z` where `area`; else none yet (`NONE`: the writers from the middle's
    /// blocks, `mid_areas` makes each its own).
    unsafe fn new_block_with(&mut self, b: u32, area: bool) -> R {
        let stride = u64::from(self.stride);
        let b64 = u64::from(b);
        // The block's room: in 16 its place in the tape; in 16z one given back, else a new one.
        let room = if self.z() {
            let free = self.len(part::ROOM_FREE);
            if free == 0 {
                let made = self.len(part::ROOMS);
                self.room(part::ROOMS, made + stride)?;
                self.set_len(part::ROOMS, made + stride);
                made
            } else {
                self.set_len(part::ROOM_FREE, free - 4);
                // SAFETY: a room given back, in the part's length.
                u64::from(unsafe { ld32(self.part(part::ROOM_FREE) + free as usize - 4) })
            }
        } else {
            let room = b64 * stride + HEAD16;
            self.room(part::OUT, room + stride)?;
            self.grow(part::OUT, room + stride);
            room
        };
        let te = (b64 + 1) * TABLE;
        self.room(part::TABLE, te)?;
        // A side area given back (one with room for `Z`: a writer's own), else a new one.
        let mut k = NONE;
        let free = self.len(part::FREE);
        if area && free != 0 {
            self.set_len(part::FREE, free - 4);
            // SAFETY: as the room's; an area given back is in SIDES.
            unsafe {
                let a = ld32(self.part(part::FREE) + free as usize - 4);
                if ld32(self.part(part::SIDES) + a as usize * SIDE_UNIT as usize + 16) == Z {
                    k = a;
                }
            }
        }
        if area && k == NONE {
            let made = self.len(part::SIDES);
            self.room(part::SIDES, made + SIDE_AREA)?;
            self.set_len(part::SIDES, made + SIDE_AREA);
            k = (made / SIDE_UNIT) as u32;
        }
        // SAFETY: each in its part's room, checked above.
        unsafe {
            zero(self.rooms() + room as usize, stride);
            self.grow(part::TABLE, te);
            let e = self.entry(b);
            st32(e, room as u32);
            st32(e + 4, k);
            st32(e + 8, 0);
            if area {
                let block = self.block(b);
                st64(block.area, 0);
                st64(block.area + 8, 0);
                st32(block.area + 16, Z);
            }
        }
        self.blocks = b + 1;
        if self.flags & 1 != 0 {
            let bytes = u64::from(self.kw + self.fw) * 8;
            let need = (b64 + 2) * bytes;
            self.room(part::PRESENCE, need)?;
            self.grow(part::PRESENCE, need);
            // SAFETY: as above.
            unsafe { zero(self.part(part::PRESENCE) + ((b64 + 1) * bytes) as usize, bytes) };
        }
        Ok(())
    }

    /// Row `j`'s entry `v` in side list `q` of block `b`, from a cursor from the middle (decision 0726's Part 2b): its
    /// bit set in the list's mask (an atomic or: chunks write at once), and the entry kept in the scratch `kept`
    /// (`kept_init`'s) at the next place (an atomic add), past its room only counted. Part 2c makes each block's side
    /// area for its lists' rows (`mid_areas`) and places each entry at its rank among its mask's rows (`mid_place`).
    #[inline(always)]
    unsafe fn mid_entry(&self, b: u32, q: usize, j: u32, v: u64, kept: usize) {
        use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
        // SAFETY: the caller's: `kept` is the scratch of every block, `j` a row of block `b`.
        unsafe {
            let word = kept + KEPT_HEAD + b as usize * KEPT_MASKS + q * (Z as usize / 8) + 4 * (j / 32) as usize;
            AtomicU32::from_ptr(word as *mut u32).fetch_or(1u32 << (j % 32), Relaxed);
            let k = AtomicU32::from_ptr(kept as *mut u32).fetch_add(1, Relaxed);
            if k < ld32(kept + 4) {
                let blocks = ld32(kept + 12) as usize;
                let at = kept + KEPT_HEAD + blocks * KEPT_MASKS + k as usize * KEPT_ENTRY;
                st32(at, b * Z + j);
                st32(at + 4, q as u32);
                st64(at + 8, v);
            }
        }
    }

    /// Part 2c's first half (decision 0726): each block's side area made for its lists' rows (the masks in `kept`, the
    /// writers from the middle's), its counts set; a run whose entries ran past the scratch's room
    /// fails (`fail::FULL`): the next is given room for its count (`kept_count`).
    ///
    /// # Safety
    /// Every chunk's entries are kept (Part 2b is done); the blocks are `make_blocks`'.
    pub(crate) unsafe fn mid_areas(&mut self, kept: usize) -> R {
        // SAFETY: the caller's.
        unsafe {
            if ld32(kept) > ld32(kept + 4) {
                return self.fail(fail::FULL + part::SIDES as u32, 0);
            }
            for b in 0..self.blocks {
                let masks = kept + KEPT_HEAD + b as usize * KEPT_MASKS;
                let mut counts = [0u32; 4];
                for (q, c) in counts.iter_mut().enumerate() {
                    for w in 0..(Z / 32) as usize {
                        *c += ld32(masks + q * (Z as usize / 8) + 4 * w).count_ones();
                    }
                }
                let c = counts.iter().copied().max().unwrap_or(0);
                let made = self.len(part::SIDES);
                let end = made + SIDE_HEAD + 4 * 10 * u64::from(c);
                let end = end.next_multiple_of(SIDE_UNIT);
                self.room(part::SIDES, end)?;
                self.set_len(part::SIDES, end);
                let area = self.part(part::SIDES) + made as usize;
                for (q, &n) in counts.iter().enumerate() {
                    st32(area + 4 * q, n);
                }
                st32(area + 16, c);
                st32(area + 20, 0);
                st32(self.entry(b) + 4, (made / SIDE_UNIT) as u32);
            }
        }
        Ok(())
    }

    /// Part 2c's second half: the kept entries `from..to` (`mid_entry`'s) each at its rank among its list's mask's
    /// rows, in its block's area (`mid_areas`').
    ///
    /// # Safety
    /// Every chunk's entries are kept, `mid_areas` run; no other caller places these entries.
    pub(crate) unsafe fn mid_place(&self, kept: usize, from: u32, to: u32) {
        // SAFETY: the caller's.
        unsafe {
            let blocks = ld32(kept + 12) as usize;
            let to = to.min(ld32(kept)).min(ld32(kept + 4));
            for k in from..to {
                let at = kept + KEPT_HEAD + blocks * KEPT_MASKS + k as usize * KEPT_ENTRY;
                let (i, q, v) = (ld32(at), ld32(at + 4) as usize, ld64(at + 8));
                let (b, j) = (i / Z, i % Z);
                let masks = kept + KEPT_HEAD + b as usize * KEPT_MASKS + q * (Z as usize / 8);
                let mut r = (ld32(masks + 4 * (j / 32) as usize) & ((1u32 << (j % 32)) - 1)).count_ones();
                for w in 0..(j / 32) as usize {
                    r += ld32(masks + 4 * w).count_ones();
                }
                let list = List::of(self.block(b).area, q);
                st16(list.js + 2 * r as usize, j);
                st64(list.vs + 8 * r as usize, v);
            }
        }
    }

    /// `put_at_x` from a cursor from the middle: the cell, and past its escape the side list's entry (`mid_entry`).
    #[inline(always)]
    unsafe fn mid_put_x<X: CellWidths>(&self, a: usize, b: u32, j: u32, v: u64, block: Block, kept: usize) {
        let esc = X::esc(self, a);
        // SAFETY: the caller's.
        unsafe {
            if v >= esc {
                self.mid_entry(b, a + 1, j, v, kept);
            }
            X::put(self, a, block.room + X::at(self, a + 1) as usize + j as usize * X::w(self, a) as usize, esc, v.min(esc));
        }
    }

    /// `put_code_at` from a cursor from the middle.
    #[inline(always)]
    unsafe fn mid_code_at(&self, b: u32, j: u32, number: u32, block: Block, kept: usize) {
        let cut = self.cut;
        // SAFETY: as `mid_entry`'s.
        unsafe {
            if number < cut {
                st8(block.room + j as usize, number);
                return;
            }
            let t = number - cut;
            st8(block.room + j as usize, cut + t / self.per);
            self.mid_entry(b, 0, j, u64::from(t % self.per), kept);
        }
    }

    /// Every block of a tape of `n` nodes made, in order, for cursors from the middle (decision 0726: `Cursor::resume`),
    /// each writing a chunk of its nodes. Format 16's alone (16z's rooms are given back as its blocks are final).
    pub(crate) unsafe fn make_blocks(&mut self, n: u32) -> R {
        // (In 16z each block's room is a new one in ROOMS, none given back yet: the middle's blocks are final at its
        // end, by phases: `f16::Writer::finish_by_phases`.)
        if self.n != 0 || self.blocks != 0 {
            return self.fail(fail::OUTSIDE, 0);
        }
        for b in 0..n.div_ceil(Z).max(1) {
            // SAFETY: the parts' room is the caller's (`reserve_middle`).
            unsafe { self.new_block_with(b, false)? };
        }
        Ok(())
    }

    /// The state once every chunk is written by cursors from the middle: `n` nodes, the last one's start, none open,
    /// each node final as written. `finish` makes every block final.
    pub(crate) fn end_middle(&mut self, n: u32, prev_start: u64) {
        self.n = n;
        self.prev_start = prev_start;
        self.open_len = 0;
        self.frontier = n;
    }

    /// Block `b` made final, if it is: every node in it closed, the node after its last opened, the frontier past
    /// it.
    unsafe fn settle(&mut self, b: u32) -> R {
        let end = (b + 1) * Z;
        // SAFETY: block `b` is made.
        let done = unsafe { ld32(self.entry(b) + 8) };
        if done != 0 || self.n <= end || (self.frontier < end && self.flags & FINAL_AS_WRITTEN == 0) {
            return Ok(());
        }
        // The open nodes' indices ascend: the last below the block's end is the one that may be in it.
        let opens = self.part(part::OPEN);
        let node = |k: u32| {
            // SAFETY: an open node's frame.
            unsafe { ld32(opens + k as usize * OPEN as usize) }
        };
        let (mut lo, mut hi) = (0u32, self.open_len);
        while lo < hi {
            let mid = (lo + hi) >> 1;
            if node(mid) < end { lo = mid + 1 } else { hi = mid }
        }
        if lo != 0 && node(lo - 1) >= b * Z {
            return Ok(());
        }
        // SAFETY: as above.
        unsafe { self.finalize(b, Z) }
    }

    /// Block `b`, of `rows` rows, final: its presence taken, its side lists' parts laid, its side area given back;
    /// in 16z its pieces stored.
    unsafe fn finalize(&mut self, b: u32, rows: u32) -> R {
        // SAFETY: block `b` is made; the presence's room is `new_block`'s.
        unsafe {
            let e = self.entry(b);
            st32(e + 8, 1);
            let block = self.block(b);
            let codes = List::of(block.area, 0);
            let (cut, per) = (self.cut, self.per);
            let kinds = self.part(part::KINDS);
            let numbers = self.len(part::KINDS) >> 2;
            let pres = self.part(part::PRESENCE);
            let kw = u64::from(self.kw);
            let keep = self.flags & 1 != 0;
            let bytes = u64::from(self.kw + self.fw) * 8;
            let mine = pres + ((u64::from(b) + 1) * bytes) as usize;
            let room = block.room;
            let rows_of = |f: &mut dyn FnMut(u32, u32, u32, bool)| decode_rows(Decode { room, codes, cut, per, kinds, numbers }, rows, f);
            // Its faults counted, their room checked, then each row's presence bits and its fault listed.
            let mut faults = 0u32;
            rows_of(&mut |_, kind, _, fault| faults += u32::from(kind == u32::from(ERROR_CODE) || fault));
            let len = self.len(part::ERRORS);
            self.room(part::ERRORS, len + 4 * u64::from(faults))?;
            let errors = self.part(part::ERRORS) + len as usize;
            let mut k = 0usize;
            rows_of(&mut |j, kind, field, fault| {
                present(pres, kw, kind, field, fault);
                if keep {
                    present(mine, kw, kind, field, fault);
                }
                // An ERROR node or a MISSING one listed in the ERRORS part, beside the fault bit it set.
                if kind == u32::from(ERROR_CODE) || fault {
                    st32(errors + 4 * k, b * Z + j);
                    k += 1;
                }
            });
            self.set_len(part::ERRORS, len + 4 * u64::from(faults));
            for q in 0..4 {
                self.lay(b, q, rows)?;
            }
            // Its side area, given back.
            let fl = self.len(part::FREE);
            self.room(part::FREE, fl + 4)?;
            st32(self.part(part::FREE) + fl as usize, ld32(e + 4));
            self.set_len(part::FREE, fl + 4);
            st32(e + 4, NONE);
            if self.z() {
                self.zblock(b, rows)?;
            }
        }
        Ok(())
    }

    /// Block `b`'s side list `q` as stored, appended to `laid`: a u16 count a sub-block, each entry's offset in its
    /// sub-block, then the values at `vw[q]` bytes.
    unsafe fn lay(&mut self, b: u32, q: usize, rows: u32) -> R {
        // SAFETY: block `b` is made, its side area not yet given back.
        unsafe {
            let start = self.len(part::LAID);
            let len = self.laid_len(b, q, rows);
            self.room(part::LAID, start + len)?;
            self.lay_into(b, q, rows, self.part(part::LAID) + start as usize);
            self.set_len(part::LAID, start + len);
            let need = (u64::from(b) + 1) * LAID_AT;
            self.room(part::LAID_AT, need)?;
            self.grow(part::LAID_AT, need);
            let e = self.part(part::LAID_AT) + (u64::from(b) * LAID_AT) as usize + 8 * q;
            st32(e, start as u32);
            st32(e + 4, len as u32);
        }
        Ok(())
    }

    // ---- the document's end by phases (decision 0726's tier 2 as phases): a block operator a block, its counts'
    // prefix sums placing what each writes; the host runs the phases (`f16::Writer::finish_by_phases`) ----

    /// The finish's start (as `finish_blocks`'s): no node open, the last node's slot. Then F1, F2 and the tail.
    pub(crate) unsafe fn phases_begin(&mut self) -> R {
        if self.bad != 0 {
            return Err(self.bad);
        }
        if self.open_len != 0 {
            return self.fail(fail::UNCLOSED, self.n);
        }
        if self.n != 0 {
            // SAFETY: the last node's block is made.
            unsafe { self.put(0, self.n - 1, 1)? };
        }
        Ok(())
    }

    /// The tape's nodes and blocks.
    pub(crate) fn phases_shape(&self) -> (u32, u32) {
        (self.n, self.n.div_ceil(Z))
    }

    /// Whether block `b` is already final (made so as it was written), and its side lists' laid bytes then.
    pub(crate) unsafe fn final_lens(&self, b: u32) -> Option<[u32; 4]> {
        // SAFETY: block `b` is made; a final one's laid entries are written.
        unsafe {
            (ld32(self.entry(b) + 8) != 0).then(|| std::array::from_fn(|q| ld32(self.part(part::LAID_AT) + (u64::from(b) * LAID_AT) as usize + 8 * q + 4)))
        }
    }

    /// F1, block `b` of `rows` rows: its kinds and fields seen ORed into `words` (the presence's `kw + fw`), its faults
    /// and its side lists' laid bytes.
    pub(crate) unsafe fn block_counts(&self, b: u32, rows: u32, words: &mut [u64]) -> (u32, [u32; 4]) {
        // SAFETY: block `b` is made, not yet final.
        unsafe {
            let block = self.block(b);
            let (kinds, numbers) = (self.part(part::KINDS), self.len(part::KINDS) >> 2);
            let mut faults = 0u32;
            let at = words.as_mut_ptr() as usize;
            decode_rows(Decode { room: block.room, codes: List::of(block.area, 0), cut: self.cut, per: self.per, kinds, numbers }, rows, &mut |_, kind, field, fault| {
                present(at, u64::from(self.kw), kind, field, fault);
                faults += u32::from(kind == u32::from(ERROR_CODE) || fault);
            });
            (faults, std::array::from_fn(|q| self.laid_len(b, q, rows) as u32))
        }
    }

    /// F2, block `b` of `rows` rows made final at its places (`at`): its faults from the ERRORS part's byte `errors`,
    /// its side lists from the LAID part's byte `laid` (`lens`: each one's, F1's), its side area given back at the FREE
    /// part's byte `free`, its own presence (`words`, F1's) where each block's is kept. The parts' lengths are the
    /// host's.
    pub(crate) unsafe fn block_final_at(&self, b: u32, rows: u32, at: FinalAt, lens: [u32; 4], words: &[u64]) {
        let FinalAt { errors, laid, free } = at;
        // SAFETY: block `b` is made, not yet final; the places are F1's sums, each block's its own.
        unsafe {
            let e = self.entry(b);
            st32(e + 8, 1);
            let block = self.block(b);
            let (kinds, numbers) = (self.part(part::KINDS), self.len(part::KINDS) >> 2);
            if self.flags & 1 != 0 {
                let bytes = u64::from(self.kw + self.fw) * 8;
                let mine = self.part(part::PRESENCE) + ((u64::from(b) + 1) * bytes) as usize;
                for (k, w) in words.iter().enumerate() {
                    st64(mine + 8 * k, *w);
                }
            }
            let at = self.part(part::ERRORS) + errors as usize;
            let mut k = 0usize;
            decode_rows(Decode { room: block.room, codes: List::of(block.area, 0), cut: self.cut, per: self.per, kinds, numbers }, rows, &mut |j, kind, _, fault| {
                if kind == u32::from(ERROR_CODE) || fault {
                    st32(at + 4 * k, b * Z + j);
                    k += 1;
                }
            });
            let mut start = laid;
            for (q, &len) in lens.iter().enumerate() {
                self.lay_into(b, q, rows, self.part(part::LAID) + start as usize);
                let le = self.part(part::LAID_AT) + (u64::from(b) * LAID_AT) as usize + 8 * q;
                st32(le, start as u32);
                st32(le + 4, len);
                start += u64::from(len);
            }
            st32(self.part(part::FREE) + free as usize, ld32(e + 4));
            st32(e + 4, NONE);
        }
    }

    /// The parts F2 writes, grown to the totals (F1's; `count` the blocks it makes final): checked against their room,
    /// then their lengths set.
    pub(crate) fn phases_parts(&mut self, faults: u64, laid: u64, count: u32) -> Result<(u64, u64, u64), u32> {
        let (e0, l0, f0) = (self.len(part::ERRORS), self.len(part::LAID), self.len(part::FREE));
        self.room(part::ERRORS, e0 + 4 * faults)?;
        self.room(part::LAID, l0 + laid)?;
        self.room(part::LAID_AT, u64::from(self.n.div_ceil(Z)) * LAID_AT)?;
        self.room(part::FREE, f0 + 4 * u64::from(count))?;
        self.set_len(part::ERRORS, e0 + 4 * faults);
        self.set_len(part::LAID, l0 + laid);
        self.grow(part::LAID_AT, u64::from(self.n.div_ceil(Z)) * LAID_AT);
        self.set_len(part::FREE, f0 + 4 * u64::from(count));
        Ok((e0, l0, f0))
    }

    /// The document's presence: `words` (every block's, ORed: F1's total) into its first words.
    pub(crate) unsafe fn phases_presence(&self, words: &[u64]) {
        let pres = self.part(part::PRESENCE);
        for (k, w) in words.iter().enumerate() {
            // SAFETY: the presence's first `kw + fw` words.
            unsafe { st64(pres + 8 * k, ld64(pres + 8 * k) | *w) };
        }
    }

    /// The tail's start (as `finish_tail`'s): the last block's columns moved down to its rows, the tail's room checked;
    /// the blocks' end. Format 16's (the middle writes no 16z).
    pub(crate) unsafe fn tail_begin(&mut self) -> Result<u64, u32> {
        if self.bad != 0 {
            return Err(self.bad);
        }
        let (n, count) = self.phases_shape();
        let out = self.part(part::OUT);
        let w = self.w.map(u64::from);
        let cw = u64::from(self.cw);
        let befores = [1, 1 + w[0], 1 + w[0] + w[1], 1 + w[0] + w[1] + w[2]];
        let mut blocks_end = HEAD16;
        if count != 0 {
            let lb = count - 1;
            let rows = u64::from(n - lb * Z);
            // SAFETY: the last block's room.
            unsafe {
                let room = self.block(lb).room;
                for r in 1..5 {
                    let len = if r == 4 { rows.div_ceil(u64::from(K)) * cw } else { rows * w[r - 1] };
                    let to = room + (rows * befores[r - 1]) as usize;
                    copy(to, room + self.at[r] as usize, len);
                    if r == 4 {
                        blocks_end = (to + len as usize - out) as u64;
                    }
                }
            }
        }
        let need = blocks_end + self.len(part::LAID) + (u64::from(count) + 1) * 16 + self.len(part::LINES) + 8 * 6 + 8;
        self.room(part::OUT, need)?;
        Ok(blocks_end)
    }

    /// Z2, block `b`: its side list `q` (`len` bytes, at the LAID part's byte its LAID_AT entry gives) copied to the
    /// tape's byte `pos`, and its start (`before`: the list's bytes of the blocks before it) at the tape's byte `at`.
    pub(crate) unsafe fn tail_block(&self, b: u32, q: usize, pos: u64, at: u64, before: u32) {
        // SAFETY: the tail's room (`tail_begin`); block `b`'s laid entry.
        unsafe {
            let out = self.part(part::OUT);
            let e = self.part(part::LAID_AT) + b as usize * LAID_AT as usize + 8 * q;
            copy(out + pos as usize, self.part(part::LAID) + ld32(e) as usize, u64::from(ld32(e + 4)));
            st32(out + at as usize, before);
        }
    }

    /// The tail's zero words, before Z2 writes the lists and starts over their bytes past them: the word before the
    /// lists (at `first - 8`), the one after each list (`ends`), and the padding word (`pad`), whose last bytes the
    /// first starts overwrite.
    pub(crate) unsafe fn tail_zeros(&self, first: u64, ends: [u64; 4], pad: u64) {
        // SAFETY: the tail's room (`tail_begin`).
        unsafe {
            let out = self.part(part::OUT);
            st64(out + first as usize - 8, 0);
            for e in ends {
                st64(out + e as usize, 0);
            }
            st64(out + pad as usize, 0);
        }
    }

    /// The tail's end: each list's last start (`lasts`, its total, at the tape's byte `at`), the newline index at
    /// `lines_at`, the header.
    pub(crate) unsafe fn tail_end(&mut self, tail: &mut [u64; 10], lasts: [(u64, u32); 4], lines_at: u64) {
        // SAFETY: the tail's room (`tail_begin`).
        unsafe {
            let out = self.part(part::OUT);
            for (at, v) in lasts {
                st32(out + at as usize, v);
            }
            let lines_len = self.len(part::LINES);
            copy(out + lines_at as usize, self.part(part::LINES), lines_len);
            st64(out + (lines_at + lines_len) as usize, 0);
            let end = lines_at + lines_len + 8;
            self.set_len(part::OUT, end);
            tail[8] = lines_at;
            tail[9] = end;
            self.write_head(out, MAGIC16, tail);
        }
    }

    // ---- 16z by phases: each piece on its own, a prefix sum of their stored bytes placing them ----

    /// 16z: piece `j`'s bytes (block `j >> 2` of `rows` rows: its column `j & 3` at its rows, then that side list's
    /// part as F2 laid it), into `raw` (cleared; 8 bytes of room past them, as `hash` reads).
    pub(crate) unsafe fn zpiece_raw(&self, j: u32, rows: u32, raw: &mut Vec<u8>) {
        let (b, q) = (j >> 2, (j & 3) as usize);
        // SAFETY: block `b` is made and laid.
        unsafe {
            let room = self.block(b).room;
            let cell = if q == 0 { 1 } else { u64::from(self.w[q - 1]) };
            let clen = (u64::from(rows) * cell) as usize;
            let e = self.part(part::LAID_AT) + (u64::from(b) * LAID_AT) as usize + 8 * q;
            let (lst, llen) = (ld32(e) as usize, ld32(e + 4) as usize);
            raw.clear();
            raw.reserve(clen + llen + 8);
            raw.extend_from_slice(std::slice::from_raw_parts((room + self.at[q] as usize) as *const u8, clen));
            raw.extend_from_slice(std::slice::from_raw_parts((self.part(part::LAID) + lst) as *const u8, llen));
            let end = raw.len();
            raw.extend_from_slice(&[0; 8]);
            raw.truncate(end);
        }
    }

    /// 16z by phases: a piece's key in the table of the first piece of each key, the device's hash
    /// (`<ukl/t2_phases.h>`'s `ukl_t2z_hash`): each four bytes' word (the last one's missing bytes 0) mixed with its
    /// place, the mixes summed, with its length; `u32::MAX` (the table's empty key) taken as 0.
    pub(crate) fn zkey(raw: &[u8]) -> u32 {
        let mut h = 0u32;
        for (k, w) in raw.chunks(4).enumerate() {
            let v = w.iter().enumerate().fold(0u32, |v, (i, &b)| v | u32::from(b) << (8 * i));
            let x = (v ^ (k as u32).wrapping_mul(0x9e37_79b9)).wrapping_mul(0x85eb_ca6b);
            h = h.wrapping_add(x ^ (x >> 13));
        }
        let h = h.wrapping_add((raw.len() as u32).wrapping_mul(0xc2b2_ae35));
        let h = h ^ (h >> 16);
        if h == u32::MAX { 0 } else { h }
    }

    /// 16z: a piece's hash (`zpiece`'s), its bytes at `raw` (8 bytes of room past them).
    pub(crate) fn zhash(raw: &[u8]) -> u64 {
        // SAFETY: the bytes and the word past them (`zpiece_raw`'s room).
        unsafe { hash(raw.as_ptr() as usize, raw.len() as u64) }
    }

    /// 16z: `raw`'s LZ4 block (`zpiece`'s compressor) into `dst` (its room: `raw.len() + raw.len() / 255 + 16`), its
    /// bytes. A piece's indices start 64 KB past the last one's end, so its block is its bytes' alone, whatever was
    /// compressed before.
    pub(crate) unsafe fn zlz4(&mut self, raw: &[u8], dst: &mut [u8]) -> u64 {
        // SAFETY: the room the caller gives.
        unsafe { self.lz4(raw.as_ptr() as usize, raw.len() as u64, dst.as_mut_ptr() as usize) }
    }

    /// 16z: piece `j` stored at the tape's byte `pos` (the payload's: a prefix sum of the pieces' stored bytes), as
    /// `zpiece` stores it: `bytes` (its `len` stored bytes: as they are, its LZ4 block, or the repeated piece's number),
    /// and its entry in the piece index (`raw` bytes, `kind`, its hash).
    pub(crate) unsafe fn zpiece_at(&self, j: u32, pos: u64, bytes: &[u8], raw: u64, kind: u32, h: u64) {
        // SAFETY: the tape's room and the piece index's (the host's, from the sums).
        unsafe {
            copy(self.part(part::OUT) + pos as usize, bytes.as_ptr() as usize, bytes.len() as u64);
            let pe = self.part(part::PIECES) + (u64::from(j) * PIECE) as usize;
            st32(pe, (pos - HEAD16) as u32);
            st32(pe + 4, bytes.len() as u32);
            st32(pe + 8, raw as u32);
            st32(pe + 12, kind);
            st32(pe + 16, NONE);
            st64(pe + 24, h);
        }
    }

    /// 16z: block `b`'s checkpoints (`rows` rows), at their place among the blocks' (as `zblock` keeps them).
    pub(crate) unsafe fn zckpt(&self, b: u32, rows: u32) {
        let cw = u64::from(self.cw);
        let c0 = u64::from(b) * u64::from(Z / K) * cw;
        let clen = u64::from(rows).div_ceil(u64::from(K)) * cw;
        // SAFETY: block `b`'s room; the part's room (`reserve_run`'s).
        unsafe { copy(self.part(part::CKPT) + c0 as usize, self.block(b).room + self.at[4] as usize, clen) };
    }

    /// 16z by phases: the payload's parts grown to their totals, checked against their room: the tape to `end` (the
    /// pieces' end), the piece index to `pieces` entries, the checkpoints to `blocks` blocks of `n` nodes.
    pub(crate) fn zparts(&mut self, end: u64, pieces: u32, blocks: u32) -> R {
        self.room(part::OUT, end)?;
        self.room(part::PIECES, u64::from(pieces) * PIECE)?;
        let cw = u64::from(self.cw);
        let ck = if blocks == 0 { 0 } else { u64::from(blocks - 1) * u64::from(Z / K) * cw + u64::from(self.n - (blocks - 1) * Z).div_ceil(u64::from(K)) * cw };
        self.room(part::CKPT, ck)?;
        self.set_len(part::OUT, end);
        self.grow(part::PIECES, u64::from(pieces) * PIECE);
        self.grow(part::CKPT, ck);
        Ok(())
    }

    /// 16z's tail by phases: `zfinish`'s, each side list's part starts by block (`before`, Z1's sums; `totals`).
    pub(crate) unsafe fn zfinish_at(&mut self, count: u32, before: &[[u32; 4]], totals: [u32; 4]) -> R {
        // SAFETY: the caller's: the laid entries are each block's.
        unsafe { self.zfinish_with(count, Some((before, totals))) }
    }

    /// Block `b`'s side list `q` as `lay` stores it: its bytes.
    unsafe fn laid_len(&self, b: u32, q: usize, rows: u32) -> u64 {
        // SAFETY: block `b` is made, its side area not yet given back.
        let count = unsafe { List::of(self.block(b).area, q) }.count;
        if count != 0 { 2 * u64::from(rows.div_ceil(BLOCK)) + u64::from(count) * (1 + u64::from(self.vw[q])) } else { 0 }
    }

    /// Block `b`'s side list `q` stored at `at` (`laid_len` bytes): a u16 count a sub-block, each entry's offset in its
    /// sub-block, then the values at `vw[q]` bytes.
    unsafe fn lay_into(&self, b: u32, q: usize, rows: u32, at: usize) {
        // SAFETY: block `b` is made, its side area not yet given back; `at` holds `laid_len` bytes.
        unsafe {
            let list = List::of(self.block(b).area, q);
            let count = list.count;
            if count == 0 {
                return;
            }
            let vw = u64::from(self.vw[q]);
            let nsub = rows.div_ceil(BLOCK);
            let mut k = 0u32;
            for s in 0..nsub {
                while k < count && list.j(k) / BLOCK == s {
                    k += 1;
                }
                st16(at + 2 * s as usize, k);
            }
            let offs = at + 2 * nsub as usize;
            for m in 0..count {
                st8(offs + m as usize, list.j(m));
            }
            let values = offs + count as usize;
            for m in 0..count {
                cell_put(values + (u64::from(m) * vw) as usize, vw, list.v(m));
            }
        }
    }

    /// Fails unless node `i` is written and its block not final.
    unsafe fn changeable(&mut self, i: u32) -> R {
        // SAFETY: node `i`'s block is made where `i` is below the count.
        if i >= self.n || self.flags & FINAL_AS_WRITTEN != 0 || unsafe { ld32(self.entry(i / Z) + 8) } != 0 {
            return self.fail(fail::FINAL, i);
        }
        Ok(())
    }

    // ---- nodes ------------------------------------------------------------------------------------------------

    /// Node `n`, of `number`, opened at `start`: its code, its gap, its checkpoint, the slot of the node before it;
    /// pushed on the open nodes where `push`. Its index, its row and its block.
    unsafe fn open_node(&mut self, number: u32, start: u64, push: bool) -> Result<(u32, u32, Block), u32> {
        // SAFETY: the caller's.
        unsafe { self.open_node_x::<Run>(number, start, push) }
    }

    /// `open_node`, its widths `X`'s.
    #[inline(always)]
    unsafe fn open_node_x<X: CellWidths>(&mut self, number: u32, start: u64, push: bool) -> Result<(u32, u32, Block), u32> {
        let (i, prev) = (self.n, self.prev_start);
        if start < prev || start > self.source_len || i.wrapping_add(1) >= MAX_NODES {
            return self.fail(fail::BOUNDS, i);
        }
        let open_len = self.open_len;
        if i != 0 && open_len == 0 {
            return self.fail(fail::OUTSIDE, i);
        }
        self.room(part::OPEN, (u64::from(open_len) + 1) * OPEN)?;
        let (b, j) = (i / Z, i % Z);
        let first = j == 0;
        // SAFETY: the block is made here where the node is its first; each frame in the OPEN part's room.
        unsafe {
            if first {
                self.new_block(b)?;
            }
            let block = self.block(b);
            // The node before is a leaf unless it is the parent: its slot describes this node.
            if open_len != 0 {
                let t = self.part(part::OPEN) + (open_len as usize - 1) * OPEN as usize;
                let (p, idx, last) = (ld32(t), ld32(t + 4), ld32(t + 8));
                st32(t + 4, idx.wrapping_add(1));
                st32(t + 8, i);
                if i.wrapping_sub(1) != p {
                    let v = if idx.is_multiple_of(K) {
                        u64::from(i.wrapping_sub(p)) << 2 | 3
                    } else {
                        u64::from(i.wrapping_sub(last)) << 2 | 1
                    };
                    if first {
                        self.put_x::<X>(0, i - 1, v)?;
                    } else {
                        self.put_at_x::<X>(0, j - 1, v, block);
                    }
                }
            }
            self.put_code_at(j, number, block);
            let gap = if i == 0 { 0 } else { start.wrapping_sub(prev) };
            self.put_at_x::<X>(1, j, gap, block);
            if j.is_multiple_of(K) {
                self.put_checkpoint_x::<X>(block.room, j, start);
            }
            self.prev_start = start;
            self.n = i + 1;
            if push {
                let t = self.part(part::OPEN) + open_len as usize * OPEN as usize;
                st32(t, i);
                st32(t + 4, 0);
                st32(t + 8, NONE);
                st64(t + 16, start);
                self.open_len = open_len + 1;
            }
            // The block before has its last slot now.
            if first && b != 0 {
                self.settle(b - 1)?;
            }
            Ok((i, j, block))
        }
    }

    unsafe fn close(&mut self, end: u64) -> R {
        // SAFETY: the caller's.
        unsafe { self.close_x::<Run>(end) }
    }

    /// `close`, its widths `X`'s.
    #[inline(always)]
    unsafe fn close_x<X: CellWidths>(&mut self, end: u64) -> R {
        let (open_len, n) = (self.open_len, self.n);
        if open_len == 0 {
            return self.fail(fail::NO_OPEN, n);
        }
        self.open_len = open_len - 1;
        let t = self.part(part::OPEN) + (open_len as usize - 1) * OPEN as usize;
        // SAFETY: the innermost open frame; its node's block is made.
        unsafe {
            let (i, start) = (ld32(t), ld64(t + 16));
            if end < start || end > self.source_len {
                return self.fail(fail::BOUNDS, i);
            }
            let (b, j) = (i / Z, i % Z);
            let block = self.block(b);
            self.put_at_x::<X>(2, j, end - start, block);
            let size = n - i;
            if size > 1 {
                self.put_at_x::<X>(0, j, u64::from(size) << 1, block);
            }
            // The node's block is final only once a node past its end is made.
            if n <= (b + 1) * Z {
                return Ok(());
            }
            self.settle(b)
        }
    }

    unsafe fn leaf(&mut self, number: u32, start: u64, end: u64) -> R {
        // SAFETY: the caller's.
        unsafe { self.leaf_x::<Run>(number, start, end) }
    }

    /// `leaf`, its widths `X`'s.
    #[inline(always)]
    unsafe fn leaf_x<X: CellWidths>(&mut self, number: u32, start: u64, end: u64) -> R {
        // SAFETY: the open's block, made by it.
        unsafe {
            let (i, j, block) = self.open_node_x::<X>(number, start, false)?;
            if end < start || end > self.source_len {
                return self.fail(fail::BOUNDS, i);
            }
            self.put_at_x::<X>(2, j, end - start, block);
        }
        Ok(())
    }

    /// A node of one leaf child, both at once (`walk`'s `string` with no escape: the string and its content): the
    /// node from `start` to `end`, a leaf of its parent with no frame of its own, its size and length written as it
    /// is; its child, the node after it, from `cs` to `ce`. The same slots as `open`, `leaf`, `close`.
    #[inline(always)]
    unsafe fn leaf_in_x<X: CellWidths>(&mut self, number: u32, child: u32, start: u64, cs: u64, ce: u64, end: u64) -> R {
        // SAFETY: the open's block, made by it; the child's, made here where it is its first.
        unsafe {
            let (i, j, block) = self.open_node_x::<X>(number, start, false)?;
            if cs < start || ce < cs || end < ce || end > self.source_len || i.wrapping_add(2) >= MAX_NODES {
                return self.fail(fail::BOUNDS, i);
            }
            self.put_at_x::<X>(2, j, end - start, block);
            self.put_at_x::<X>(0, j, 2 << 1, block);
            // The child: the node's first, so no slot of the node before describes it.
            let c = i + 1;
            let (cb, cj) = (c / Z, c % Z);
            if cj == 0 {
                self.new_block(cb)?;
            }
            let cblock = self.block(cb);
            self.put_code_at(cj, child, cblock);
            self.put_at_x::<X>(1, cj, cs - start, cblock);
            if cj.is_multiple_of(K) {
                self.put_checkpoint_x::<X>(cblock.room, cj, cs);
            }
            self.put_at_x::<X>(2, cj, ce - cs, cblock);
            self.prev_start = cs;
            self.n = c + 1;
            // The block before has its last slot now.
            if cj == 0 && cb != 0 {
                self.settle(cb - 1)?;
            }
        }
        Ok(())
    }

    unsafe fn commit(&mut self) -> R {
        let was = self.frontier / Z;
        self.frontier = self.n;
        for b in was..self.n / Z {
            // SAFETY: each block below the count is made.
            unsafe { self.settle(b)? };
        }
        Ok(())
    }

    unsafe fn retag(&mut self, i: u32, number: u32) -> R {
        // SAFETY: node `i` is written, its block not final.
        unsafe {
            self.changeable(i)?;
            let block = self.block(i / Z);
            let j = i % Z;
            let codes = List::of(block.area, 0);
            let k = codes.find(j);
            if codes.is(k, j) {
                codes.remove(k);
            }
            self.put_code_at(j, number, block);
        }
        Ok(())
    }

    unsafe fn set_start(&mut self, i: u32, start: u64) -> R {
        let opens = self.part(part::OPEN);
        // The innermost open frame of node `i`.
        // SAFETY: the open frames.
        let found = (0..self.open_len).rev().find(|&k| unsafe { ld32(opens + k as usize * OPEN as usize) } == i);
        let Some(fk) = found else { return self.fail(fail::NOT_OPEN, i) };
        // SAFETY: node `i` (and the next, where there is one) written, its block not final.
        unsafe {
            self.changeable(i)?;
            let has_next = i + 1 < self.n;
            if has_next {
                self.changeable(i + 1)?;
            }
            let t = opens + fk as usize * OPEN as usize;
            let old = ld64(t + 16);
            let prev = if i != 0 { old.wrapping_sub(self.value(1, i)) } else { 0 };
            let next = if has_next { old.wrapping_add(self.value(1, i + 1)) } else { self.source_len };
            if start < prev || start > next {
                return self.fail(fail::BOUNDS, i);
            }
            if i != 0 {
                self.put(1, i, start - prev)?;
            }
            if has_next {
                self.put(1, i + 1, next - start)?;
            } else {
                self.prev_start = start;
            }
            let j = i % Z;
            if j.is_multiple_of(K) {
                let room = self.block(i / Z).room;
                self.put_checkpoint(room, j, start);
            }
            st64(t + 16, start);
        }
        Ok(())
    }

    // ---- the document's end -----------------------------------------------------------------------------------

    /// `finish`'s first half: the last node's slot, every block final. A host reserves the tail's room after it.
    unsafe fn finish_blocks(&mut self) -> R {
        if self.bad != 0 {
            return Err(self.bad);
        }
        let n = self.n;
        if self.open_len != 0 {
            return self.fail(fail::UNCLOSED, n);
        }
        // SAFETY: each block below the count is made.
        unsafe {
            // The last node in preorder is a leaf with nothing after it.
            if n != 0 {
                self.put(0, n - 1, 1)?;
            }
            for b in 0..n.div_ceil(Z) {
                if ld32(self.entry(b) + 8) == 0 {
                    self.finalize(b, (n - b * Z).min(Z))?;
                }
            }
        }
        Ok(())
    }

    /// `finish`'s second half: 16z's tail (`zfinish`), or 16's: the last block's columns moved down to its rows,
    /// then the side lists' parts in block order, their starts, the newline index, the header.
    unsafe fn finish_tail(&mut self) -> R {
        if self.bad != 0 {
            return Err(self.bad);
        }
        let n = self.n;
        let count = n.div_ceil(Z);
        if self.z() {
            // SAFETY: the caller's.
            return unsafe { self.zfinish(count) };
        }
        let out = self.part(part::OUT);
        let w = self.w.map(u64::from);
        let cw = u64::from(self.cw);
        let befores = [1, 1 + w[0], 1 + w[0] + w[1], 1 + w[0] + w[1] + w[2]];
        let mut blocks_end = HEAD16;
        // SAFETY: the tape's room, reserved for the tail (`f16::Writer::finish_ops`) and checked below.
        unsafe {
            if count != 0 {
                // The last block's columns down to its rows.
                let lb = count - 1;
                let rows = u64::from(n - lb * Z);
                let room = self.block(lb).room;
                for r in 1..5 {
                    let len = if r == 4 { rows.div_ceil(u64::from(K)) * cw } else { rows * w[r - 1] };
                    let to = room + (rows * befores[r - 1]) as usize;
                    copy(to, room + self.at[r] as usize, len);
                    if r == 4 {
                        blocks_end = (to + len as usize - out) as u64;
                    }
                }
            }
            // The tail: each side list's parts in block order, their starts, the newline index.
            let lines_len = self.len(part::LINES);
            let need = blocks_end + self.len(part::LAID) + (u64::from(count) + 1) * 16 + lines_len + 8 * 6 + 8;
            self.room(part::OUT, need)?;
            st64(out + blocks_end as usize, 0);
            let mut pos = blocks_end + 8;
            let (laid, la) = (self.part(part::LAID), self.part(part::LAID_AT));
            let mut tail = [0u64; 10];
            for (q, t) in tail[..4].iter_mut().enumerate() {
                *t = pos;
                for b in 0..count as usize {
                    let e = la + b * LAID_AT as usize + 8 * q;
                    let (st, ln) = (ld32(e), u64::from(ld32(e + 4)));
                    copy(out + pos as usize, laid + st as usize, ln);
                    pos += ln;
                }
                st64(out + pos as usize, 0);
                pos += 8;
            }
            // The padding to the part starts' alignment is zeros too (the bytes there were the last block's).
            st64(out + pos as usize, 0);
            pos = (pos + 3) & !3;
            for (q, t) in tail[4..8].iter_mut().enumerate() {
                *t = pos;
                pos = starts(out, pos, la, q, count);
            }
            let lines_at = pos;
            copy(out + lines_at as usize, self.part(part::LINES), lines_len);
            st64(out + (lines_at + lines_len) as usize, 0);
            let end = lines_at + lines_len + 8;
            self.set_len(part::OUT, end);
            tail[8] = lines_at;
            tail[9] = end;
            self.write_head(out, MAGIC16, &tail);
        }
        Ok(())
    }

    /// The header at `out`: `magic`, the document's constants, and the tail's offsets.
    unsafe fn write_head(&self, out: usize, magic: u64, tail: &[u64; 10]) {
        // SAFETY: the header's bytes, the tape's first.
        unsafe {
            zero(out, HEAD16);
            st64(out, magic);
            st8(out + 8, self.tag);
            st8(out + 9, self.mark);
            st8(out + 10, self.cw);
            st32(out + 12, self.newlines);
            st64(out + 16, self.source_len);
            st64(out + 24, u64::from(self.n));
            for k in 0..4 {
                st8(out + 32 + k, self.vw[k]);
            }
            for k in 0..3 {
                st8(out + 36 + k, self.w[k]);
            }
            st32(out + 40, self.stride);
            st32(out + 44, HEAD16 as u32);
            for (t, &v) in tail.iter().enumerate() {
                st32(out + 48 + 4 * t, v as u32);
            }
        }
    }

    // ---- 16z --------------------------------------------------------------------------------------------------

    /// 16z's block `b`, final: its four pieces (each column at its rows, then its side list's part as laid) stored
    /// in turn at the payload's end (`zpiece`), its checkpoints kept, its room given back.
    unsafe fn zblock(&mut self, b: u32, rows: u32) -> R {
        let rows64 = u64::from(rows);
        // SAFETY: block `b` is made and laid; each copy in its part's room, checked first.
        unsafe {
            let room = self.block(b).room;
            let laid = self.part(part::LAID);
            let la = self.part(part::LAID_AT) + (u64::from(b) * LAID_AT) as usize;
            for q in 0..4u32 {
                // A column's cell: a byte (codes), else its array's width.
                let cell = if q == 0 { 1 } else { u64::from(self.w[q as usize - 1]) };
                let clen = rows64 * cell;
                let e = la + 8 * q as usize;
                let (lst, llen) = (ld32(e), u64::from(ld32(e + 4)));
                let raw = clen + llen;
                let pos = self.len(part::OUT);
                self.room(part::OUT, pos + raw + raw + raw / 255 + 16)?;
                let j = (b << 2) + q;
                let pneed = (u64::from(j) + 1) * PIECE;
                self.room(part::PIECES, pneed)?;
                self.grow(part::PIECES, pneed);
                let src = self.part(part::OUT) + pos as usize;
                copy(src, room + self.at[q as usize] as usize, clen);
                copy(src + clen as usize, laid + lst as usize, llen);
                self.zpiece(j, pos, raw)?;
            }
            // Its checkpoints, at their place among the blocks'.
            let cw = u64::from(self.cw);
            let c0 = u64::from(b) * u64::from(Z / K) * cw;
            let clen = rows64.div_ceil(u64::from(K)) * cw;
            self.room(part::CKPT, c0 + clen)?;
            copy(self.part(part::CKPT) + c0 as usize, room + self.at[4] as usize, clen);
            self.grow(part::CKPT, c0 + clen);
            // The laid parts are in its pieces; its room serves the next block.
            self.set_len(part::LAID, 0);
            let fl = self.len(part::ROOM_FREE);
            self.room(part::ROOM_FREE, fl + 4)?;
            st32(self.part(part::ROOM_FREE) + fl as usize, ld32(self.entry(b)));
            self.set_len(part::ROOM_FREE, fl + 4);
        }
        Ok(())
    }

    /// Piece `j`, its `raw` bytes at the payload's end (`pos` in the tape), stored as 16z stores it: a repeat of an
    /// earlier piece of the same bytes (found by their hash, then compared: a raw piece's bytes with these, an LZ4
    /// one's with these compressed), else one LZ4 block where that saves a tenth, else as they are.
    unsafe fn zpiece(&mut self, j: u32, pos: u64, raw: u64) -> R {
        let out = self.part(part::OUT);
        let src = out + pos as usize;
        let dst = src + raw as usize;
        let pieces = self.part(part::PIECES);
        let pe = pieces + (u64::from(j) * PIECE) as usize;
        let start = (pos - HEAD16) as u32;
        let mut compressed: Option<u64> = None;
        let mut h = 0u64;
        let mut next = NONE;
        // SAFETY: the piece, its room for LZ4's bytes after it, and the piece index, reserved by `zblock`.
        unsafe {
            let mut compress = |s: &mut State| *compressed.get_or_insert_with(|| s.lz4(src, raw, dst));
            let entry = |s: &mut State, len: u64, kind: u32, next: u32, h: u64| {
                st32(pe, start);
                st32(pe + 4, len as u32);
                st32(pe + 8, raw as u32);
                st32(pe + 12, kind);
                st32(pe + 16, next);
                st64(pe + 24, h);
                s.set_len(part::OUT, pos + len);
            };
            if raw >= REPEAT_MIN {
                h = hash(src, raw);
                let slot = self.part(part::SEEN) + 4 * ((h as u32) & (self.zbuckets - 1)) as usize;
                let head = ld32(slot);
                let mut e = head;
                while e != NONE {
                    let ee = pieces + (u64::from(e) * PIECE) as usize;
                    if ld64(ee + 24) == h && ld32(ee + 8) == raw as u32 {
                        let stored = out + HEAD16 as usize + ld32(ee) as usize;
                        let same = if ld32(ee + 12) == RAW {
                            eq(stored, src, raw)
                        } else {
                            let z = compress(self);
                            z == u64::from(ld32(ee + 4)) && eq(stored, dst, z)
                        };
                        if same {
                            st32(src, e);
                            entry(self, 4, REPEAT, NONE, h);
                            return Ok(());
                        }
                    }
                    e = ld32(ee + 16);
                }
                // The first piece of these bytes: into its bucket.
                next = head;
                st32(slot, j);
            }
            let (mut kind, mut len) = (RAW, raw);
            if raw >= LZ4_MIN {
                let z = compress(self);
                if z * 10 <= raw * 9 {
                    copy(src, dst, z);
                    (kind, len) = (LZ4, z);
                }
            }
            entry(self, len, kind, next, h);
        }
        Ok(())
    }

    /// 16z's tail after its payload: each side list's part starts by block, the checkpoints, the newline index, the
    /// piece index (starts, lengths, kinds); then the header, which says the tape it decodes to.
    unsafe fn zfinish(&mut self, count: u32) -> R {
        // SAFETY: the caller's.
        unsafe { self.zfinish_with(count, None) }
    }

    /// `zfinish`, each list's part starts by block from `sums` where given (each block's before it, and the totals),
    /// else from the laid entries' lengths.
    unsafe fn zfinish_with(&mut self, count: u32, sums: Option<(&[[u32; 4]], [u32; 4])>) -> R {
        let out = self.part(part::OUT);
        let pos0 = self.len(part::OUT);
        let la = self.part(part::LAID_AT);
        let (clen, llen) = (self.len(part::CKPT), self.len(part::LINES));
        let pieces = self.part(part::PIECES);
        let c64 = u64::from(count);
        let np = c64 * 4;
        self.room(part::OUT, pos0 + (c64 + 1) * 16 + clen + llen + np * 9 + 3 + 8 + 8 + 3 + 8)?;
        // SAFETY: the tape's room, checked above.
        unsafe {
            st64(out + pos0 as usize, 0);
            let parts_at = (pos0 + 3) & !3;
            let mut pos = parts_at;
            let mut totals = [0u64; 4];
            for (q, total) in totals.iter_mut().enumerate() {
                match sums {
                    // Each block's start at its own place (Z1's sums), the total after the last.
                    Some((before, tot)) => {
                        for (b, s) in before.iter().enumerate() {
                            st32(out + pos as usize + 4 * b, s[q]);
                        }
                        st32(out + pos as usize + 4 * count as usize, tot[q]);
                        pos += 4 * (u64::from(count) + 1);
                    }
                    None => pos = starts(out, pos, la, q, count),
                }
                // The last start is the list's parts' total.
                *total = u64::from(ld32(out + pos as usize - 4));
            }
            let ckpt_at = pos;
            copy(out + ckpt_at as usize, self.part(part::CKPT), clen);
            st64(out + (ckpt_at + clen) as usize, 0);
            let lines_at = ckpt_at + clen + 8;
            copy(out + lines_at as usize, self.part(part::LINES), llen);
            let e = lines_at + llen;
            st64(out + e as usize, 0);
            st64(out + e as usize + 8, 0);
            let starts_at = (e + 8 + 3) & !3;
            let lens = starts_at + np * 4;
            let kinds = lens + np * 4;
            let end = kinds + np;
            for k in 0..np as usize {
                let pe = pieces + k * PIECE as usize;
                st32(out + starts_at as usize + 4 * k, ld32(pe));
                st32(out + lens as usize + 4 * k, ld32(pe + 4));
                st8(out + kinds as usize + k, ld32(pe + 12));
            }
            self.set_len(part::OUT, end);
            // The tape it decodes to: its blocks' end, then its tail as format 16 places it.
            let mut be = HEAD16;
            if count != 0 {
                let lb = c64 - 1;
                let rows = u64::from(self.n) - lb * u64::from(Z);
                let w = self.w.map(u64::from);
                be = lb * u64::from(self.stride) + HEAD16 + rows * (w[0] + w[1] + w[2] + 1) + rows.div_ceil(u64::from(K)) * u64::from(self.cw);
            }
            let mut tail = [0u64; 10];
            let mut at = be + 8;
            for (q, t) in totals.iter().enumerate() {
                tail[q] = at;
                at += t + 8;
            }
            at = (at + 3) & !3;
            for t in &mut tail[4..8] {
                *t = at;
                at += (c64 + 1) * 4;
            }
            tail[8] = at;
            tail[9] = at + llen + 8;
            self.write_head(out, MAGIC16Z, &tail);
            for (t, v) in [parts_at, ckpt_at, lines_at, starts_at, lens, kinds, end].into_iter().enumerate() {
                st32(out + 88 + 4 * t, v as u32);
            }
        }
        Ok(())
    }
}

/// Side list `q`'s part starts, a u32 a block and one past the last, at `pos` in the tape at `out`, from the laid
/// parts' lengths at `la`; where they end.
unsafe fn starts(out: usize, mut pos: u64, la: usize, q: usize, count: u32) -> u64 {
    let mut acc = 0u32;
    for b in 0..=count as usize {
        // SAFETY: the caller's: the tape's room, and each block's laid entry.
        unsafe {
            st32(out + pos as usize, acc);
            if b < count as usize {
                acc = acc.wrapping_add(ld32(la + b * LAID_AT as usize + 8 * q + 4));
            }
        }
        pos += 4;
    }
    pos
}

/// Where F2 makes a block final: its faults', side lists' and freed area's bytes in their parts (F1's sums).
#[derive(Clone, Copy, Debug)]
pub(crate) struct FinalAt {
    pub errors: u64,
    pub laid: u64,
    pub free: u64,
}

/// What a block's rows decode through: its room, its codes' side list, the cut and the codes past it a byte, the
/// kinds' part and its numbers.
#[derive(Clone, Copy)]
struct Decode {
    room: usize,
    codes: List,
    cut: u32,
    per: u32,
    kinds: usize,
    numbers: u64,
}

/// A block's `rows` rows decoded, each one's row, kind, field and fault to `f`: its byte in `room`, past the cut its
/// codes' side list's entry (the block's own cursor over it), its number's kind and field in `kinds` (`numbers` of
/// them). `finalize`'s and the phases' one decode.
unsafe fn decode_rows(x: Decode, rows: u32, f: &mut dyn FnMut(u32, u32, u32, bool)) {
    let Decode { room, codes, cut, per, kinds, numbers } = x;
    let mut low = 0u32;
    for j in 0..rows {
        // SAFETY: the caller's: the block's room and side list, and the kinds' part.
        unsafe {
            let byte = ld8(room + j as usize);
            let mut number = byte;
            if byte >= cut {
                // The next entry of the codes' side list, where it is this node's.
                let mut r = 0u32;
                if low < codes.count {
                    if codes.j(low) == j {
                        r = codes.v(low) as u32;
                    }
                    low += 1;
                }
                number = cut + (byte - cut) * per + r;
            }
            let kf = if u64::from(number) < numbers { ld32(kinds + 4 * number as usize) } else { 0 };
            // A MISSING code sets the fault bit too (`presence::kind_word`).
            f(j, kf & KIND_MASK, kf >> 16, kf & FAULT != 0);
        }
    }
}

/// A row's kind and field (and a fault's bit) set in the presence words at `base` (`kw` kind words, then the fields').
unsafe fn present(base: usize, kw: u64, kind: u32, field: u32, fault: bool) {
    let set_bit = |word0: u64, bit: u32| {
        let at = base + ((u64::from(bit >> 6) + word0) * 8) as usize;
        // SAFETY: the caller's: the presence words' room.
        unsafe { st64(at, ld64(at) | 1u64 << (bit & 63)) };
    };
    set_bit(0, kind);
    set_bit(kw, field);
    if fault {
        set_bit(0, u32::from(ERROR_CODE));
    }
}

/// A 64-bit hash of `n` bytes, a word at a time (the seen pieces').
unsafe fn hash(src: usize, n: u64) -> u64 {
    let mut h = n;
    let mut mix = |x: u64| {
        let x = (h ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        h = x ^ (x >> 29);
    };
    let mut k = 0u64;
    // SAFETY: the caller's: the bytes, and the word past them, are readable.
    unsafe {
        while k + 8 <= n {
            mix(ld64(src + k as usize));
            k += 8;
        }
        if n != k {
            mix(cell_get(src + k as usize, n - k));
        }
    }
    h
}

/// Whether `n` bytes at `a` and at `b` are the same, a word at a time.
unsafe fn eq(a: usize, b: usize, n: u64) -> bool {
    let mut k = 0u64;
    // SAFETY: as `hash`'s.
    unsafe {
        while k + 8 <= n {
            if ld64(a + k as usize) != ld64(b + k as usize) {
                return false;
            }
            k += 8;
        }
        cell_get(a + k as usize, n - k) == cell_get(b + k as usize, n - k)
    }
}

// ---- LZ4 HC, level 4 (decision 0434 §6) ---------------------------------------------------------------------------
//
// liblz4 1.10.0's `LZ4HC_compress_hashChain` with 8 attempts, no dictionary, no pattern analysis and no chain swap,
// as `LZ4_compress_HC(.., 4)` runs it: the same sequences, so the same bytes. Positions are offsets from the piece's
// first byte; an index is a position plus the piece's base (`zbase`).

const MINMATCH: i64 = 4;
const MFLIMIT: i64 = 12;
const LASTLITERALS: i64 = 5;
const OPTIMAL_ML: i64 = 18;
const DISTANCE_MAX: u64 = 65535;
const CHAIN_AT: usize = 4 << LZ_HASH_LOG;

/// The piece's byte address of position `p`.
#[inline(always)]
fn at(src: usize, p: i64) -> usize {
    src.wrapping_add(p as usize)
}

/// LZ4 HC's hash of a 4-byte word: its hash table's byte offset.
#[inline(always)]
fn lz_hash(x: u32) -> usize {
    ((x.wrapping_mul(2_654_435_761) >> (32 - LZ_HASH_LOG)) as usize) << 2
}

/// A match: its length and offset.
#[derive(Clone, Copy, Default)]
struct Match {
    len: i64,
    off: u64,
}

/// The output of a piece's compression: where it is written, and the sequences' cursor and anchor.
struct Lz {
    src: usize,
    ip: i64,
    anchor: i64,
    op: usize,
}

impl Lz {
    /// LZ4's length past 15: `len / 255` bytes of 255, then `len % 255`.
    unsafe fn length(&mut self, len: i64) {
        let (k, rest) = (len as u64 / 255, len as u64 % 255);
        // SAFETY: the output's room (`lz4_bound`).
        unsafe {
            fill(self.op, k, u64::MAX);
            st8(self.op + k as usize, rest as u32);
        }
        self.op += k as usize + 1;
    }

    /// `LZ4HC_encodeSequence`: the literals from the anchor to the cursor, then `m`; the cursor past it, the anchor
    /// at it.
    unsafe fn encode(&mut self, m: Match) {
        let len = self.ip - self.anchor;
        let token = self.op;
        self.op += 1;
        // SAFETY: as `length`'s.
        unsafe {
            let mut tok = len;
            if len >= 15 {
                self.length(len - 15);
                tok = 15;
            }
            tok <<= 4;
            copy(self.op, at(self.src, self.anchor), len as u64);
            self.op += len as usize;
            st16(self.op, m.off as u32);
            self.op += 2;
            let l = m.len - MINMATCH;
            if l >= 15 {
                self.length(l - 15);
                tok += 15;
            } else {
                tok += l;
            }
            st8(token, tok as u32);
        }
        self.ip += m.len;
        self.anchor = self.ip;
    }
}

impl State {
    /// `LZ4HC_InsertAndGetWiderMatch` at level 4 for the piece at `src`: the positions before `ip` inserted, then up
    /// to 8 entries of `ip`'s chain tried for a match longer than `longest`, reaching back to `low` and on to
    /// `high`. Its match (`longest` long if none) and back count.
    unsafe fn lz_find(&mut self, src: usize, ip: i64, low: i64, high: i64, longest: i64) -> (Match, i64) {
        let lz = self.part(part::LZ);
        let chain = lz + CHAIN_AT;
        let g = u64::from(self.zbase);
        let ip_index = g.wrapping_add(ip as u64);
        // SAFETY: the compressor's tables, and the piece's bytes (3 before it, 8 after readable).
        unsafe {
            // The positions before `ip` in the hash table and the chain (`LZ4HC_Insert`).
            let mut v = u64::from(self.znext);
            while v < ip_index {
                let slot = lz + lz_hash(ld32(at(src, v.wrapping_sub(g) as i64)));
                let delta = v.wrapping_sub(u64::from(ld32(slot))).min(DISTANCE_MAX);
                st16(chain + (((v & 0xffff) as usize) << 1), delta as u32);
                st32(slot, v as u32);
                v += 1;
            }
            self.znext = ip_index as u32;
            let lowest = if g + DISTANCE_MAX + 1 > ip_index { g } else { ip_index - DISTANCE_MAX };
            let look_back = ip - low;
            let pattern = ld32(at(src, ip));
            let mut m = u64::from(ld32(lz + lz_hash(pattern)));
            let mut tries = LZ_ATTEMPTS;
            let (mut best, mut back) = (Match { len: longest, off: 0 }, 0i64);
            while m >= lowest && tries > 0 {
                tries -= 1;
                let mp = m.wrapping_sub(g) as i64;
                let a = ld16(at(src, low + best.len - 1));
                let b = ld16(at(src, mp - look_back + best.len - 1));
                if a == b && ld32(at(src, mp)) == pattern {
                    let bk = lz_count_back(src, ip, mp, low);
                    let ml = lz_count(src, ip + MINMATCH, mp + MINMATCH, high) + MINMATCH - bk;
                    if ml > best.len {
                        best = Match { len: ml, off: ip_index.wrapping_sub(m) };
                        back = bk;
                    }
                }
                m = m.wrapping_sub(u64::from(ld16(chain + (((m & 0xffff) as usize) << 1))));
            }
            self.zoff = best.off as u32;
            self.zback = back as u32;
            (best, back)
        }
    }

    /// The `n` bytes at `src` as one LZ4 block at `dst` (`LZ4_compress_HC(.., 4)`'s bytes); its length. `dst` has
    /// room for `lz4_bound(n)` bytes and the 8 past a cell; `src`'s 3 bytes before it and 8 after are readable.
    unsafe fn lz4(&mut self, src: usize, n: u64, dst: usize) -> u64 {
        // `LZ4HC_init_internal`, the context reused: this piece's indices start 64 KB past the last one's end.
        let mut start = u64::from(self.zbase) + u64::from(self.zprev);
        if start > 1 << 30 {
            // SAFETY: the compressor's hash table.
            unsafe { zero(self.part(part::LZ), 4 << LZ_HASH_LOG) };
            start = 0;
        }
        let g = (start + 65536) as u32;
        self.zbase = g;
        self.znext = g;
        self.zprev = n as u32;
        let n = n as i64;
        let mut z = Lz { src, ip: 0, anchor: 0, op: dst };
        let (mflimit, matchlimit) = (n - MFLIMIT, n - LASTLITERALS);
        // SAFETY: as `lz_find`'s, and the output's room.
        unsafe {
            if n > MFLIMIT {
                'main: while z.ip <= mflimit {
                    let (m, _) = self.lz_find(src, z.ip, z.ip, matchlimit, MINMATCH - 1);
                    if m.len < MINMATCH {
                        z.ip += 1;
                        continue;
                    }
                    let (mut start0, mut m0, mut m1) = (z.ip, m, m);
                    let (mut start2, mut m2, mut start3, mut m3);
                    'search2: loop {
                        if z.ip + m1.len <= mflimit {
                            let s2 = z.ip + m1.len - 2;
                            let (m, b) = self.lz_find(src, s2, z.ip, matchlimit, m1.len);
                            (start2, m2) = (s2 + b, m);
                        } else {
                            (start2, m2) = (0, Match::default());
                        }
                        if m2.len <= m1.len {
                            z.encode(m1);
                            continue 'main;
                        }
                        if start0 < z.ip && start2 < z.ip + m0.len {
                            z.ip = start0;
                            m1 = m0;
                        }
                        if start2 - z.ip < 3 {
                            z.ip = start2;
                            m1 = m2;
                            continue 'search2;
                        }
                        'search3: loop {
                            if start2 - z.ip < OPTIMAL_ML {
                                let gap = start2 - z.ip;
                                let mut new_ml = m1.len.min(OPTIMAL_ML);
                                if z.ip + new_ml > start2 + m2.len - MINMATCH {
                                    new_ml = gap + m2.len - MINMATCH;
                                }
                                let correction = new_ml - gap;
                                if correction > 0 {
                                    start2 += correction;
                                    m2.len -= correction;
                                }
                            }
                            if start2 + m2.len <= mflimit {
                                let s3 = start2 + m2.len - 3;
                                let (m, b) = self.lz_find(src, s3, start2, matchlimit, m2.len);
                                (start3, m3) = (s3 + b, m);
                            } else {
                                (start3, m3) = (0, Match::default());
                            }
                            if m3.len <= m2.len {
                                // No better third: the first two encoded.
                                if start2 < z.ip + m1.len {
                                    m1.len = start2 - z.ip;
                                }
                                z.encode(m1);
                                z.ip = start2;
                                z.encode(m2);
                                continue 'main;
                            }
                            let e1 = z.ip + m1.len;
                            if start3 < e1 + 3 {
                                if start3 >= e1 {
                                    // The first written now; the second dropped, the third becomes the first.
                                    if start2 < e1 {
                                        let correction = e1 - start2;
                                        start2 += correction;
                                        m2.len -= correction;
                                        if m2.len < MINMATCH {
                                            start2 = start3;
                                            m2 = m3;
                                        }
                                    }
                                    z.encode(m1);
                                    z.ip = start3;
                                    m1 = m3;
                                    start0 = start2;
                                    m0 = m2;
                                    continue 'search2;
                                }
                                start2 = start3;
                                m2 = m3;
                                continue 'search3;
                            }
                            // Three ascending matches: the first written, the second becomes the first, the third
                            // the second.
                            if start2 < e1 {
                                let gap = start2 - z.ip;
                                if gap < OPTIMAL_ML {
                                    m1.len = m1.len.min(OPTIMAL_ML);
                                    if z.ip + m1.len > start2 + m2.len - MINMATCH {
                                        m1.len = gap + m2.len - MINMATCH;
                                    }
                                    let correction = m1.len - gap;
                                    if correction > 0 {
                                        start2 += correction;
                                        m2.len -= correction;
                                    }
                                } else {
                                    m1.len = gap;
                                }
                            }
                            z.encode(m1);
                            z.ip = start2;
                            m1 = m2;
                            start2 = start3;
                            m2 = m3;
                        }
                    }
                }
            }
            // The last literals.
            let run = n - z.anchor;
            let token = z.op;
            z.op += 1;
            if run >= 15 {
                st8(token, 0xf0);
                z.length(run - 15);
            } else {
                st8(token, (run << 4) as u32);
            }
            copy(z.op, at(src, z.anchor), run as u64);
            (z.op + run as usize - dst) as u64
        }
    }
}

/// `LZ4HC_countBack`: minus the bytes before `ip` and `mp` that are the same, down to `low` and to the piece's first
/// byte; a word at a time, the last word's top bytes by its leading zeros.
unsafe fn lz_count_back(src: usize, ip: i64, mp: i64, low: i64) -> i64 {
    let min = (low - ip).max(-mp);
    let mut back = 0i64;
    // SAFETY: the piece's bytes, 3 before it readable.
    unsafe {
        while back - min > 3 {
            let v = ld32(at(src, ip + back - 4)) ^ ld32(at(src, mp + back - 4));
            if v != 0 {
                return back - i64::from(v.leading_zeros() >> 3);
            }
            back -= 4;
        }
        let rest = back - min;
        if rest > 0 {
            let v = ld32(at(src, ip + back - 4)) ^ ld32(at(src, mp + back - 4));
            back -= i64::from(v.leading_zeros() >> 3).min(rest);
        }
    }
    back
}

/// `LZ4_count`: the bytes from `p` and `m` that are the same, up to `limit`, a word at a time.
unsafe fn lz_count(src: usize, p: i64, m: i64, limit: i64) -> i64 {
    let mut k = 0i64;
    // SAFETY: the piece's bytes, 8 after it readable.
    unsafe {
        while p + k + 8 <= limit {
            let v = ld64(at(src, p + k)) ^ ld64(at(src, m + k));
            if v != 0 {
                return k + i64::from(v.trailing_zeros() >> 3);
            }
            k += 8;
        }
        let rest = (limit - (p + k)).max(0);
        let v = cell_get(at(src, p + k), rest as u64) ^ cell_get(at(src, m + k), rest as u64);
        k + i64::from(v.trailing_zeros() >> 3).min(rest)
    }
}

// ---- the ops, as the JIT's and the device's are called ------------------------------------------------------------

/// The state at `desc`, for the host's phases (`f16::Writer::finish_by_phases`).
///
/// # Safety
/// As `state`'s.
pub(crate) unsafe fn state_of<'s>(desc: *const u8) -> &'s mut State {
    // SAFETY: the caller's.
    unsafe { state(desc) }
}

/// The state at `desc`.
///
/// # Safety
/// `desc` is a writer's state, each part at its offset from it with its room.
#[inline(always)]
unsafe fn state<'s>(desc: *const u8) -> &'s mut State {
    // SAFETY: the caller's.
    unsafe { &mut *(desc as *mut State) }
}

/// A node at the end, in preorder, open.
///
/// # Safety
/// `desc` is a writer's state (`state`).
#[inline(always)]
pub unsafe fn w_open(desc: *const u8, number: u32, start: u64) -> u32 {
    // SAFETY: the caller's.
    unsafe {
        let s = state(desc);
        if s.flags & G17 != 0 {
            return code(s.open17(number, start, true).map(|_| ()));
        }
        code(s.open_node(number, start, true).map(|_| ()))
    }
}

/// Every block of a tape of `n` nodes made, for cursors from the middle (`State::make_blocks`).
///
/// # Safety
/// `desc` is a writer's state, its room reserved (`reserve_run`).
pub unsafe fn w_make_blocks(desc: *const u8, n: u32) -> u32 {
    // SAFETY: the caller's.
    unsafe {
        let s = state(desc);
        // Format 17 is written in order (its writers from the middle are format 16's, decision 0726).
        if s.flags & G17 != 0 {
            return code(s.fail(fail::OUTSIDE, 0));
        }
        code(s.make_blocks(n))
    }
}

/// Part 2c's first half (decision 0726): each block's side area made for its entries (`State::mid_areas`).
///
/// # Safety
/// `desc` is a writer's state whose cursors from the middle kept their entries in `kept` (`Cursor::resume`), every
/// chunk written.
pub unsafe fn w_mid_areas(desc: *const u8, kept: *const u8) -> u32 {
    // SAFETY: the caller's.
    unsafe { code(state(desc).mid_areas(kept as usize)) }
}

/// Part 2c's second half: the kept entries `from..to` each at its rank among its list's rows (`State::mid_place`).
///
/// # Safety
/// As `w_mid_areas`', after it; no other caller places these entries.
pub unsafe fn w_mid_place(desc: *const u8, kept: *const u8, from: u32, to: u32) {
    // SAFETY: the caller's.
    unsafe { state(desc).mid_place(kept as usize, from, to) }
}

/// The state once cursors from the middle wrote every chunk (`State::end_middle`).
///
/// # Safety
/// `desc` is a writer's state.
pub unsafe fn w_end_middle(desc: *const u8, n: u32, prev_start: u64) {
    // SAFETY: the caller's.
    unsafe { state(desc).end_middle(n, prev_start) }
}

/// The innermost open node's end: its length, and an inner node's slot.
///
/// # Safety
/// As `w_open`'s.
#[inline(always)]
pub unsafe fn w_close(desc: *const u8, end: u64) -> u32 {
    // SAFETY: the caller's.
    unsafe {
        let s = state(desc);
        code(if s.flags & G17 != 0 { s.close17(end) } else { s.close(end) })
    }
}

/// Format 17's run of nodes given at once (`State::run17`).
///
/// # Safety
/// `desc` is a format 17 writer's state; `run`'s columns hold its `n` nodes each.
#[inline(always)]
pub unsafe fn w_run17(desc: *const u8, run: &Run17) -> u32 {
    // SAFETY: the caller's.
    unsafe { code(state(desc).run17(run)) }
}

/// A closed node with no children: `open` then `close`, without push, pop or settle.
///
/// # Safety
/// As `w_open`'s.
#[inline(always)]
pub unsafe fn w_leaf(desc: *const u8, number: u32, start: u64, end: u64) -> u32 {
    // SAFETY: the caller's.
    unsafe {
        let s = state(desc);
        code(if s.flags & G17 != 0 { s.leaf17(number, start, end) } else { s.leaf(number, start, end) })
    }
}

/// A walk's hold on the writer, as the lean parser's `Walk` holds its tape's columns: the block it writes (its room
/// and side area), the next node, the start before, and the open nodes' frames, kept by the walk as its own. An open,
/// a leaf and a close store the node's cells through them, at the widths `X` (`Fixed`: a store of the cell's width at
/// a constant offset), with no test of their bounds: as `Walk`'s, the caller's are in order (`begin`). The state is
/// reached only to begin a block (and settle the one before) and to close a node of a block before: then its own op
/// writes the node, the cursor's fields given to it and taken back. The bytes are the state's ops'.
///
/// A cursor from the middle (`MID`, decision 0726: `resume`) writes one chunk of a tape's nodes, from node `n` with
/// the frames of the nodes open there, while other cursors write the other chunks: every block is made before
/// (`State::make_blocks`), none is settled by it (`finish` makes every block final), and the state's own fields are
/// never its (`end_middle` sets them once every chunk is written).
pub struct Cursor<X: CellWidths, const MID: bool = false> {
    s: *mut State,
    room: usize,
    area: usize,
    n: u32,
    prev_start: u64,
    source_len: u64,
    opens: usize,
    open_len: u32,
    /// The writer's record of its nodes (`f16::Writer::cursor_parts`), each pushed as it is written, so the tape's
    /// auxiliary index is laid from it, not read back off the tape; null where the walk keeps none.
    rec: *mut crate::aux_index::Nodes,
    /// The writer's language's number of each of the walk's own (`number`); none where they are the language's.
    numbers: *const u32,
    numbers_len: usize,
    /// A cursor from the middle's held block's number, and the kept entries' room (`State::mid_entry`).
    hb: u32,
    kept: usize,
    /// Format 17 (`G17`): each node written by the state's ops (`g17`), the cursor's fields given to them and taken
    /// back.
    g17: bool,
    x: core::marker::PhantomData<X>,
}

impl<X: CellWidths> Cursor<X, true> {
    /// A cursor from the middle on the writer's state `desc`: its next node `n`, the start of node `n - 1`
    /// (`prev_start`), and the frames of the nodes open there (outermost first: each node, its children so far, its
    /// last child or `NONE`, its start), kept in `buf`. It keeps no record of its nodes, and writes the walk's own
    /// numbers (the device's tapes', `ENTRIES`').
    ///
    /// # Safety
    /// `desc` is a writer's state whose blocks are made for the tape (`State::make_blocks`), of widths `X`; `buf` has
    /// room for every frame the chunk holds open at once (`OPEN` bytes each); no other cursor writes this chunk's
    /// nodes, and the frames are the nodes open at node `n` of the tape the chunks write.
    ///
    /// Each side-list entry's row is marked in its list's mask and the entry kept in `kept` (room for every block's
    /// (`kept_init`'s scratch); once every chunk is written, `w_mid_areas` and `w_mid_place` place each at its rank.
    pub unsafe fn resume(desc: *mut u8, buf: *mut u8, n: u32, prev_start: u64, frames: &[(u32, u32, u32, u64)], kept: *mut u64) -> Self {
        // SAFETY: the caller's.
        unsafe {
            let s: *mut State = state(desc);
            let st = &*s;
            let hb = if n == 0 { 0 } else { (n - 1) / Z };
            let block = st.block(hb);
            let opens = buf as usize;
            for (k, &(i, idx, last, start)) in frames.iter().enumerate() {
                let t = opens + k * OPEN as usize;
                st32(t, i);
                st32(t + 4, idx);
                st32(t + 8, last);
                st64(t + 16, start);
            }
            Cursor { s, room: block.room, area: block.area, n, prev_start, source_len: st.source_len, opens, open_len: frames.len() as u32, hb, kept: kept as usize, rec: std::ptr::null_mut(), numbers: std::ptr::null(), numbers_len: 0, g17: false, x: core::marker::PhantomData }
        }
    }

    /// The next node.
    pub fn nodes(&self) -> u32 {
        self.n
    }

    /// The start of the last node written.
    pub fn prev_start(&self) -> u64 {
        self.prev_start
    }
}

impl<X: CellWidths> Cursor<X> {
    /// The writer's state `desc`, held.
    ///
    /// # Safety
    /// `desc` is a writer's state, its room reserved for the walk (`Writer::reserve_run`: each node, each open frame),
    /// of widths `X`; nothing else writes it while the cursor is held. The walk's nodes are in order, as a parser's
    /// are: each start at or past the one before, each end at or past its node's start, every one within the source,
    /// and a node is open for each node but the first (a debug build checks each).
    #[inline(always)]
    pub unsafe fn begin(desc: *mut u8) -> Self {
        // SAFETY: the caller's.
        let s: *mut State = unsafe { state(desc) };
        // SAFETY: as above; the block of the node before is made.
        unsafe {
            let st = &*s;
            let g17 = st.flags & G17 != 0;
            let (room, area) = if st.n == 0 || g17 {
                (0, 0)
            } else {
                let b = st.block((st.n - 1) / Z);
                (b.room, b.area)
            };
            Cursor { s, room, area, n: st.n, prev_start: st.prev_start, source_len: st.source_len, opens: st.part(part::OPEN), open_len: st.open_len, hb: 0, kept: 0, rec: std::ptr::null_mut(), numbers: std::ptr::null(), numbers_len: 0, g17, x: core::marker::PhantomData }
        }
    }

    /// `begin`, each node pushed to the writer's record `rec` as it is written (`f16::Writer::cursor_parts`), and
    /// the walk's own numbers the writer's language's `numbers` (`number`; empty: the walk's are the language's).
    ///
    /// # Safety
    /// As `begin`'s; `rec` is the writer's record, which nothing else reads or writes while the cursor is held, and
    /// `numbers` outlives the cursor and holds every number the walk writes.
    #[inline(always)]
    pub unsafe fn recording(desc: *mut u8, rec: *mut crate::aux_index::Nodes, numbers: &[u32]) -> Self {
        // SAFETY: the caller's.
        let mut cursor = unsafe { Self::begin(desc) };
        cursor.rec = rec;
        cursor.numbers = numbers.as_ptr();
        cursor.numbers_len = numbers.len();
        cursor
    }

}

impl<X: CellWidths, const MID: bool> Cursor<X, MID> {
    /// Block `n / Z` held, made before (`MID`'s `start_block`).
    #[inline(always)]
    unsafe fn hold_block(&mut self) {
        // SAFETY: `resume`'s: every block is made.
        let block = unsafe { (*self.s).block(self.n / Z) };
        (self.room, self.area, self.hb) = (block.room, block.area, self.n / Z);
    }

    /// The file's first node, from the middle (`open_node_x`'s at node 0): its code, gap and checkpoint, its frame
    /// pushed where `push`.
    #[inline(always)]
    unsafe fn first_from_middle(&mut self, number: u32, start: u64, push: bool) {
        // SAFETY: as `hold_block`'s; the frames' room is `resume`'s.
        unsafe {
            self.hold_block();
            self.code(0, number);
            self.put(1, 0, 0);
            (*self.s).put_checkpoint_x::<X>(self.room, 0, start);
            self.prev_start = start;
            self.n = 1;
            if push {
                let t = self.opens + self.open_len as usize * OPEN as usize;
                st32(t, 0);
                st32(t + 4, 0);
                st32(t + 8, NONE);
                st64(t + 16, start);
                self.open_len += 1;
            }
        }
    }

    /// The writer's language's number of the walk's own `number` (`recording`'s table).
    #[inline(always)]
    pub fn number(&self, number: u32) -> u32 {
        if self.numbers_len == 0 {
            return number;
        }
        debug_assert!((number as usize) < self.numbers_len, "a number the walk's table holds");
        // SAFETY: `recording`'s: the table holds every number the walk writes.
        unsafe { *self.numbers.add(number as usize) }
    }

    /// Node `self.n` in the record, where it is kept: its code, its subtree's end (`u32::MAX` until it closes), its
    /// start and its end.
    #[inline(always)]
    fn record(&mut self, code: u32, subtree: u32, start: u64, end: u64) {
        if !self.rec.is_null() {
            // SAFETY: `recording`'s: the record is the cursor's while held.
            unsafe { (*self.rec).push(code, subtree, start as u32, end as u32) };
        }
    }

    /// Format 17's op `op` on the state (`g17`), the cursor's fields given to it and taken back. A failure is the
    /// state's (`Writer::failure`).
    #[inline(always)]
    fn op17(&mut self, op: impl FnOnce(&mut State) -> R) {
        let _ = op(self.give());
        // SAFETY: `begin`'s: the state is the cursor's while held.
        let st = unsafe { &*self.s };
        (self.n, self.prev_start, self.open_len) = (st.n, st.prev_start, st.open_len);
    }

    /// The state, its fields the cursor's.
    #[inline(always)]
    fn give(&mut self) -> &mut State {
        // SAFETY: `begin`'s: the state is the cursor's while held.
        let st = unsafe { &mut *self.s };
        st.n = self.n;
        st.prev_start = self.prev_start;
        st.open_len = self.open_len;
        st
    }

    /// The fields back from the state, after its op: the block of the node before's.
    #[inline(always)]
    fn take(&mut self) {
        // SAFETY: as `give`'s; a node is written, its block made.
        unsafe {
            let st = &*self.s;
            self.n = st.n;
            self.prev_start = st.prev_start;
            self.open_len = st.open_len;
            if st.n != 0 && st.bad == 0 {
                let b = st.block((st.n - 1) / Z);
                (self.room, self.area) = (b.room, b.area);
            }
        }
    }

    #[inline(always)]
    fn block(&self) -> Block {
        Block { room: self.room, area: self.area }
    }

    /// Row `j`'s code `number` in the held block.
    #[inline(always)]
    unsafe fn code(&mut self, j: u32, number: u32) {
        let block = self.block();
        // SAFETY: the held block is made, `j` a row of it.
        unsafe {
            if MID {
                (*self.s).mid_code_at(self.hb, j, number, block, self.kept);
            } else {
                (*self.s).put_code_at(j, number, block);
            }
        }
    }

    /// Row `j`'s value `v` in array `a` of the held block.
    #[inline(always)]
    unsafe fn put(&mut self, a: usize, j: u32, v: u64) {
        let block = self.block();
        // SAFETY: the held block is made, `j` a row of it.
        unsafe {
            if MID {
                (*self.s).mid_put_x::<X>(a, self.hb, j, v, block, self.kept);
            } else {
                (*self.s).put_at_x::<X>(a, j, v, block);
            }
        }
    }

    /// Block `n / Z` made and held, its first node next (`walk`'s `base[n / STRIDE]` at a stride's first node): format
    /// 16's room, table entry, side area and presence (`new_block`).
    #[inline(always)]
    unsafe fn start_block(&mut self) {
        let b = self.n / Z;
        // SAFETY: `begin`'s: the parts' room reserved; `new_block` reads none of the cursor's fields.
        unsafe {
            let st = &mut *self.s;
            let r = st.new_block(b);
            debug_assert!(r.is_ok(), "the writer's block, its room reserved");
            let block = st.block(b);
            (self.room, self.area) = (block.room, block.area);
        }
    }

    /// The block before the held one final where it is (`settle`), once the held block's first node is written.
    #[inline(always)]
    unsafe fn settle_before(&mut self) {
        let b = (self.n - 1) / Z;
        // SAFETY: `begin`'s; the state's fields the cursor's for it.
        unsafe {
            self.give();
            let r = (*self.s).settle(b - 1);
            debug_assert!(r.is_ok(), "the writer's settle, its room reserved");
        }
    }

    /// Node `n` of `number` at `start`, in the held block, its first where `FIRST` (its block made by `start_block`):
    /// the slot of the node before, its code, gap and checkpoint; its frame pushed where `push`. Its row.
    #[inline(always)]
    unsafe fn node<const FIRST: bool>(&mut self, number: u32, start: u64, push: bool) -> u32 {
        let i = self.n;
        let j = i % Z;
        debug_assert!(start >= self.prev_start && start <= self.source_len, "the walk's starts in order, in the source");
        debug_assert!((j == 0) == FIRST && i != 0 && self.open_len != 0 && i + 1 < MAX_NODES, "the cursor's node is in its block, inside the root");
        // SAFETY: the caller's: the held block is node `i`'s; each frame in the OPEN part's reserved room.
        unsafe {
            if self.open_len != 0 {
                let t = self.opens + (self.open_len as usize - 1) * OPEN as usize;
                let (p, idx, last) = (ld32(t), ld32(t + 4), ld32(t + 8));
                st32(t + 4, idx.wrapping_add(1));
                st32(t + 8, i);
                if i.wrapping_sub(1) != p {
                    let v = if idx.is_multiple_of(K) { u64::from(i.wrapping_sub(p)) << 2 | 3 } else { u64::from(i.wrapping_sub(last)) << 2 | 1 };
                    if FIRST {
                        // The node before is the block before's last.
                        if MID {
                            let b = (*self.s).block((i - 1) / Z);
                            (*self.s).mid_put_x::<X>(0, (i - 1) / Z, (i - 1) % Z, v, b, self.kept);
                        } else {
                            let r = (*self.s).put_x::<X>(0, i - 1, v);
                            debug_assert!(r.is_ok());
                        }
                    } else {
                        self.put(0, j - 1, v);
                    }
                }
            }
            self.code(j, number);
            self.put(1, j, start - self.prev_start);
            if j.is_multiple_of(K) {
                (*self.s).put_checkpoint_x::<X>(self.room, j, start);
            }
            self.prev_start = start;
            self.n = i + 1;
            if push {
                let t = self.opens + self.open_len as usize * OPEN as usize;
                st32(t, i);
                st32(t + 4, 0);
                st32(t + 8, NONE);
                st64(t + 16, start);
                self.open_len += 1;
            }
        }
        j
    }

    /// A node opened at `start` (`w_open`).
    ///
    /// # Safety
    /// As `begin`'s.
    #[inline(always)]
    pub unsafe fn open(&mut self, number: u32, start: u64) {
        self.record(number, u32::MAX, start, 0);
        if self.g17 {
            // SAFETY: the caller's.
            return self.op17(|s| unsafe { s.open17(number, start, true).map(|_| ()) });
        }
        // SAFETY: the caller's.
        unsafe {
            if self.n == 0 && MID {
                self.first_from_middle(number, start, true);
            } else if self.n == 0 {
                // The root: the file's first node, its block the first (`walk`'s document).
                let r = self.give().open_node_x::<X>(number, start, true);
                debug_assert!(r.is_ok(), "the writer's open, its room reserved");
                self.take();
            } else if self.n.is_multiple_of(Z) {
                if MID {
                    self.hold_block();
                } else {
                    self.start_block();
                }
                self.node::<true>(number, start, true);
                if !MID {
                    self.settle_before();
                }
            } else {
                self.node::<false>(number, start, true);
            }
        }
    }

    /// A leaf from `start` to `end` (`w_leaf`).
    ///
    /// # Safety
    /// As `begin`'s.
    #[inline(always)]
    pub unsafe fn leaf(&mut self, number: u32, start: u64, end: u64) {
        debug_assert!(end >= start && end <= self.source_len, "a leaf's end past its start, in the source");
        self.record(number, self.n + 1, start, end);
        if self.g17 {
            // SAFETY: the caller's.
            return self.op17(|s| unsafe { s.leaf17(number, start, end) });
        }
        // SAFETY: the caller's.
        unsafe {
            if self.n == 0 && MID {
                self.first_from_middle(number, start, false);
                self.put(2, 0, end - start);
            } else if self.n == 0 {
                // The file's one node.
                let r = self.give().leaf_x::<X>(number, start, end);
                debug_assert!(r.is_ok(), "the writer's leaf, its room reserved");
                self.take();
            } else if self.n.is_multiple_of(Z) {
                if MID {
                    self.hold_block();
                } else {
                    self.start_block();
                }
                let j = self.node::<true>(number, start, false);
                self.put(2, j, end - start);
                if !MID {
                    self.settle_before();
                }
            } else {
                let j = self.node::<false>(number, start, false);
                self.put(2, j, end - start);
            }
        }
    }

    /// A node of one leaf child, both at once (`w_leaf_in`): the node from `start` to `end`, its child from `cs` to
    /// `ce`.
    ///
    /// # Safety
    /// As `begin`'s.
    #[inline(always)]
    pub unsafe fn leaf_in(&mut self, number: u32, child: u32, start: u64, cs: u64, ce: u64, end: u64) {
        debug_assert!(cs >= start && ce >= cs && end >= ce && end <= self.source_len, "the node's and its child's bounds in order");
        self.record(number, self.n + 2, start, end);
        self.record(child, self.n + 2, cs, ce);
        if self.g17 {
            // SAFETY: the caller's.
            return self.op17(|s| unsafe { s.leaf_in17(number, child, start, cs, ce, end) });
        }
        // SAFETY: the caller's.
        unsafe {
            debug_assert!(!(MID && self.n == 0), "a cursor from the middle's first node is opened");
            if self.n == 0 {
                // The file's one node and its child.
                let r = self.give().leaf_in_x::<X>(number, child, start, cs, ce, end);
                debug_assert!(r.is_ok(), "the writer's node of one leaf, its room reserved");
                self.take();
                return;
            }
            let first = self.n.is_multiple_of(Z);
            let j = if first {
                if MID {
                    self.hold_block();
                } else {
                    self.start_block();
                }
                self.node::<true>(number, start, false)
            } else {
                self.node::<false>(number, start, false)
            };
            self.put(2, j, end - start);
            self.put(0, j, 2 << 1);
            if first && !MID {
                self.settle_before();
            }
            // The child: the node's first, so no slot of the node before describes it; its block's first where the
            // node is the block's last.
            let cj = j + 1;
            let child_first = cj == Z;
            if child_first {
                if MID {
                    self.hold_block();
                } else {
                    self.start_block();
                }
            }
            let cj = cj % Z;
            self.code(cj, child);
            self.put(1, cj, cs - start);
            if cj.is_multiple_of(K) {
                (*self.s).put_checkpoint_x::<X>(self.room, cj, cs);
            }
            self.put(2, cj, ce - cs);
            self.prev_start = cs;
            self.n += 1;
            if child_first && !MID {
                self.settle_before();
            }
        }
    }

    /// The innermost open node closed at `end` (`w_close`): its length, and an inner node's size.
    ///
    /// # Safety
    /// As `begin`'s; a node is open.
    #[inline(always)]
    pub unsafe fn close(&mut self, end: u64) {
        debug_assert!(self.open_len != 0, "a node is open");
        // SAFETY: the caller's: the innermost open frame.
        unsafe {
            let t = self.opens + (self.open_len as usize - 1) * OPEN as usize;
            let (i, start) = (ld32(t), ld64(t + 16));
            debug_assert!(end >= start && end <= self.source_len, "a close's end past its node's start, in the source");
            if !self.rec.is_null() {
                // `recording`'s: its subtree ends here, and its span.
                let rec = &mut *self.rec;
                rec.end[i as usize] = self.n;
                rec.stop[i as usize] = end as u32;
            }
            if self.g17 {
                return self.op17(|s| s.close17(end));
            }
            // The node in the held block: its cells there, and no block to settle.
            if i / Z == (self.n - 1) / Z {
                self.open_len -= 1;
                let j = i % Z;
                self.put(2, j, end - start);
                let size = self.n - i;
                if size > 1 {
                    self.put(0, j, u64::from(size) << 1);
                }
                return;
            }
            // A node in a block before (`walk`'s close at `ord`): its cells stored in its block, made already; then
            // the block final once a node past it is made and its nodes are closed (`settle`, format 16's).
            self.open_len -= 1;
            let (b, j) = (i / Z, i % Z);
            let st = &mut *self.s;
            let block = st.block(b);
            let size = self.n - i;
            if MID {
                st.mid_put_x::<X>(2, b, j, end - start, block, self.kept);
                if size > 1 {
                    st.mid_put_x::<X>(0, b, j, u64::from(size) << 1, block, self.kept);
                }
            } else {
                st.put_at_x::<X>(2, j, end - start, block);
                if size > 1 {
                    st.put_at_x::<X>(0, j, u64::from(size) << 1, block);
                }
            }
            if !MID && self.n > (b + 1) * Z {
                self.give();
                let r = (*self.s).settle(b);
                debug_assert!(r.is_ok(), "the writer's settle, its room reserved");
                self.take();
            }
        }
    }
}

impl<X: CellWidths, const MID: bool> Drop for Cursor<X, MID> {
    /// The state's fields the walk's (a cursor from the middle's never are: `end_middle`).
    fn drop(&mut self) {
        if !MID {
            self.give();
        }
    }
}

/// `w_open`, the language's widths `X`'s (`Fixed`): a caller that knows them, as a generated parser knows its own.
///
/// # Safety
/// As `w_open`'s; the state's widths are `X`'s.
#[inline(always)]
pub unsafe fn w_open_with<X: CellWidths>(desc: *const u8, number: u32, start: u64) -> u32 {
    // SAFETY: the caller's.
    unsafe {
        let s = state(desc);
        if s.flags & G17 != 0 {
            return code(s.open17(number, start, true).map(|_| ()));
        }
        code(s.open_node_x::<X>(number, start, true).map(|_| ()))
    }
}

/// `w_close`, as `w_open_with`.
///
/// # Safety
/// As `w_close`'s; the state's widths are `X`'s.
#[inline(always)]
pub unsafe fn w_close_with<X: CellWidths>(desc: *const u8, end: u64) -> u32 {
    // SAFETY: the caller's.
    unsafe {
        let s = state(desc);
        code(if s.flags & G17 != 0 { s.close17(end) } else { s.close_x::<X>(end) })
    }
}

/// `w_leaf`, as `w_open_with`.
///
/// # Safety
/// As `w_leaf`'s; the state's widths are `X`'s.
#[inline(always)]
pub unsafe fn w_leaf_with<X: CellWidths>(desc: *const u8, number: u32, start: u64, end: u64) -> u32 {
    // SAFETY: the caller's.
    unsafe {
        let s = state(desc);
        code(if s.flags & G17 != 0 { s.leaf17(number, start, end) } else { s.leaf_x::<X>(number, start, end) })
    }
}

/// A node of one leaf child, both written at once (`leaf_in_x`), as `w_open_with`.
///
/// # Safety
/// As `w_leaf`'s; the state's widths are `X`'s.
#[inline(always)]
pub unsafe fn w_leaf_in_with<X: CellWidths>(desc: *const u8, number: u32, child: u32, start: u64, cs: u64, ce: u64, end: u64) -> u32 {
    // SAFETY: the caller's.
    unsafe {
        let s = state(desc);
        code(if s.flags & G17 != 0 { s.leaf_in17(number, child, start, cs, ce, end) } else { s.leaf_in_x::<X>(number, child, start, cs, ce, end) })
    }
}

/// The nodes so far final but for the open ones; the blocks the frontier passed settled.
///
/// # Safety
/// As `w_open`'s.
#[inline(always)]
pub unsafe fn w_commit(desc: *const u8) -> u32 {
    // SAFETY: the caller's.
    unsafe {
        let s = state(desc);
        if s.flags & G17 != 0 {
            // Format 17 has no block to make final: a node is in its group as written.
            s.frontier = s.n;
            return 0;
        }
        code(s.commit())
    }
}

/// Node `i`'s code given again; its block not final.
///
/// # Safety
/// As `w_open`'s.
pub unsafe fn w_retag(desc: *const u8, i: u32, number: u32) -> u32 {
    // SAFETY: the caller's.
    unsafe {
        let s = state(desc);
        code(if s.flags & G17 != 0 { s.retag17(i, number) } else { s.retag(i, number) })
    }
}

/// Open node `i`'s start given again: its gap, its checkpoint and the next node's gap.
///
/// # Safety
/// As `w_open`'s.
pub unsafe fn w_set_start(desc: *const u8, i: u32, start: u64) -> u32 {
    // SAFETY: the caller's.
    unsafe {
        let s = state(desc);
        code(if s.flags & G17 != 0 { s.set_start17(i, start) } else { s.set_start(i, start) })
    }
}

/// The tape: `w_finish_blocks`, then `w_finish_tail`.
///
/// # Safety
/// As `w_open`'s, the tail's room reserved.
pub unsafe fn w_finish(desc: *const u8) -> u32 {
    // SAFETY: the caller's.
    unsafe {
        let s = state(desc);
        if s.flags & G17 != 0 {
            return code(s.finish17());
        }
        code(s.finish_blocks().and_then(|()| s.finish_tail()))
    }
}

/// `finish`'s first half: the last node's slot, every block final.
///
/// # Safety
/// As `w_open`'s.
pub unsafe fn w_finish_blocks(desc: *const u8) -> u32 {
    // SAFETY: the caller's.
    unsafe {
        let s = state(desc);
        // Format 17's end is one op (`w_finish_tail`'s).
        if s.flags & G17 != 0 {
            return if s.bad != 0 { s.bad } else { 0 };
        }
        code(s.finish_blocks())
    }
}

/// `finish`'s second half: the tail and the header.
///
/// # Safety
/// As `w_finish`'s.
pub unsafe fn w_finish_tail(desc: *const u8) -> u32 {
    // SAFETY: the caller's.
    unsafe {
        let s = state(desc);
        code(if s.flags & G17 != 0 { s.finish17() } else { s.finish_tail() })
    }
}

/// The failure `code` at `node`, the first kept; returns `code`.
///
/// # Safety
/// As `w_open`'s.
/// Format 17's ops as C functions, in `rerail_clif::writer::OPS17`'s order: what the CLIF ops of a host's module call
/// where the state is format 17 (the `OPS17` part's start is this table). Each is the entry above, which sends 17 to
/// `g17`.
#[repr(C)]
pub struct Ops17 {
    open: unsafe extern "C" fn(*const u8, u32, u64) -> u32,
    close: unsafe extern "C" fn(*const u8, u64) -> u32,
    leaf: unsafe extern "C" fn(*const u8, u32, u64, u64) -> u32,
    commit: unsafe extern "C" fn(*const u8) -> u32,
    retag: unsafe extern "C" fn(*const u8, u32, u32) -> u32,
    set_start: unsafe extern "C" fn(*const u8, u32, u64) -> u32,
    finish: unsafe extern "C" fn(*const u8) -> u32,
    finish_blocks: unsafe extern "C" fn(*const u8) -> u32,
    finish_tail: unsafe extern "C" fn(*const u8) -> u32,
    fail: unsafe extern "C" fn(*const u8, u32, u32) -> u32,
}

pub static OPS17: Ops17 = {
    unsafe extern "C" fn open(d: *const u8, a: u32, b: u64) -> u32 {
        // SAFETY: the CLIF op's caller's.
        unsafe { w_open(d, a, b) }
    }
    unsafe extern "C" fn close(d: *const u8, a: u64) -> u32 {
        // SAFETY: as `open`'s.
        unsafe { w_close(d, a) }
    }
    unsafe extern "C" fn leaf(d: *const u8, a: u32, b: u64, c: u64) -> u32 {
        // SAFETY: as `open`'s.
        unsafe { w_leaf(d, a, b, c) }
    }
    unsafe extern "C" fn commit(d: *const u8) -> u32 {
        // SAFETY: as `open`'s.
        unsafe { w_commit(d) }
    }
    unsafe extern "C" fn retag(d: *const u8, a: u32, b: u32) -> u32 {
        // SAFETY: as `open`'s.
        unsafe { w_retag(d, a, b) }
    }
    unsafe extern "C" fn set_start(d: *const u8, a: u32, b: u64) -> u32 {
        // SAFETY: as `open`'s.
        unsafe { w_set_start(d, a, b) }
    }
    unsafe extern "C" fn finish(d: *const u8) -> u32 {
        // SAFETY: as `open`'s.
        unsafe { w_finish(d) }
    }
    unsafe extern "C" fn finish_blocks(d: *const u8) -> u32 {
        // SAFETY: as `open`'s.
        unsafe { w_finish_blocks(d) }
    }
    unsafe extern "C" fn finish_tail(d: *const u8) -> u32 {
        // SAFETY: as `open`'s.
        unsafe { w_finish_tail(d) }
    }
    unsafe extern "C" fn fail(d: *const u8, a: u32, b: u32) -> u32 {
        // SAFETY: as `open`'s.
        unsafe { w_fail(d, a, b) }
    }
    Ops17 { open, close, leaf, commit, retag, set_start, finish, finish_blocks, finish_tail, fail }
};

/// Whether format 17's finish makes every node's step and place again (a retag changed a closed node's namedness).
///
/// # Safety
/// As `w_open`'s.
pub unsafe fn w_again17(desc: *const u8) -> bool {
    // SAFETY: the caller's.
    unsafe { state(desc).places_again() }
}

/// The bytes format 17's finish (`w_finish_tail`) lays its tape in at most (`g17`'s `tail17`).
///
/// # Safety
/// As `w_open`'s.
pub unsafe fn w_tail17(desc: *const u8) -> u64 {
    // SAFETY: the caller's.
    unsafe { state(desc).tail17() }
}

/// Records a writer failure on `desc` and returns its status code.
///
/// # Safety
/// As `w_open`'s.
#[cold]
pub unsafe fn w_fail(desc: *const u8, failure: u32, node: u32) -> u32 {
    // SAFETY: the caller's.
    unsafe { code(state(desc).fail(failure, node)) }
}

/// Node `i`'s value `v` in array `a` (0 slots, 1 gaps, 2 lengths): its cell, or its side list's entry.
///
/// # Safety
/// As `w_open`'s; node `i`'s block made.
pub unsafe fn w_put(desc: *const u8, a: u32, i: u32, v: u64) -> u32 {
    // SAFETY: the caller's.
    unsafe { code(state(desc).put(a as usize, i, v)) }
}

/// Node `i`'s code byte, and its side-list entry for `number`.
///
/// # Safety
/// As `w_put`'s.
pub unsafe fn w_put_code(desc: *const u8, i: u32, number: u32) -> u32 {
    // SAFETY: the caller's.
    unsafe {
        let s = state(desc);
        let block = s.block(i / Z);
        s.put_code_at(i % Z, number, block);
    }
    0
}

/// Room for block `b`, a side area, its table entry.
///
/// # Safety
/// As `w_open`'s.
pub unsafe fn w_new_block(desc: *const u8, b: u32) -> u32 {
    // SAFETY: the caller's.
    unsafe { code(state(desc).new_block(b)) }
}

/// Block `b` made final, if it is.
///
/// # Safety
/// As `w_open`'s; block `b` made.
pub unsafe fn w_settle(desc: *const u8, b: u32) -> u32 {
    // SAFETY: the caller's.
    unsafe { code(state(desc).settle(b)) }
}

/// The `n` bytes at `src` as one LZ4 block at `dst`; its length.
///
/// # Safety
/// `desc` is a writer's state with the compressor's tables; `dst` has room for `lz4_bound(n)` bytes and 8 more,
/// and `src`'s 3 bytes before it and 8 after are readable.
pub unsafe fn w_lz4(desc: *const u8, src: u64, n: u64, dst: u64) -> u64 {
    // SAFETY: the caller's.
    unsafe { state(desc).lz4(src as usize, n, dst as usize) }
}
