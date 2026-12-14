//! A trace's shape as its blocks hold it, and the δ runs block (moved from `rerail_blocks::layer`).
//!
//! A δ runs block holds a run's `(row, diff)` pairs, column by column, then the diffs: the rows a layer is made from
//! (`consolidate`'s source). A writer claims a place, then writes its cells; the many-writer form, by atomic claims
//! through a write pin, is `rerail_blocks::layer::RunsW`, over this layout.

use crate::block::BODY_AT;
use crate::pod::{set_word, word, words};

/// The most columns a trace's relation has.
pub const MAX_COLS: usize = 16;
/// The most indexes a trace's shape asks for, beside its canonical order.
pub const MAX_IX: usize = 4;
/// The most columns an index's key has.
pub const MAX_KEY: usize = 8;
/// No block, no partition, no kill.
pub const NONE: u32 = u32::MAX;

/// A δ runs block's mark.
pub const RUNS_MAGIC: u32 = u32::from_le_bytes(*b"RUN0");

/// One index of a shape, as its blocks hold it.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndexW {
    pub kind: u32,
    pub ncols: u32,
    pub cols: [u8; MAX_KEY],
}

/// A shape as its blocks hold it.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeW {
    pub arity: u32,
    pub partition: u32,
    pub levels: u32,
    pub encoding: u32,
    pub placement: u32,
    pub retention: u32,
    pub nidx: u32,
    pub pad: u32,
    /// 1 where the column is 64 bits wide.
    pub types: [u8; MAX_COLS],
    pub order: [u8; MAX_COLS],
    pub indexes: [IndexW; MAX_IX],
}

crate::pod_struct!(IndexW { kind, ncols, cols });
crate::pod_struct!(ShapeW { arity, partition, levels, encoding, placement, retention, nidx, pad, types, order, indexes });

impl ShapeW {
    /// Its words as a block holds them (native order): what a kernel's source writes for a shape its signature fixes
    /// (`ukl::header_kernels`).
    pub fn as_words(&self) -> &[u32] {
        const { assert!(size_of::<ShapeW>().is_multiple_of(4) && align_of::<ShapeW>() >= 4) };
        // SAFETY: `repr(C)` words and bytes with no padding (`Pod`), aligned to 4, a whole number of words.
        unsafe { core::slice::from_raw_parts((self as *const ShapeW).cast::<u32>(), size_of::<ShapeW>() / 4) }
    }

    pub fn arity(&self) -> usize {
        self.arity as usize
    }

    pub fn width(&self, c: usize) -> usize {
        if self.types[c] == 1 { 8 } else { 4 }
    }

    pub fn partition(&self) -> Option<usize> {
        (self.partition != NONE).then_some(self.partition as usize)
    }

    pub fn order(&self) -> &[u8] {
        &self.order[..self.arity()]
    }

    /// A recursive relation's level column (0364): its last.
    pub fn level_col(&self) -> Option<usize> {
        (self.levels != 0).then(|| self.arity() - 1)
    }

    /// The columns that name a row apart from its level: the canonical order less a level column.
    pub fn key_order(&self) -> &[u8] {
        &self.order()[..self.arity() - usize::from(self.levels != 0)]
    }

    /// Index `i`'s key (`i < nidx`).
    pub fn index_key(&self, i: usize) -> &[u8] {
        &self.indexes[i].cols[..self.indexes[i].ncols as usize]
    }

    /// Index `i`'s kind bits (`IX_*`).
    pub fn index_kind(&self, i: usize) -> u32 {
        self.indexes[i].kind
    }
}

/// `n` rounded up to a multiple of `to`.
pub fn round_up(n: usize, to: usize) -> usize {
    n.div_ceil(to) * to
}

/// Reads column cell `i` of a column of `width` bytes at `at`.
#[inline]
pub fn cell(bytes: &[u8], at: usize, width: usize, i: usize) -> i64 {
    if width == 8 { word::<i64>(bytes, at + 8 * i) } else { i64::from(word::<i32>(bytes, at + 4 * i)) }
}

/// A δ runs block's header, at `BODY_AT`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunsHead {
    /// The body's bytes (`gens::body_len`).
    pub len: u64,
    pub magic: u32,
    pub cap: u32,
    /// Claims made: a writer's place is its claim, when below `cap`.
    pub claimed: u32,
    /// Claims past `cap`: the size a rerun needs, beyond it.
    pub needed: u32,
    pub shape: ShapeW,
    pub col_at: [u64; MAX_COLS],
    pub diff_at: u64,
    /// Its value index (AD-004: a delta read in place): each place's slot (`slot_at`), and per slot its key, the first
    /// place of its value plus one (0: empty), and its net, the diffs of its value's places summed (`keys_at`,
    /// `nets_at`), `mask + 1` slots each. Written as each pair is written (`runs_set_in`, `RunsW::push`, the UKL's
    /// `runs_diff`), over a block made zero.
    pub slot_at: u64,
    pub keys_at: u64,
    pub nets_at: u64,
    pub mask: u32,
    /// Its pairs' row digests, each with its diff's sign, summed mod 2^64 (the state digest's move): two words, a
    /// 32-bit atomic add each, the low one's carry added into the high one.
    pub digest_lo: u32,
    pub digest_hi: u32,
    /// Its values whose net is not 0: the rows its pairs change (AD-004, the step's answer). A writer whose diff moves
    /// a net from 0 adds one, to 0 takes one away, by the old net its own add returned.
    pub changed: u32,
    /// Its key index (AD-004: a probe of a delta reads its key's values, not its pairs), on each key column
    /// (`key_cols`: those a layer's probe answers by an index), 0 on any other: where the column's bucket heads lie
    /// (`mask + 1`, each its last value's first place plus one, 0 empty, by the key's `key_slot`), then each place's
    /// next in its bucket (`key_next_at`). A value is linked once, by the writer whose place its slot took first
    /// (`runs_set_in`, `RunsW::index`, the UKL's `runs_index`): an exchange of the bucket's head.
    pub kix_at: [u64; MAX_COLS],
    /// Its added rows' bounds, column by column (`bounds`: the planner's, as a layer's stats give them), each value as
    /// its order's words (`bound_words`): `[lo_min, lo_max, hi_min, hi_max]`, each kept by a 32-bit atomic min or max
    /// as each pair of positive diff is written (`note_bounds`). A 32-bit column's are exact; a 64-bit column's high
    /// words are, and its low words' are of all its values (bounds still, exact where they share a high word).
    pub bounds: [[u32; 4]; MAX_COLS],
    /// Its places indexed, from the first: where groups of a dispatch do not share plain data (WebGPU, OpenCL C 1.2's
    /// devices: `<ukl/msg.h>`'s `UKL_SHARE` 0), a pair's writer cannot read another's cells in its launch, so its
    /// value is indexed in a launch after (the UKL's `<op>_index` phase: places `indexed..` of the claims). A host's
    /// writer indexes each place it writes, and moves this past it. `index_from`: where the index phase's places
    /// start, which its count kernel sets for its lanes.
    pub indexed: u32,
    pub index_from: u32,
}

crate::pod_struct!(RunsHead { len, magic, cap, claimed, needed, shape, col_at, diff_at, slot_at, keys_at, nets_at, mask, digest_lo, digest_hi, changed, kix_at, bounds, indexed, index_from });

/// Where the header's claim count and its count past the capacity lie: the words many writers add to at once.
pub const CLAIMED_AT: usize = BODY_AT + 16;
pub const NEEDED_AT: usize = BODY_AT + 20;
/// Where its mark lies: where a layer's does (`LayerHead::magic`), so a chain's member says which it is.
pub const RUNS_MAGIC_AT: usize = BODY_AT + 8;
const _: () = assert!(RUNS_MAGIC_AT == BODY_AT + core::mem::offset_of!(RunsHead, magic));
const _: () = assert!(RUNS_MAGIC_AT == BODY_AT + core::mem::offset_of!(crate::layer::LayerHead, magic));
const _: () = assert!(CLAIMED_AT == BODY_AT + core::mem::offset_of!(RunsHead, claimed));
const _: () = assert!(NEEDED_AT == BODY_AT + core::mem::offset_of!(RunsHead, needed));
/// Where the digest's two words lie: the words many writers add to at once.
pub const DIGEST_LO_AT: usize = BODY_AT + core::mem::offset_of!(RunsHead, digest_lo);
pub const DIGEST_HI_AT: usize = BODY_AT + core::mem::offset_of!(RunsHead, digest_hi);
/// Where its count of values changed lies: the word many writers add to at once.
pub const CHANGED_AT: usize = BODY_AT + core::mem::offset_of!(RunsHead, changed);
/// Where `RunsHead::indexed` lies: a host's writers move it past each place they index.
pub const INDEXED_AT: usize = BODY_AT + core::mem::offset_of!(RunsHead, indexed);
const _: () = assert!(core::mem::offset_of!(RunsHead, kix_at) == core::mem::offset_of!(RunsHead, changed) + 4);

/// Where its bounds lie: the words many writers take the min or max into at once.
pub const BOUNDS_AT: usize = BODY_AT + core::mem::offset_of!(RunsHead, bounds);

/// Value `v` of a column `width` bytes wide as its order's words, `(lo, hi)`: unsigned, compared as the values are (a
/// 32-bit value's in `lo`).
pub fn bound_words(v: i64, width: usize) -> (u32, u32) {
    if width == 8 {
        let k = (v as u64) ^ (1 << 63);
        (k as u32, (k >> 32) as u32)
    } else {
        ((v as i32 as u32) ^ 0x8000_0000, 0)
    }
}

/// The bounds `[lo_min, lo_max, hi_min, hi_max]` keep, as values: `None` when no row was added.
pub fn bounds_of(w: [u32; 4], width: usize) -> Option<(i64, i64)> {
    if w[0] > w[1] {
        return None;
    }
    Some(if width == 8 {
        let v = |lo: u32, hi: u32| ((u64::from(hi) << 32 | u64::from(lo)) ^ (1 << 63)) as i64;
        (v(w[0], w[2]), v(w[1], w[3]))
    } else {
        let v = |lo: u32| i64::from((lo ^ 0x8000_0000) as i32);
        (v(w[0]), v(w[1]))
    })
}

/// The empty bounds a runs block begins with: every min the most, every max the least.
pub const NO_BOUNDS: [u32; 4] = [u32::MAX, 0, u32::MAX, 0];

/// The columns a runs block of `shape` indexes by key (its `kix_at`): those a layer's probe answers by an index, the
/// canonical order's first and each declared index's first.
pub fn key_cols(shape: &ShapeW) -> [bool; MAX_COLS] {
    let mut k = [false; MAX_COLS];
    let a = shape.arity();
    let mut mark = |c: usize| {
        if c < a {
            k[c] = true;
        }
    };
    if a > 0 {
        mark(shape.order[0] as usize);
    }
    for ix in &shape.indexes[..(shape.nidx as usize).min(MAX_IX)] {
        if ix.ncols > 0 {
            mark(ix.cols[0] as usize);
        }
    }
    k
}

/// A key `v`'s bucket in a key index of `mask + 1` buckets: the high word of a Fibonacci hash.
pub fn key_slot(v: i64, mask: u32) -> usize {
    (((v as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32) as u32 & mask) as usize
}

/// Where a key index at `kix` (its buckets, `mask + 1`) keeps each place's next.
pub fn key_next_at(kix: u64, mask: u32) -> u64 {
    round_up(kix as usize + 4 * (mask as usize + 1), 64) as u64
}

/// The change a writer's diff `diff` makes to a runs block's count of values changed, its value's net `was` before
/// it: one more when the net leaves 0, one less when it comes back.
pub fn changed_by(was: i32, diff: i32) -> i32 {
    i32::from(was == 0 && diff != 0) - i32::from(was != 0 && was + diff == 0)
}

/// The slots of a runs block of `cap` places' value index: at least twice its places, a power of two.
pub fn runs_slots(cap: usize) -> usize {
    (2 * cap).next_power_of_two().max(16)
}

/// The body bytes a runs block of `cap` rows of `shape` takes.
pub fn runs_bytes(shape: &ShapeW, cap: usize) -> usize {
    runs_layout(shape, cap).len
}

/// Where a runs block's arrays lie, from its block's start, and its body's bytes.
struct RunsLayout {
    col_at: [u64; MAX_COLS],
    diff_at: u64,
    slot_at: u64,
    keys_at: u64,
    nets_at: u64,
    mask: u32,
    kix_at: [u64; MAX_COLS],
    len: usize,
}

/// Its columns, then its diffs, its places' slots, its index's keys and nets, each at 64 bytes (the UKL's
/// `delta_begin_runs`).
fn runs_layout(shape: &ShapeW, cap: usize) -> RunsLayout {
    let mut at = round_up(BODY_AT + size_of::<RunsHead>(), 64);
    let mut col_at = [0u64; MAX_COLS];
    for (c, slot) in col_at.iter_mut().enumerate().take(shape.arity()) {
        *slot = at as u64;
        at = round_up(at + shape.width(c) * cap, 64);
    }
    let diff_at = at as u64;
    at = round_up(at + 4 * cap, 64);
    let slot_at = at as u64;
    at = round_up(at + 4 * cap, 64);
    let slots = runs_slots(cap);
    let keys_at = at as u64;
    at = round_up(at + 4 * slots, 64);
    let nets_at = at as u64;
    at = round_up(at + 4 * slots, 64);
    // Its key index, column by column: the buckets, then each place's next.
    let mut kix_at = [0u64; MAX_COLS];
    for (c, k) in key_cols(shape).into_iter().enumerate() {
        if k {
            kix_at[c] = at as u64;
            at = round_up(round_up(at + 4 * slots, 64) + 4 * cap, 64);
        }
    }
    RunsLayout { col_at, diff_at, slot_at, keys_at, nets_at, mask: (slots - 1) as u32, kix_at, len: at - BODY_AT }
}

/// The rows of `shape` a runs block of `len` bytes (the whole block's, as its descriptor gives them) holds: the most
/// whose arrays, each at 64 bytes, fit (a binary search: the bytes grow with the rows). What its first writer begins
/// it with (AD-003 A4: the host reserves the block, and its room is the block's), and what its maker notes of it. The
/// UKL's `delta_runs_cap`.
pub fn runs_cap(shape: &ShapeW, len: usize) -> usize {
    let fits = |cap: usize| BODY_AT + runs_bytes(shape, cap) <= len;
    let (mut lo, mut hi) = (0usize, len);
    while lo < hi {
        let m = lo + (hi - lo).div_ceil(2);
        if fits(m) { lo = m } else { hi = m - 1 }
    }
    lo
}

/// A runs block begun in its block's bytes `bytes` (AD-003 A4: by its first writer): empty, rows of `shape`, as many
/// as the block holds (`runs_cap`).
pub fn begin_runs(bytes: &mut [u8], shape: &ShapeW) {
    init_runs(bytes, shape, runs_cap(shape, bytes.len()));
}

/// A begun runs block's index (its slots' keys and nets, each key column's buckets and nexts: from `keys_at` to its
/// body's end), which its writers read before they write: the bytes a first writer clears where the block's memory may
/// hold earlier ones (`Block::holds_earlier`; the UKL's `<name>_clear` phase, `delta_runs_index_words`).
pub fn runs_index(bytes: &[u8]) -> core::ops::Range<usize> {
    let h: RunsHead = word(bytes, BODY_AT);
    assert_eq!(h.magic, RUNS_MAGIC, "a begun runs block");
    h.keys_at as usize..BODY_AT + h.len as usize
}

/// Clears a begun runs block's index (`runs_index`): its first writer's, where its memory may hold earlier bytes.
pub fn clear_runs_index(bytes: &mut [u8]) {
    let r = runs_index(bytes);
    bytes[r].fill(0);
}

/// Lays an empty runs block out in a write pin's bytes: `cap` rows of `shape`.
pub fn init_runs(bytes: &mut [u8], shape: &ShapeW, cap: usize) {
    let l = runs_layout(shape, cap);
    let h = RunsHead {
        len: l.len as u64,
        magic: RUNS_MAGIC,
        cap: cap as u32,
        claimed: 0,
        needed: 0,
        shape: *shape,
        col_at: l.col_at,
        diff_at: l.diff_at,
        slot_at: l.slot_at,
        keys_at: l.keys_at,
        nets_at: l.nets_at,
        mask: l.mask,
        digest_lo: 0,
        digest_hi: 0,
        changed: 0,
        kix_at: l.kix_at,
        bounds: [NO_BOUNDS; MAX_COLS],
        indexed: 0,
        index_from: 0,
    };
    set_word(bytes, BODY_AT, h);
}

/// A pair's move of the state digest: its row's digest, negated for a negative diff (mod 2^64).
pub fn pair_digest(row_digest: u64, diff: i32) -> u64 {
    row_digest.wrapping_mul(diff as i64 as u64)
}

/// The slot of the value of row `row` (its digest `d`) in a runs block's index: the slot whose key's place holds it,
/// or the empty slot it would take. `key(s)` reads slot `s`'s key, `same(p)` whether place `p` holds the row.
pub fn index_probe(mask: u32, d: u64, key: impl Fn(usize) -> u32, same: impl Fn(u32) -> bool) -> (usize, Option<u32>) {
    let mask = mask as usize;
    let mut s = (d as usize) & mask;
    let limit = if crate::TRUST_MAPPED { usize::MAX } else { mask.saturating_add(1) };
    for _ in 0..limit {
        match key(s) {
            0 => return (s, None),
            k if same(k - 1) => return (s, Some(k - 1)),
            _ => s = (s + 1) & mask,
        }
    }
    (s, None)
}

/// Claims `n` places at once in the runs block `bytes` (an emit's scan, its one writer): the first, or `None` when
/// they do not all fit, the claims past the capacity counted as needed (the driver runs again at the size needed).
pub fn runs_claim_in(bytes: &mut [u8], n: u32) -> Option<u32> {
    let h: RunsHead = word(bytes, BODY_AT);
    assert_eq!(h.magic, RUNS_MAGIC, "a runs block");
    let (old, new) = (h.claimed, h.claimed + n);
    set_word::<u32>(bytes, CLAIMED_AT, new);
    if new > h.cap {
        set_word::<u32>(bytes, NEEDED_AT, h.needed + new - old.max(h.cap));
        return None;
    }
    Some(old)
}

/// Writes `row` with `diff` at place `i` of the runs block `bytes`, a place claimed (`runs_claim_in`): an emit's place.
pub fn runs_set_in(bytes: &mut [u8], i: u32, row: &[i64], diff: i32) {
    let h: RunsHead = word(bytes, BODY_AT);
    let s = &h.shape;
    assert!(i < h.cap && row.len() == s.arity(), "a claimed place, a row of the trace's arity");
    for (c, &v) in row.iter().enumerate() {
        let at = h.col_at[c] as usize;
        if s.width(c) == 8 {
            set_word::<i64>(bytes, at + 8 * i as usize, v);
        } else {
            let v = i32::try_from(v).unwrap_or_else(|_| panic!("column {c} holds 32 bits: {v}"));
            set_word::<i32>(bytes, at + 4 * i as usize, v);
        }
    }
    set_word::<i32>(bytes, h.diff_at as usize + 4 * i as usize, diff);
    // Its value indexed (AD-004): its slot, taken when its value has none, its diff into the slot's net, its digest's
    // move into the block's.
    let d = crate::hash::row_digest(row.iter().copied());
    let (s, first) = {
        let r = Runs::new(bytes);
        index_probe(h.mask, d, |s| r.key(s), |p| (0..row.len()).all(|c| r.get(p as usize, c) == row[c]))
    };
    if first.is_none() {
        set_word::<u32>(bytes, h.keys_at as usize + 4 * s, i + 1);
        // The value's first place, linked into its key's bucket on each key column.
        for (c, &kix) in h.kix_at.iter().enumerate().take(row.len()) {
            if kix != 0 {
                let b = kix as usize + 4 * key_slot(row[c], h.mask);
                let old = word::<u32>(bytes, b);
                set_word::<u32>(bytes, b, i + 1);
                set_word::<u32>(bytes, key_next_at(kix, h.mask) as usize + 4 * i as usize, old);
            }
        }
    }
    set_word::<u32>(bytes, h.slot_at as usize + 4 * i as usize, s as u32);
    set_word::<u32>(bytes, INDEXED_AT, word::<u32>(bytes, INDEXED_AT).max(i + 1));
    // Its row's bounds, a row added.
    if diff > 0 {
        for (c, &v) in row.iter().enumerate() {
            let (lo, hi) = bound_words(v, h.shape.width(c));
            let at = BOUNDS_AT + 16 * c;
            let w: [u32; 4] = core::array::from_fn(|j| word::<u32>(bytes, at + 4 * j));
            let n = [w[0].min(lo), w[1].max(lo), w[2].min(hi), w[3].max(hi)];
            (0..4).for_each(|j| set_word::<u32>(bytes, at + 4 * j, n[j]));
        }
    }
    let net = h.nets_at as usize + 4 * s;
    let was = word::<i32>(bytes, net);
    set_word::<i32>(bytes, net, was + diff);
    set_word::<u32>(bytes, CHANGED_AT, word::<u32>(bytes, CHANGED_AT).wrapping_add(changed_by(was, diff) as u32));
    let g = (u64::from(word::<u32>(bytes, DIGEST_HI_AT)) << 32 | u64::from(word::<u32>(bytes, DIGEST_LO_AT))).wrapping_add(pair_digest(d, diff));
    set_word::<u32>(bytes, DIGEST_LO_AT, g as u32);
    set_word::<u32>(bytes, DIGEST_HI_AT, (g >> 32) as u32);
}

/// A δ runs block, read in place.
#[derive(Clone, Copy)]
pub struct Runs<'a> {
    bytes: &'a [u8],
    /// Its header, read where it lies in the block.
    pub head: &'a RunsHead,
}

impl<'a> Runs<'a> {
    /// Checks that a `RunsHead`'s geometry (arity, power-of-two mask, array offsets and capacities)
    /// fits within `bytes.len()` without overflow.
    fn head_fits(bytes: &[u8], h: &RunsHead) -> bool {
        let len = bytes.len();
        let a = h.shape.arity();
        if a > MAX_COLS {
            return false;
        }
        let Some(slots) = (h.mask as usize).checked_add(1) else {
            return false;
        };
        if !slots.is_power_of_two() {
            return false;
        }
        let cap = h.cap as usize;
        let fits_span = |at: u64, count: usize, elem: usize| -> bool {
            let Ok(at) = usize::try_from(at) else { return false };
            if !at.is_multiple_of(elem) {
                return false;
            }
            count.checked_mul(elem).and_then(|n| at.checked_add(n)).is_some_and(|e| e <= len)
        };
        if !usize::try_from(h.len).ok().and_then(|l| BODY_AT.checked_add(l)).is_some_and(|e| e <= len) {
            return false;
        }
        for c in 0..a {
            let w = h.shape.width(c);
            if w != 4 && w != 8 {
                return false;
            }
            if !fits_span(h.col_at[c], cap, w) {
                return false;
            }
        }
        if !fits_span(h.diff_at, cap, 4)
            || !fits_span(h.slot_at, cap, 4)
            || !fits_span(h.keys_at, slots, 4)
            || !fits_span(h.nets_at, slots, 4)
        {
            return false;
        }
        for c in 0..a {
            let kix = h.kix_at[c];
            if kix != 0 {
                if !fits_span(kix, slots, 4) {
                    return false;
                }
                let Some(next_at) = usize::try_from(kix)
                    .ok()
                    .and_then(|k| slots.checked_mul(4).and_then(|n| k.checked_add(n)))
                    .and_then(|e| e.checked_next_multiple_of(64))
                else {
                    return false;
                };
                if !fits_span(next_at as u64, cap, 4) {
                    return false;
                }
            }
        }
        true
    }

    /// The runs block `bytes`, begun by its first writer (AD-003 A4): a block nothing has begun is not one, and is
    /// never read (its maker knows: `Directory::begun`).
    pub fn new(bytes: &'a [u8]) -> Runs<'a> {
        let head: &'a RunsHead = &words(bytes, BODY_AT, 1)[0];
        assert_eq!(head.magic, RUNS_MAGIC, "a runs block, begun by its first writer");
        if !crate::TRUST_MAPPED {
            assert!(Self::head_fits(bytes, head), "a runs block's header regions do not fit its bytes");
        }
        Runs { bytes, head }
    }

    /// The runs block `bytes`, when it is one (its mark where a layer's is: AD-004, a chain's member is either).
    pub fn of(bytes: &'a [u8]) -> Option<Runs<'a>> {
        if bytes.len() < BODY_AT + size_of::<RunsHead>()
            || !(bytes.as_ptr() as usize).is_multiple_of(align_of::<RunsHead>())
            || word::<u32>(bytes, RUNS_MAGIC_AT) != RUNS_MAGIC
        {
            return None;
        }
        let head: &'a RunsHead = &words(bytes, BODY_AT, 1)[0];
        if !crate::TRUST_MAPPED && !Self::head_fits(bytes, head) {
            return None;
        }
        Some(Runs { bytes, head })
    }

    /// Its block's bytes.
    pub fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    /// Its rows: the claims within its capacity.
    pub fn len(&self) -> usize {
        self.head.claimed.min(self.head.cap) as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The claims past its capacity.
    pub fn needed(&self) -> usize {
        self.head.needed as usize
    }

    #[inline]
    fn word_checked<T: crate::pod::Pod + Copy>(&self, base: u64, index: usize) -> Option<T> {
        let base = usize::try_from(base).ok()?;
        let off = index.checked_mul(size_of::<T>())?;
        let at = base.checked_add(off)?;
        let end = at.checked_add(size_of::<T>())?;
        if end > self.bytes.len() || !(self.bytes.as_ptr() as usize + at).is_multiple_of(align_of::<T>()) {
            return None;
        }
        Some(word::<T>(self.bytes, at))
    }

    pub fn get(&self, i: usize, c: usize) -> i64 {
        if !crate::TRUST_MAPPED {
            if c >= self.head.shape.arity().min(MAX_COLS) {
                return 0;
            }
            let w = self.head.shape.width(c);
            return if w == 8 {
                self.word_checked::<i64>(self.head.col_at[c], i).unwrap_or(0)
            } else {
                i64::from(self.word_checked::<i32>(self.head.col_at[c], i).unwrap_or(0))
            };
        }
        cell(self.bytes, self.head.col_at[c] as usize, self.head.shape.width(c), i)
    }

    pub fn diff(&self, i: usize) -> i32 {
        if !crate::TRUST_MAPPED {
            return self.word_checked::<i32>(self.head.diff_at, i).unwrap_or(0);
        }
        word::<i32>(self.bytes, self.head.diff_at as usize + 4 * i)
    }

    /// Slot `s`'s key: its value's first place plus one, 0 when empty.
    pub fn key(&self, s: usize) -> u32 {
        if !crate::TRUST_MAPPED {
            return self.word_checked::<u32>(self.head.keys_at, s).unwrap_or(0);
        }
        word::<u32>(self.bytes, self.head.keys_at as usize + 4 * s)
    }

    /// Place `i`'s slot in the value index.
    pub fn slot(&self, i: usize) -> usize {
        if !crate::TRUST_MAPPED {
            return self.word_checked::<u32>(self.head.slot_at, i).unwrap_or(0) as usize;
        }
        word::<u32>(self.bytes, self.head.slot_at as usize + 4 * i) as usize
    }

    /// Slot `s`'s net: the diffs of its value's places summed.
    pub fn net_at(&self, s: usize) -> i32 {
        if !crate::TRUST_MAPPED {
            return self.word_checked::<i32>(self.head.nets_at, s).unwrap_or(0);
        }
        word::<i32>(self.bytes, self.head.nets_at as usize + 4 * s)
    }

    /// Whether place `i` is its value's first, the place that stands for the value (its id is the value's in the
    /// delta's state).
    pub fn first(&self, i: usize) -> bool {
        self.key(self.slot(i)) == i as u32 + 1
    }

    /// Place `i`'s value's net.
    pub fn net(&self, i: usize) -> i32 {
        self.net_at(self.slot(i))
    }

    /// The net of the value `get(c)` gives (its digest `d`): 0 when no place holds it.
    pub fn net_of(&self, d: u64, get: impl Fn(usize) -> i64) -> i32 {
        let a = self.head.shape.arity().min(MAX_COLS);
        match index_probe(self.head.mask, d, |s| self.key(s), |p| (0..a).all(|c| self.get(p as usize, c) == get(c))) {
            (s, Some(_)) => self.net_at(s),
            (_, None) => 0,
        }
    }

    /// The first place of the last value linked in key `v`'s bucket on column `c` plus one (0: none), when it indexes
    /// `c` by key (`kix_at`): the head of a walk by `key_next`, each a value's first place, of `v` or another key of
    /// its bucket.
    /// Whether it keeps a key index on column `c` (`key_first` finds a key's places by it).
    pub fn keyed(&self, c: usize) -> bool {
        self.head.kix_at.get(c).is_some_and(|&k| k != 0)
    }

    pub fn key_first(&self, c: usize, v: i64) -> Option<u32> {
        let kix = *self.head.kix_at.get(c)?;
        if kix == 0 {
            return None;
        }
        let s = key_slot(v, self.head.mask);
        if !crate::TRUST_MAPPED {
            return Some(self.word_checked::<u32>(kix, s).unwrap_or(0));
        }
        Some(word::<u32>(self.bytes, kix as usize + 4 * s))
    }

    /// The place after place `i` in its bucket on column `c` plus one (0: none).
    pub fn key_next(&self, c: usize, i: u32) -> u32 {
        if !crate::TRUST_MAPPED {
            let Some(&kix) = self.head.kix_at.get(c) else {
                return 0;
            };
            if kix == 0 {
                return 0;
            }
            let Some(next_base) = (self.head.mask as u64)
                .checked_add(1)
                .and_then(|s| s.checked_mul(4))
                .and_then(|n| kix.checked_add(n))
                .and_then(|e| e.checked_next_multiple_of(64))
            else {
                return 0;
            };
            return self.word_checked::<u32>(next_base, i as usize).unwrap_or(0);
        }
        word::<u32>(self.bytes, key_next_at(self.head.kix_at[c], self.head.mask) as usize + 4 * i as usize)
    }

    /// Its added rows' bounds on column `c` (`RunsHead::bounds`): `None` when it added none.
    pub fn bounds(&self, c: usize) -> Option<(i64, i64)> {
        if !crate::TRUST_MAPPED && c >= MAX_COLS {
            return None;
        }
        let at = BOUNDS_AT + 16 * c;
        if !crate::TRUST_MAPPED && at + 16 > self.bytes.len() {
            return None;
        }
        bounds_of(core::array::from_fn(|j| word::<u32>(self.bytes, at + 4 * j)), self.head.shape.width(c))
    }

    /// Its pairs' move of the state digest.
    pub fn digest(&self) -> u64 {
        u64::from(word::<u32>(self.bytes, DIGEST_HI_AT)) << 32 | u64::from(word::<u32>(self.bytes, DIGEST_LO_AT))
    }
}
