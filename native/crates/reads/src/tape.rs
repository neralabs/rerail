//! The tape's reads in Rust, written directly (decision 0534): what this crate's readers (`F16`, `F16Z`,
//! `StoredPresence`) read a node with. The reads in CLIF (`rerail_clif::reads`, decision 0310) are the JIT's and
//! the kernels'; these read the same bytes the same way, and a test holds every read of every node equal to the
//! JIT's (`f16::tests::the_rust_reads_are_the_jits`).
//!
//! A read takes the bytes the view's offsets count from, the view, and a document-local node. Every load is a
//! slice's: a load past the bytes is a corrupt tape, and panics. Every value read is held where a reader's next
//! step needs it held (decision 0463): a size is at least 1, a span lies in the source, a parent's step moves back.

/// The view every read takes: where the tape's parts lie in its bytes (`crate::view`, decision 0310).
pub use crate::view::TapeView;

/// No node.
pub const NONE: u32 = u32::MAX;

#[cold]
#[inline(never)]
fn past() -> ! {
    panic!("a read past the tape's bytes: a corrupt tape")
}

/// The `N` bytes at `base + at`.
#[inline(always)]
fn bytes<const N: usize>(t: &[u8], base: u32, at: u32) -> [u8; N] {
    let from = base as usize + at as usize;
    match t.get(from..from + N) {
        Some(b) => b.try_into().unwrap_or_else(|_| past()),
        None => past(),
    }
}

#[inline(always)]
fn u8_at(t: &[u8], base: u32, at: u32) -> u32 {
    u32::from(bytes::<1>(t, base, at)[0])
}

#[inline(always)]
fn u16_at(t: &[u8], base: u32, at: u32) -> u32 {
    u32::from(u16::from_le_bytes(bytes(t, base, at)))
}

#[inline(always)]
fn u32_at(t: &[u8], base: u32, at: u32) -> u32 {
    u32::from_le_bytes(bytes(t, base, at))
}

/// Eight bytes, little-endian: format 16's arrays have 8 bytes of room past their last value.
#[inline(always)]
fn word_at(t: &[u8], base: u32, at: u32) -> u64 {
    u64::from_le_bytes(bytes(t, base, at))
}

/// The low `w` bytes' mask (all ones at 8 or more).
#[inline(always)]
fn mask(w: u32) -> u64 {
    if w >= 8 { u64::MAX } else { (1u64 << (w * 8)) - 1 }
}

/// The width at nibble `k` of the view's widths.
#[inline(always)]
fn width(v: &TapeView, k: u32) -> u32 {
    (v.widths >> (4 * k)) & 15
}

/// The reads of a format 16 tape.
pub mod f16 {
    use super::{NONE, TapeView, mask, u8_at, u16_at, u32_at, width, word_at};
    use crate::view::{F16_BLOCK as BLOCK, F16_K as K, F16_PART as PART, F16_SUB as SUB};

    /// Column `r` (0 codes, 1 slots, 2 gaps, 3 lengths, 4 checkpoints) of block `b`: blocks are `PART` nodes at the
    /// view's stride, each its columns end to end at its rows (the last block's are fewer), column `r` at `rows *
    /// columns[r]` (decision 0434).
    #[inline(always)]
    fn column(v: &TapeView, r: usize, b: u32) -> u32 {
        let base64 = u64::from(b) * u64::from(v.stride) + u64::from(v.columns[0]);
        if r == 0 {
            return base64.min(u64::from(u32::MAX)) as u32;
        }
        let rows = v.nodes.saturating_sub(b.saturating_mul(PART)).min(PART);
        let at64 = base64 + u64::from(rows) * u64::from(v.columns[r]);
        at64.min(u64::from(u32::MAX)) as u32
    }

    /// Value `i` of array `a` (0 slots, 1 gaps, 2 lengths): one word's load, or (all ones) its side list's.
    #[inline(always)]
    fn get(t: &[u8], v: &TapeView, a: u32, i: u32) -> u64 {
        let w = width(v, a);
        let array = column(v, 1 + a as usize, i / PART);
        let m = mask(w);
        let value = word_at(t, array, (i % PART).wrapping_mul(w)) & m;
        if value == m { side(t, v, a as usize + 1, i) } else { value }
    }

    /// Node `i`'s value in side list `k` (0 codes' low parts, 1 slots, 2 gaps, 3 lengths), the node listed: its
    /// part, its block's run of offsets, a search of them for its low byte. Every offset is held to the part's end
    /// (decision 0463).
    #[cold]
    #[inline(never)]
    fn side(t: &[u8], v: &TapeView, k: usize, i: u32) -> u64 {
        let (list, parts) = (v.side[k], v.parts[k]);
        let p = i / PART;
        let mut start = u32_at(t, parts, p * 4);
        let mut limit = u32_at(t, parts, p * 4 + 4);
        if !crate::TRUST_MAPPED {
            let tlen = t.len();
            if (list as usize).saturating_add(8) > tlen {
                return 0;
            }
            let max_lim = (tlen - list as usize - 8).min(u32::MAX as usize) as u32;
            limit = limit.min(max_lim);
            start = start.min(limit);
        }
        let blocks = (u64::from(v.nodes) + u64::from(BLOCK - 1)) / u64::from(BLOCK);
        let nsub = u64::from(SUB).min(blocks.saturating_sub(u64::from(p) * u64::from(SUB))) as u32;
        if nsub == 0 {
            return 0;
        }
        let limit64 = u64::from(limit);
        let start64 = u64::from(start);
        let j = (i / BLOCK) % SUB;
        let mut lo = if j == 0 { 0 } else { u16_at(t, list, (start64 + u64::from(j - 1) * 2).min(limit64) as u32) };
        let hi = u16_at(t, list, (start64 + u64::from(j) * 2).min(limit64) as u32);
        let offsets64 = start64 + u64::from(nsub) * 2;
        let low = i % BLOCK;
        // The first offset at or past the node's low byte: in the ascending run, the count of its offsets below it, 8
        // a word, each byte compared unsigned within the word (its low 7 bits by a subtraction that borrows from no
        // other byte, its high bit apart), the bytes past the run's end masked off. No load waits on another.
        let (h, l8) = (0x8080_8080_8080_8080u64, u64::from(low) * 0x0101_0101_0101_0101);
        let mut found = lo;
        let mut q = lo;
        while q < hi {
            let x = word_at(t, list, (offsets64 + u64::from(q)).min(limit64) as u32);
            let d = (x | h).wrapping_sub(l8 & !h);
            let lt = h & ((!x & l8) | (!(x ^ l8) & !d));
            let left = hi - q;
            found += if left >= 8 { lt } else { lt & ((1u64 << (8 * left)) - 1) }.count_ones();
            q += 8;
        }
        lo = found;
        // The list's values follow the part's offsets.
        let vw = (v.widths >> (16 + 4 * k)) & 15;
        let count = u16_at(t, list, (start64 + u64::from(nsub - 1) * 2).min(limit64) as u32);
        let at = (offsets64 + u64::from(count) + u64::from(lo) * u64::from(vw)).min(limit64) as u32;
        word_at(t, list, at) & mask(vw)
    }

    /// Checkpoint `c`: the start of node `c * K`, in the checkpoints of its block.
    #[inline(always)]
    fn checkpoint(t: &[u8], v: &TapeView, c: u32) -> u64 {
        let cw = width(v, 3);
        let at = column(v, 4, c / (PART / K));
        word_at(t, at, (c % (PART / K)).wrapping_mul(cw)) & mask(cw)
    }

    /// The node's slot: an inner node's subtree size, shifted up by one; a leaf's step back to its previous sibling
    /// or (bit 1) its parent, shifted up by two, with bit 0 set.
    #[inline(always)]
    pub fn slot(t: &[u8], v: &TapeView, i: u32) -> u64 {
        get(t, v, 0, i)
    }

    /// The node's subtree's size: at least 1, whatever the slot holds, so every hop by sizes moves on (0463).
    #[inline(always)]
    pub fn size(t: &[u8], v: &TapeView, i: u32) -> u32 {
        let s = get(t, v, 0, i);
        if s & 1 != 0 { 1 } else { ((s >> 1) as u32).max(1) }
    }

    /// The node's code's number in its language's table: its byte, or past the cutoff, the byte's run and its low
    /// part from the side list.
    #[inline(always)]
    pub fn number(t: &[u8], v: &TapeView, i: u32) -> u32 {
        let byte = u8_at(t, column(v, 0, i / PART), i % PART);
        if byte < v.cut {
            return byte;
        }
        let low = side(t, v, 0, i) as u32;
        v.cut.wrapping_add((byte - v.cut).wrapping_mul(v.per)).wrapping_add(low)
    }

    /// The node's start as the tape states it: its checkpoint, then the gaps of the nodes after it, to its own.
    pub fn start_stated(t: &[u8], v: &TapeView, i: u32) -> u32 {
        let c = i / K;
        let from = checkpoint(t, v, c);
        let first = c * K;
        let r = i - first;
        if r == 0 {
            return from as u32;
        }
        // At a byte's width, the gaps of nodes `first + 1 ..= i` are bytes 1 to `r` of the word at the checkpoint's
        // node: summed by folding the word, unless one is escaped (all ones: its side list's).
        if width(v, 1) == 1 {
            let x = word_at(t, column(v, 2, first / PART), first % PART);
            let m = (u64::MAX >> ((K - 1 - r) * 8)) & !0xff;
            let x = x & m;
            if all_ones_bytes(x) & m == 0 {
                return from.wrapping_add(byte_sum(x)) as u32;
            }
        }
        // Else (a wider gap, or an escaped one) gap by gap: at most `K - 1` values.
        let mut sum = from;
        for j in first + 1..=i {
            sum = sum.wrapping_add(get(t, v, 1, j));
        }
        sum as u32
    }

    /// The high bit of each byte of `x` that is all ones.
    #[inline(always)]
    fn all_ones_bytes(x: u64) -> u64 {
        const LOW7: u64 = 0x7f7f_7f7f_7f7f_7f7f;
        let n = !x;
        !(((n & LOW7).wrapping_add(LOW7)) | n) & 0x8080_8080_8080_8080
    }

    /// The sum of `x`'s eight bytes.
    #[inline(always)]
    fn byte_sum(x: u64) -> u64 {
        let x = (x & 0x00ff_00ff_00ff_00ff) + ((x >> 8) & 0x00ff_00ff_00ff_00ff);
        let x = (x & 0x0000_ffff_0000_ffff) + ((x >> 16) & 0x0000_ffff_0000_ffff);
        (x & 0xffff_ffff) + (x >> 32)
    }

    /// The node's start, held to the source (decision 0463).
    #[inline(always)]
    pub fn start(t: &[u8], v: &TapeView, i: u32) -> u32 {
        start_stated(t, v, i).min(v.source_len)
    }

    /// The node's end, held between its start and the source's end (decision 0463).
    #[inline(always)]
    pub fn end(t: &[u8], v: &TapeView, i: u32) -> u32 {
        let start = start(t, v, i);
        let end = start_stated(t, v, i).wrapping_add(length(t, v, i));
        end.max(start).min(v.source_len)
    }

    /// The node's length in bytes.
    #[inline(always)]
    pub fn length(t: &[u8], v: &TapeView, i: u32) -> u32 {
        get(t, v, 2, i) as u32
    }

    /// The node's start given the node before's (any value for the first node): a gap's add, or its checkpoint.
    #[inline(always)]
    pub fn start_next(t: &[u8], v: &TapeView, i: u32, prev: u32) -> u32 {
        if !i.is_multiple_of(K) { prev.wrapping_add(get(t, v, 1, i) as u32) } else { checkpoint(t, v, i / K) as u32 }
    }

    /// `parent_step`'s mark of a link: the walk goes on from the node in the low 32 bits.
    pub const LINK: u64 = 1 << 32;

    /// A parent walk's first step from node `i` (`NONE` at the root): the parent, or (`LINK` set) the node `j` the
    /// walk goes on from, a previous sibling's. The node before is the parent (an inner node), or a leaf naming the
    /// previous sibling or, every `K`-th sibling, the parent. A walk's only state is its node, so `i`'s parent is
    /// `j`'s, and `j` is before `i`; a step that would not move back (a slot no tape's) ends the walk (decision 0463).
    pub fn parent_step(t: &[u8], v: &TapeView, i: u32) -> u64 {
        if i == 0 {
            return u64::from(NONE);
        }
        let s = get(t, v, 0, i - 1);
        if s & 1 == 0 {
            return u64::from(i - 1);
        }
        let step = (s >> 2) as u32;
        if step.wrapping_sub(1) >= i {
            return u64::from(NONE);
        }
        let j = i - step;
        if s & 2 != 0 {
            u64::from(j)
        } else if j == 0 {
            u64::from(NONE)
        } else {
            LINK | u64::from(j)
        }
    }

    /// The node's parent, or `NONE` at the root: its walk's steps (`parent_step`), each to a node before the last
    /// (at most `K - 1` siblings; bounded to `K` hops to prevent quadratic work on a corrupted tape).
    pub fn parent(t: &[u8], v: &TapeView, i: u32) -> u32 {
        let mut r = parent_step(t, v, i);
        let mut hops = 0u32;
        while r & LINK != 0 {
            if hops >= K {
                return NONE;
            }
            hops += 1;
            r = parent_step(t, v, r as u32);
        }
        r as u32
    }

    // ---- lines: the newline index (`crate::newlines`) ------------------------------------------------------------

    /// The index's first fields' bytes (`newlines::HEAD`), and every 256th zero and one of its high bits sampled.
    const HEAD: u32 = 20;
    const SAMPLE_SHIFT: u32 = 8;

    /// The index's u32 field `k` (0 the newlines' count, 1 the low parts' width, 2 and 3 the zero and one samples'
    /// counts, 4 the high bits' words).
    #[inline(always)]
    fn field(t: &[u8], v: &TapeView, k: u32) -> u32 {
        u32_at(t, v.lines, 4 * k)
    }

    /// Where the index's part `offset` bytes past its first fields lies.
    #[inline(always)]
    fn part(v: &TapeView, offset: u32) -> u32 {
        v.lines.wrapping_add(offset).wrapping_add(HEAD)
    }

    /// Newline `i`'s low part (`l` bits).
    fn low(t: &[u8], v: &TapeView, i: u32, l: u32) -> u64 {
        let before = field(t, v, 2).wrapping_add(field(t, v, 3)).wrapping_add(field(t, v, 4)).wrapping_mul(8);
        let bit = u64::from(i) * u64::from(l);
        let word = word_at(t, part(v, before), (bit >> 3) as u32) >> (bit & 7);
        word & 1u64.wrapping_shl(l).wrapping_sub(1)
    }

    /// The position of the `r`-th set bit of `x` (one is there).
    #[inline(always)]
    fn select_in_word(mut x: u64, mut r: u32) -> u32 {
        let mut pos = 0;
        for s in [32, 16, 8, 4, 2, 1] {
            let c = (x & ((1u64 << s) - 1)).count_ones();
            if r >= c {
                r -= c;
                x >>= s;
                pos += s;
            }
        }
        pos
    }

    /// The position in the index's high bits of its `j`-th one (`ones`) or zero: from the sample before it, a word
    /// at a time, within the index's words. Past them (a `j` the index does not hold: a line past the last), the
    /// position past its last word: unbounded, a word of none was a step of zero, and past the index lies the rest of
    /// the slab, zeroed (decision 0463).
    #[cold]
    #[inline(never)]
    fn select(t: &[u8], v: &TapeView, ones: bool, j: u32) -> u32 {
        if !crate::TRUST_MAPPED && (v.lines as usize).saturating_add(HEAD as usize) > t.len() {
            return 0;
        }
        let (zs, os) = (field(t, v, 2), field(t, v, 3));
        let words = field(t, v, 4);
        if !crate::TRUST_MAPPED {
            let avail = t.len().saturating_sub((v.lines as usize).saturating_add(HEAD as usize));
            let need = (u64::from(zs) + u64::from(os) + u64::from(words)).saturating_mul(8);
            if need > avail as u64 {
                return 0;
            }
        }
        let idx = j >> SAMPLE_SHIFT;
        let limit = if ones { os } else { zs };
        if idx >= limit {
            return words.saturating_mul(64);
        }
        let skip = if ones { zs.wrapping_mul(8) } else { 0 };
        let sample = part(v, skip.wrapping_add(idx.wrapping_mul(8)));
        let (mut w, mut before) = (u32_at(t, sample, 0), u32_at(t, sample, 4));
        if before > j {
            return words.saturating_mul(64);
        }
        let high = part(v, zs.wrapping_add(os).wrapping_mul(8));
        loop {
            if w >= words {
                return words.saturating_mul(64);
            }
            let word = word_at(t, high, w.wrapping_mul(8));
            let x = if ones { word } else { !word };
            let through = before.saturating_add(x.count_ones());
            if through > j {
                return w.saturating_mul(64).saturating_add(select_in_word(x, j.wrapping_sub(before)));
            }
            w = w.wrapping_add(1);
            before = through;
        }
    }

    /// Maximum newline count whose `l`-bit low part + 8-byte window fits inside `t`.
    #[inline(always)]
    fn low_bound(t: &[u8], v: &TapeView, m: u32, l: u32) -> u32 {
        if crate::TRUST_MAPPED {
            return m;
        }
        if (v.lines as usize).saturating_add(HEAD as usize) > t.len() {
            return 0;
        }
        let (zs, os, words) = (field(t, v, 2), field(t, v, 3), field(t, v, 4));
        let before = (u64::from(zs) + u64::from(os) + u64::from(words)).saturating_mul(8);
        let avail = t.len().saturating_sub((v.lines as usize).saturating_add(HEAD as usize)) as u64;
        if before.saturating_add(8) > avail {
            return 0;
        }
        if l == 0 {
            return m;
        }
        let low_avail = avail - before - 8;
        let max_m = ((low_avail.saturating_mul(8)) / u64::from(l)).min(u64::from(m));
        max_m as u32
    }

    /// The line byte `x` lies in (from 0): the newlines before it, by the index (the zeros before and after its
    /// bucket, then a search of the bucket's low parts).
    pub fn line(t: &[u8], v: &TapeView, x: u32) -> u32 {
        if !crate::TRUST_MAPPED && (v.lines as usize).saturating_add(HEAD as usize) > t.len() {
            return 0;
        }
        let m = field(t, v, 0);
        if m == 0 {
            return 0;
        }
        let l = field(t, v, 1);
        if l >= 32 {
            return 0;
        }
        let m_ok = low_bound(t, v, m, l);
        let h = x >> l;
        let xl = u64::from(x & ((1u32 << l) - 1));
        let mut lo = if h == 0 { 0 } else { select(t, v, false, h - 1).saturating_sub(h - 1).min(m_ok) };
        let mut hi = select(t, v, false, h).saturating_sub(h).min(m_ok);
        while lo < hi {
            let middle = lo + ((hi - lo) >> 1);
            if low(t, v, middle, l) < xl {
                lo = middle + 1;
            } else {
                hi = middle;
            }
        }
        lo
    }

    /// Line `k`'s first byte: 0 for the first; else one past newline `k - 1`, from its bucket (its one's position)
    /// and its low part.
    pub fn line_start(t: &[u8], v: &TapeView, k: u32) -> u32 {
        if k == 0 {
            return 0;
        }
        if !crate::TRUST_MAPPED && (v.lines as usize).saturating_add(HEAD as usize) > t.len() {
            return v.source_len;
        }
        let m = field(t, v, 0);
        let l = field(t, v, 1);
        if k > m || l >= 32 || k > low_bound(t, v, m, l) {
            return v.source_len;
        }
        let i = k - 1;
        let bucket = select(t, v, true, i).saturating_sub(i);
        (bucket.wrapping_shl(l) | low(t, v, i, l) as u32).wrapping_add(1)
    }

    pub use super::has_kind;
}

/// The reads of a 16z tape through the rolling cache its reads share (decision 0353 step 4b): a node's block found
/// in the cache, or decoded into it as a format 16 tape of one block (`tape_z_block`, `z_decode`), then read by format
/// 16's reads in the entry (the CLIF's `in_block`). Written directly, the CLIF's steps over the same bytes, so a host
/// thread and a device share one cache; held to the JIT's by `f16::tests::the_rust_16z_reads_are_the_jits`.
///
/// The cache is named apart from the view (`Z::cache`): the view's own (`side[0..2]`, the cache less the tape) is
/// the device's where the device reads it, and the host's reads find the cache at its host address.
pub mod f16z {
    use super::{NONE, TapeView, f16, lz4, u8_at, u32_at, width};
    use crate::view::{F16_K as K, F16Z_BLOCK as Z_BLOCK, F16Z_PIECES as PIECES, cache, z};

    /// A 16z tape as its reads take it: the bytes its view's offsets count from, its view, and the cache its blocks
    /// are decoded into (a live `cache::Spec` of at least the view's entry size, `columns[3]`).
    #[derive(Clone, Copy)]
    pub struct Z<'a> {
        pub t: &'a [u8],
        pub v: &'a TapeView,
        pub cache: *const u8,
    }

    /// The block's key in the cache: the tape's id (`side[2..4]`) above the block (`tape_z_block`'s).
    #[inline(always)]
    fn key(v: &TapeView, block: u32) -> u64 {
        (u64::from(v.side[3]) << 32 | u64::from(v.side[2])) << 22 | u64::from(block)
    }

    impl Z<'_> {
        /// Block `block`'s entry in the cache, decoded into it on a miss; the dead entry (a failure counted) for a
        /// block past the tape's last, or where the cache keeps none (`tape_z_block`).
        pub fn block(&self, block: u32) -> *const u8 {
            let v = self.v;
            let blocks = v.nodes.wrapping_add(Z_BLOCK - 1) >> Z_BLOCK.trailing_zeros();
            if block >= blocks {
                // SAFETY: the reader's cache (`Z`'s).
                return unsafe { cache::failed(self.cache) };
            }
            let size = v.columns[3];
            // SAFETY: the reader's cache; the fill writes the entry's `size` bytes alone.
            unsafe { cache::get(self.cache, key(v, block), size, &|e| decode(self.t, v, block, e, size)) }
        }

        /// `body` over node `i`'s block's format 16 tape and view in the cache, and the node's place there: where
        /// threads share the cache (`columns[4]`), the entry checked complete and the block's before the read and
        /// unchanged after it, read again a bounded number of times, else the dead entry read (a failure counted).
        #[inline]
        pub fn read<R>(&self, i: u32, body: impl Fn(&[u8], &TapeView, u32) -> R) -> R {
            let block = i >> Z_BLOCK.trailing_zeros();
            let local = i & (Z_BLOCK - 1);
            let size = self.v.columns[3] as usize;
            let shared = self.v.columns[4] != 0;
            let of = |e: *const u8| {
                // SAFETY: an entry of the cache (or its dead entry), `size` bytes and the cache's slack: its tape after
                // its header and view, its view at `SLOT_VIEW`.
                unsafe { (std::slice::from_raw_parts(e.add(z::SLOT_BYTES as usize), size - z::SLOT_BYTES as usize), &*e.add(z::SLOT_VIEW as usize).cast::<TapeView>()) }
            };
            let mut tries = 0;
            loop {
                let e = self.block(block);
                // SAFETY: an entry of the reader's cache.
                let before = unsafe { cache::ready(e) };
                let (e, recheck) = if !shared {
                    (e, false)
                } else {
                    std::sync::atomic::fence(std::sync::atomic::Ordering::SeqCst);
                    // SAFETY: as `before`.
                    let ours = unsafe { cache::key(e) } == key(self.v, block);
                    if ours && before & cache::WRITING == 0 && before != 0 {
                        (e, true)
                    } else if tries >= cache::TRIES {
                        // SAFETY: the reader's cache.
                        (unsafe { cache::failed(self.cache) }.cast_const(), false)
                    } else {
                        tries += 1;
                        continue;
                    }
                };
                let (t, v) = of(e);
                let value = body(t, v, local);
                if !recheck {
                    return value;
                }
                std::sync::atomic::fence(std::sync::atomic::Ordering::SeqCst);
                // SAFETY: as `before`.
                if unsafe { cache::ready(e) } == before {
                    return value;
                }
                if tries >= cache::TRIES {
                    // SAFETY: the reader's cache.
                    let (t, v) = of(unsafe { cache::failed(self.cache) });
                    return body(t, v, local);
                }
                tries += 1;
            }
        }

        pub fn slot(&self, i: u32) -> u64 {
            self.read(i, f16::slot)
        }
        pub fn size(&self, i: u32) -> u32 {
            self.read(i, f16::size)
        }
        pub fn number(&self, i: u32) -> u32 {
            self.read(i, f16::number)
        }
        pub fn start(&self, i: u32) -> u32 {
            self.read(i, f16::start)
        }
        pub fn end(&self, i: u32) -> u32 {
            self.read(i, f16::end)
        }
        /// As format 16's (`parent16` with `tape_slot`), each slot read in its block: the walk steps back over
        /// blocks' starts.
        pub fn parent(&self, i: u32) -> u32 {
            let mut j = i;
            let mut hops = 0u32;
            while j != 0 {
                let s = self.slot(j - 1);
                if s & 1 == 0 {
                    return j - 1;
                }
                let step = (s >> 2) as u32;
                if step.wrapping_sub(1) >= j {
                    return NONE;
                }
                let back = j - step;
                if s & 2 != 0 {
                    return back;
                }
                if hops >= K {
                    return NONE;
                }
                hops += 1;
                j = back;
            }
            NONE
        }
    }

    /// Block `block` of the 16z tape `t` (its view `v`) decoded into the cache entry `e` of `size` bytes, as a format
    /// 16 tape of one block (`z_decode`): each piece decoded where the block's view places it (its column, then its
    /// side list's part), its checkpoints copied, each side list's one part's starts after them, and its view.
    /// Whether it fits the entry, else nothing written.
    fn decode(t: &[u8], v: &TapeView, block: u32, e: *mut u8, size: u32) -> bool {
        let nodes = v.nodes;
        let nb = nodes.saturating_sub(block.saturating_mul(Z_BLOCK)).min(Z_BLOCK);
        let blocks = ((u64::from(nodes) + u64::from(Z_BLOCK - 1)) >> Z_BLOCK.trailing_zeros()) as u32;
        // Each side list's part of the block: from its start to the next's (list `q`'s starts at `4 * q * (blocks +
        // 1)`), held to its list's order.
        let parts = v.columns[1];
        let count = blocks.wrapping_add(1);
        let side: [u32; 4] = std::array::from_fn(|q| {
            let at = (count.wrapping_mul(q as u32).wrapping_add(block)).wrapping_mul(4);
            let from = u32_at(t, parts, at);
            u32_at(t, parts, at.wrapping_add(4)).max(from).wrapping_sub(from)
        });
        // The columns' places: column `q` holds `nb * w[q]` bytes, its side part after it, then 16 bytes of room.
        // Widen all layout arithmetic to u64 so corrupted side lengths cannot wrap u32 and bypass the slot-size check.
        if nb == 0 {
            return false;
        }
        let nb64 = u64::from(nb);
        let w = [1u64, u64::from(width(v, 0)), u64::from(width(v, 1)), u64::from(width(v, 2))];
        let cw = u64::from(width(v, 3));
        let mut c64 = [0u64; 5];
        let mut ends64 = [0u64; 4];
        for q in 0..4 {
            let Some(end) = nb64.checked_mul(c64[q]).and_then(|x| x.checked_add(nb64 * w[q])) else {
                return false;
            };
            ends64[q] = end;
            let Some(next) = end.checked_add(u64::from(side[q])).and_then(|x| x.checked_add(16)) else {
                return false;
            };
            let Some(cols) = next.checked_add(nb64 - 1).map(|x| x / nb64) else {
                return false;
            };
            c64[q + 1] = cols;
        }
        let Some(ckpt_at64) = nb64.checked_mul(c64[4]) else {
            return false;
        };
        let ckpt_len64 = u64::from(nb.wrapping_add(K - 1) >> K.trailing_zeros()) * cw;
        let Some(parts_at64) = ckpt_at64.checked_add(ckpt_len64).and_then(|x| x.checked_add(16 + 7)).map(|x| x & !7) else {
            return false;
        };
        let Some(end64) = parts_at64.checked_add(32 + 8) else {
            return false;
        };
        let Some(need64) = end64.checked_add(z::SLOT_BYTES as u64 + z::SLACK as u64) else {
            return false;
        };
        if need64 > u64::from(size) {
            return false;
        }
        let c = c64.map(|x| x as u32);
        let ends = ends64.map(|x| x as u32);
        let (ckpt_at, ckpt_len, parts_at) = (ckpt_at64 as u32, ckpt_len64 as u32, parts_at64 as u32);
        // SAFETY: the entry taken, this fill's alone: `size` bytes.
        let entry = unsafe { std::slice::from_raw_parts_mut(e, size as usize) };
        let (head, dst) = entry.split_at_mut(z::SLOT_BYTES as usize);
        // The block's view: its nodes, format 16's, its columns' places, its side parts, the tape's widths and choices.
        let view = &mut head[z::SLOT_VIEW as usize..];
        let put = |view: &mut [u8], at: usize, value: u32| view[at..at + 4].copy_from_slice(&value.to_le_bytes());
        use std::mem::offset_of;
        for (value, at) in [
            (nb, offset_of!(TapeView, nodes)),
            (16, offset_of!(TapeView, format)),
            (v.widths, offset_of!(TapeView, widths)),
            (v.cut, offset_of!(TapeView, cut)),
            (v.per, offset_of!(TapeView, per)),
            (v.source_len, offset_of!(TapeView, source_len)),
            (0, offset_of!(TapeView, stride)),
            (size.saturating_sub(z::SLOT_BYTES as u32), offset_of!(TapeView, tape_len)),
        ] {
            put(view, at, value);
        }
        for (k, &value) in c.iter().enumerate() {
            put(view, offset_of!(TapeView, columns) + 4 * k, value);
        }
        for q in 0..4 {
            put(view, offset_of!(TapeView, side) + 4 * q, ends[q]);
            put(view, offset_of!(TapeView, parts) + 4 * q, parts_at.wrapping_add(8 * q as u32));
            let p = parts_at as usize + 8 * q;
            dst[p..p + 4].copy_from_slice(&0u32.to_le_bytes());
            dst[p + 4..p + 8].copy_from_slice(&side[q].to_le_bytes());
        }
        // Its checkpoints, raw where the tape stores them (`Z / K` a block, `cw` bytes each).
        // Compute in `u64`/`usize` so `block * 128 * cw` cannot wrap `u32` into a valid low offset.
        let from64 = u64::from(v.columns[2])
            .saturating_add(u64::from(block).saturating_mul(u64::from(Z_BLOCK / K)).saturating_mul(cw));
        let (at, len) = (ckpt_at as usize, ckpt_len as usize);
        if !crate::TRUST_MAPPED && from64.saturating_add(len as u64) > t.len() as u64 {
            return false;
        }
        let from = from64 as usize;
        dst[at..at + len].copy_from_slice(&t[from..from + len]);
        // Its pieces, one a turn: the piece index's start, length and kind (a repeat's, the piece it names).
        let pieces64 = u64::from(blocks).saturating_mul(u64::from(PIECES));
        if !crate::TRUST_MAPPED && (u64::from(v.columns[0]).saturating_add(pieces64.saturating_mul(9)) > t.len() as u64) {
            return false;
        }
        let pieces = pieces64 as u32;
        let starts = v.columns[0];
        let lens = (u64::from(starts) + pieces64 * 4) as u32;
        let kinds = (u64::from(starts) + pieces64 * 8) as u32;
        let payload = v.stride;
        for q in 0..PIECES as usize {
            let j = block.wrapping_mul(PIECES).wrapping_add(q as u32);
            let kind = u8_at(t, kinds, j) as u8;
            // A repeat names a piece of the tape that is none (checked where the tape is read in): else itself.
            let k = if kind == z::REPEAT {
                let s0 = u32_at(t, starts, j.wrapping_mul(4));
                if !crate::TRUST_MAPPED && (payload as usize).saturating_add(s0 as usize).saturating_add(4) > t.len() {
                    j
                } else {
                    let named = u32_at(t, payload, s0);
                    if named < pieces { named } else { j }
                }
            } else {
                j
            };
            let kind = u8_at(t, kinds, k) as u8;
            let start = u32_at(t, starts, k.wrapping_mul(4));
            let len = u32_at(t, lens, k.wrapping_mul(4));
            let src = (payload as usize).saturating_add(start as usize);
            // Where it decodes: its column (`nb * C[q]`) to its side part's end.
            let (to, to_end) = (nb.wrapping_mul(c[q]) as usize, ends[q].wrapping_add(side[q]) as usize);
            let want = to_end.saturating_sub(to);
            if !crate::TRUST_MAPPED && src.saturating_add(len as usize) > t.len() {
                dst[to..to + want].fill(0);
                continue;
            }
            if kind == z::LZ4 {
                let wrote = lz4(t, src, src + len as usize, &mut dst[to..], want);
                if !crate::TRUST_MAPPED && wrote < want {
                    dst[to + wrote..to + want].fill(0);
                }
            } else {
                let n = (len as usize).min(want);
                dst[to..to + n].copy_from_slice(&t[src..src + n]);
                if !crate::TRUST_MAPPED && n < want {
                    dst[to + n..to + want].fill(0);
                }
            }
        }
        true
    }
}

/// Format 17's reads (AD-004, AD-005): a node's code in a byte column (format 16's code byte, at `columns[2]`), and its
/// other values in its group, 12 nodes to a 64-byte line, so a point read takes one line (and a second only for an
/// escaped value). Group `g` (nodes `12 g ..`) at `columns[0] + 64 g`:
///
/// - bytes 0..4: the start of its first node (u32, absolute);
/// - 12 bytes each, a byte a node: the subtree sizes, the gaps from the node before's start (the first node's
///   unused), the lengths, the steps back to the parent (0 at the root), and the places among the parent's named
///   children (the named siblings before the node; where the tape holds them, `columns[3]`).
///
/// A value of 255 is escaped (a code byte past the cutoff has its low part): its value is in its field's side list.
/// The side lists' table at `columns[1]`: a list a field (codes' low parts, sizes, gaps, lengths, steps, places), each
/// its starts (u32 a block of 1,024 nodes, and one more) and its entries (node, value: two u32s) in node order.
pub mod f17 {
    use super::{NONE, TapeView};
    use crate::bytes::{B16, B64};

    /// Nodes a group holds: 12 where the tape holds places (five fields), 15 where not (four); the view's `stride`
    /// (AD-008). A group's bytes.
    pub const GROUP: u32 = 12;
    pub const GROUP_NO_PLACES: u32 = 15;
    pub const LINE: usize = 64;
    /// A group's first start, then its fields, a byte a node each: field `f` at `4 + f G` (`field_at`).
    pub const START: usize = 0;
    pub const SIZES: usize = 0;
    pub const GAPS: usize = 1;
    pub const LENGTHS: usize = 2;
    pub const STEPS: usize = 3;
    pub const PLACES: usize = 4;
    /// Field `f`'s offset in a group of `g` nodes.
    #[inline(always)]
    pub const fn field_at(f: usize, g: u32) -> usize {
        4 + f * g as usize
    }
    /// `i / g` for `i` below 2^30 and `g` from 8 to 16, by `magic(g)` (the view's `side[0]`): `(i m) >> 35`. Exact:
    /// `m` is over `2^35 / g` by less than 1, so `i m / 2^35` is over `i / g` by less than `2^30 / 2^35 = 1/32`, less
    /// than the room `1/g` a quotient's fraction leaves.
    pub const fn magic(g: u32) -> u32 {
        ((1u64 << 35).div_ceil(g as u64)) as u32
    }
    /// An escaped byte.
    pub const ESCAPE: u8 = 255;
    /// The side lists, by field, and the nodes a side list's start covers.
    pub const SIDE_CODES: usize = 0;
    pub const SIDE_SIZES: usize = 1;
    pub const SIDE_GAPS: usize = 2;
    pub const SIDE_LENGTHS: usize = 3;
    pub const SIDE_STEPS: usize = 4;
    pub const SIDE_PLACES: usize = 5;
    /// A parent step of 240 to 250 is no step: the node's parent is the parent of the node 1 to 11 before it in its
    /// group (`b - 239`; one whose step is a step), and a place byte of 240 to 254 is that node's place and `b - 240`.
    /// So a wide family (JSON's arrays) escapes a step and a place a group, not a node.
    pub const STEP_SAME: u8 = 240;
    /// The line steps' escapes, and the nodes whose end is on a later line than their last leaf's start: the lines
    /// between.
    pub const SIDE_LINES: usize = 6;
    pub const SIDE_ENDS: usize = 7;
    pub const SIDES: usize = 8;
    /// Nodes a line group holds (AD-006). Group `g` at `columns[4] + 64 g`: the line (from 0) of node `48 g`'s start
    /// (u32); a byte a node from byte 4, the lines from the node before's start to its own (the first's unused); two
    /// bits a node from byte 52, the lines from its last leaf's start to its end, 3 escaping to `SIDE_ENDS`.
    pub const LINE_GROUP: u32 = 48;
    pub const LINE_STEPS: usize = 4;
    pub const LINE_ENDS: usize = 52;
    pub const SIDE_BLOCK: u32 = 1024;

    /// Bits `lo..hi` (none where `hi <= lo`), of sixteen.
    #[inline(always)]
    fn span(lo: u32, hi: u32) -> u32 {
        if hi <= lo { 0 } else { (u32::MAX >> (32 - hi)) & !((1u32 << lo) - 1) }
    }

    /// A format 17 tape as its reads take it: its bytes and its view (`Tape17::view`).
    #[derive(Clone, Copy)]
    pub struct S<'a> {
        pub t: &'a [u8],
        pub v: &'a TapeView,
    }

    /// A tape's nodes read in order (design "Reference Graph in One Sweep", T1 and T5): each one's code, the id past
    /// its subtree, and its start, held to the source. A start is the node before's plus its gap (its group's first,
    /// at a group's first node), not its group's gaps summed again; escaped codes, sizes and gaps are read by a cursor
    /// a side list, which only moves forward.
    pub struct Walk<'a> {
        s: S<'a>,
        i: u32,
        to: u32,
        /// The node before's start as the tape states it (`S::start_stated`).
        stated: u32,
        fresh: bool,
        /// The codes', sizes' and gaps' side lists' cursors.
        cursors: [u32; 3],
    }

    impl Iterator for Walk<'_> {
        type Item = (u32, u32, u32);

        #[inline]
        fn next(&mut self) -> Option<(u32, u32, u32)> {
            if self.i >= self.to {
                return None;
            }
            let (s, i) = (self.s, self.i);
            self.i += 1;
            let v = s.v;
            let code_at = (v.columns[2] as usize).saturating_add(i as usize);
            let byte = if !crate::TRUST_MAPPED && code_at >= s.t.len() { 0 } else { u32::from(s.t[code_at]) };
            let code = if byte < v.cut {
                byte
            } else {
                v.cut.wrapping_add((byte - v.cut).wrapping_mul(v.per)).wrapping_add(s.side_next(SIDE_CODES, i, &mut self.cursors[0]))
            };
            let (g, r) = s.group(i);
            let b = g[s.at(SIZES) + r];
            let size = if b != ESCAPE { u32::from(b) } else { s.side_next(SIDE_SIZES, i, &mut self.cursors[1]) }.max(1);
            self.stated = if self.fresh {
                self.fresh = false;
                s.start_stated(i)
            } else if r == 0 {
                u32::from_le_bytes(g[START..START + 4].try_into().unwrap())
            } else {
                let b = g[s.at(GAPS) + r];
                self.stated.wrapping_add(if b != ESCAPE { u32::from(b) } else { s.side_next(SIDE_GAPS, i, &mut self.cursors[2]) })
            };
            let end = if crate::TRUST_MAPPED { i.wrapping_add(size) } else { i.saturating_add(size).min(v.nodes) };
            Some((code, end, self.stated.min(v.source_len)))
        }
    }

    /// A node as a reader in order has it whole (design "Reference Graph in One Sweep", V5): its id, code, the id past
    /// its subtree, its start (held to the source) and end (the start and its length), and its parent (`NONE` at the
    /// root), all from its group's line.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Read {
        pub id: u32,
        pub code: u32,
        pub end: u32,
        pub start: u32,
        pub stop: u32,
        pub parent: u32,
    }

    /// A subtree's nodes read a group at a time (design "Reference Graph in One Sweep", V1, V2, V5): of each line's
    /// 12 or 15 nodes, the leaves whose code byte is in `pass` are passed over, found in vectors: the code bytes'
    /// lanes looked up in `pass` (`B16::in_set`), the sizes' compared with 1; the rest are given in order, lowest lane
    /// first, each whole (`Read`): its start the group's first plus the running sum of its gaps
    /// (`B16::prefix_sums`), its end the start and its length, its parent its step back. Escaped codes, sizes, gaps
    /// and lengths are read by forward cursors on their side lists. The first node is always given.
    pub struct Kept<'a> {
        s: S<'a>,
        first: u32,
        to: u32,
        pass: [u8; 32],
        /// The first node of the next group to load.
        at: u32,
        /// The loaded group's first node, its lanes still to give (bits), its code and size bytes, and its starts.
        gb: u32,
        lanes: u32,
        codes: [u8; 16],
        sizes: [u8; 16],
        lengths: [u8; 16],
        steps: [u8; 16],
        starts: [u32; 16],
        /// The codes', sizes', gaps', lengths' and steps' side lists' cursors.
        cursors: [u32; 5],
    }

    impl Kept<'_> {
        /// Loads the group of node `self.at`.
        #[inline]
        fn load(&mut self) {
            let s = self.s;
            if !crate::TRUST_MAPPED && (s.v.stride == 0 || s.v.stride > GROUP_NO_PLACES) {
                self.at = self.to;
                self.lanes = 0;
                return;
            }
            let (g, r) = s.group(self.at);
            let gb = self.at.saturating_sub(r as u32);
            let hi = (self.to.saturating_sub(gb)).min(s.v.stride);
            if !crate::TRUST_MAPPED && hi <= r as u32 {
                self.at = self.to;
                self.lanes = 0;
                return;
            }
            let sizes = B16::load(g, s.at(SIZES));
            let codes = B16::load_within(s.t, (s.v.columns[2] as usize).saturating_add(gb as usize));
            let leaves = !sizes.ge(2) & codes.in_set(&self.pass);
            let mut lanes = span(r as u32, hi) & !leaves;
            if self.at == self.first {
                lanes |= 1 << r;
            }
            let first = u32::from_le_bytes(g[START..START + 4].try_into().unwrap());
            let gaps = B16::load(g, s.at(GAPS));
            if gaps.ge(ESCAPE) & span(1, hi) == 0 {
                let sums = gaps.keep(0, 1, 15).prefix_sums();
                for (start, sum) in self.starts.iter_mut().zip(sums) {
                    *start = first.wrapping_add(u32::from(sum));
                }
            } else {
                self.escaped_starts(g, gb, hi, first);
            }
            (self.gb, self.at, self.lanes, self.codes, self.sizes) = (gb, gb.saturating_add(hi), lanes, codes.lanes(), sizes.lanes());
            (self.lengths, self.steps) = (B16::load(g, s.at(LENGTHS)).lanes(), s.lanes(g, STEPS).0.lanes());
        }

        /// A group's starts where a gap is escaped: one at a time.
        #[cold]
        #[inline(never)]
        fn escaped_starts(&mut self, g: &[u8; LINE], gb: u32, hi: u32, first: u32) {
            let s = self.s;
            let mut start = first;
            self.starts[0] = first;
            for k in 1..hi as usize {
                let b = g[s.at(GAPS) + k];
                let gap = if b != ESCAPE { u32::from(b) } else { s.side_next(SIDE_GAPS, gb + k as u32, &mut self.cursors[2]) };
                start = start.wrapping_add(gap);
                self.starts[k] = start;
            }
        }
    }

    impl Iterator for Kept<'_> {
        type Item = Read;

        #[inline]
        fn next(&mut self) -> Option<Read> {
            while self.lanes == 0 {
                if self.at >= self.to {
                    return None;
                }
                self.load();
            }
            let k = self.lanes.trailing_zeros() as usize;
            self.lanes &= self.lanes - 1;
            let (s, i) = (self.s, self.gb + k as u32);
            let v = s.v;
            let byte = u32::from(self.codes[k]);
            let code = if byte < v.cut {
                byte
            } else {
                v.cut.wrapping_add((byte - v.cut).wrapping_mul(v.per)).wrapping_add(s.side_next(SIDE_CODES, i, &mut self.cursors[0]))
            };
            let b = self.sizes[k];
            let size = if b != ESCAPE { u32::from(b) } else { s.side_next(SIDE_SIZES, i, &mut self.cursors[1]) }.max(1);
            let b = self.lengths[k];
            let length = if b != ESCAPE { u32::from(b) } else { s.side_next(SIDE_LENGTHS, i, &mut self.cursors[3]) };
            let stated = self.starts[k];
            let start = stated.min(v.source_len);
            // As `Tape::end_with_start` gives it from the start held to the source (`TNode::range`'s).
            let stop = start.wrapping_add(length);
            // The steps' lanes, from the line's last 16 bytes where the field ends it (`lanes`). A step of 240 to 250
            // names a node 1 to 11 before in the group whose parent this node shares: its step is in these lanes too.
            let shift = s.at(STEPS) - s.at(STEPS).min(LINE - 16);
            let b = self.steps[k + shift];
            let (j, b) = if b < STEP_SAME || b == ESCAPE {
                (i, b)
            } else {
                let back = usize::from(b - (STEP_SAME - 1));
                if back > k {
                    (i, 0)
                } else {
                    (i - back as u32, self.steps[k - back + shift])
                }
            };
            let step = if b != ESCAPE { u32::from(b) } else { s.side_next(SIDE_STEPS, j, &mut self.cursors[4]) };
            let parent = if step == 0 || step > j { NONE } else { j - step };
            Some(Read { id: i, code, end: i.saturating_add(size).min(v.nodes), start, stop, parent })
        }
    }

    #[inline(always)]
    fn u32le(t: &[u8], at: usize) -> u32 {
        u32::from_le_bytes(t[at..at + 4].try_into().unwrap())
    }

    static ZERO_LINE: [u8; LINE] = [0; LINE];

    impl<'a> S<'a> {
        /// Node `i`'s group's bytes and its place in it.
        #[inline(always)]
        pub fn group(&self, i: u32) -> (&'a [u8; LINE], usize) {
            let g = ((u64::from(i) * u64::from(self.v.side[0])) >> 35) as u32;
            let at = (self.v.columns[0] as usize).saturating_add((g as usize).saturating_mul(LINE));
            if !crate::TRUST_MAPPED {
                let stride = self.v.stride;
                if stride == 0 || stride > GROUP_NO_PLACES {
                    return (&ZERO_LINE, 0);
                }
                let Some(end) = at.checked_add(LINE) else {
                    return (&ZERO_LINE, 0);
                };
                if end > self.t.len() {
                    return (&ZERO_LINE, 0);
                }
                let Some(first) = g.checked_mul(stride) else {
                    return (&ZERO_LINE, 0);
                };
                let Some(r) = i.checked_sub(first) else {
                    return (&ZERO_LINE, 0);
                };
                if r >= stride {
                    return (&ZERO_LINE, 0);
                }
                return (self.t[at..end].try_into().unwrap(), r as usize);
            }
            (self.t[at..at + LINE].try_into().unwrap(), (i - g * self.v.stride) as usize)
        }
        /// Field `f`'s offset in this tape's groups.
        #[inline(always)]
        fn at(&self, f: usize) -> usize {
            let stride = if crate::TRUST_MAPPED { self.v.stride } else { self.v.stride.min(GROUP_NO_PLACES) };
            field_at(f, stride)
        }

        /// Nodes `from..to` read in order (`Walk`).
        pub fn walk(&self, from: u32, to: u32) -> Walk<'a> {
            Walk {
                s: *self,
                i: from,
                to,
                stated: 0,
                fresh: true,
                cursors: [self.side_cursor(SIDE_CODES, from), self.side_cursor(SIDE_SIZES, from), self.side_cursor(SIDE_GAPS, from)],
            }
        }

        /// Nodes `from..to` read a group at a time, the leaves whose code byte is in `pass` passed over (`Kept`).
        pub fn kept(&self, from: u32, to: u32, pass: [u8; 32]) -> Kept<'a> {
            Kept {
                s: *self,
                first: from,
                to,
                pass,
                at: from,
                gb: from,
                lanes: 0,
                codes: [0; 16],
                sizes: [0; 16],
                lengths: [0; 16],
                steps: [0; 16],
                starts: [0; 16],
                cursors: [
                    self.side_cursor(SIDE_CODES, from),
                    self.side_cursor(SIDE_SIZES, from),
                    self.side_cursor(SIDE_GAPS, from),
                    self.side_cursor(SIDE_LENGTHS, from),
                    self.side_cursor(SIDE_STEPS, from),
                ],
            }
        }

        /// Where side list `f`'s entries for nodes from `i` on start: its block's entries searched once.
        fn side_cursor(&self, f: usize, i: u32) -> u32 {
            let t = self.t;
            let table = self.v.columns[1] as usize + 8 * f;
            if !crate::TRUST_MAPPED && table.saturating_add(8) > t.len() {
                return 0;
            }
            let (starts, entries) = (u32le(t, table) as usize, u32le(t, table + 4) as usize);
            let b = (i / SIDE_BLOCK) as usize;
            if !crate::TRUST_MAPPED && starts.saturating_add(4 * b).saturating_add(8) > t.len() {
                return 0;
            }
            let (mut lo, mut hi) = (u32le(t, starts + 4 * b) as usize, u32le(t, starts + 4 * b + 4) as usize);
            if !crate::TRUST_MAPPED && (lo >= hi || entries.saturating_add(hi.saturating_mul(8)) > t.len()) {
                return 0;
            }
            while lo < hi {
                let mid = lo + (hi - lo) / 2;
                if u32le(t, entries + 8 * mid) < i { lo = mid + 1 } else { hi = mid }
            }
            lo as u32
        }

        /// Node `i`'s value in side list `f`, for a reader in node order: from `cursor` on, within `i`'s block, then
        /// the cursor past it (a search where the cursor finds none: `side`).
        #[inline]
        fn side_next(&self, f: usize, i: u32, cursor: &mut u32) -> u32 {
            let t = self.t;
            let table = self.v.columns[1] as usize + 8 * f;
            if !crate::TRUST_MAPPED && table.saturating_add(8) > t.len() {
                return 0;
            }
            let (starts, entries) = (u32le(t, table) as usize, u32le(t, table + 4) as usize);
            let b = (i / SIDE_BLOCK) as usize;
            if !crate::TRUST_MAPPED && starts.saturating_add(4 * b).saturating_add(8) > t.len() {
                return 0;
            }
            let (first, end) = (u32le(t, starts + 4 * b), u32le(t, starts + 4 * b + 4));
            if !crate::TRUST_MAPPED && (first > end || entries.saturating_add((end as usize).saturating_mul(8)) > t.len()) {
                return 0;
            }
            // A valid side block covers at most `SIDE_BLOCK` nodes; an adversarially mutated
            // `starts` range wider than that falls back to O(log N) binary search (`side`) so
            // repeated calls cannot do quadratic linear scans.
            if !crate::TRUST_MAPPED && end - first > SIDE_BLOCK {
                return self.side(f, i);
            }
            let mut c = (*cursor).max(first);
            while c < end && u32le(t, entries + 8 * c as usize) < i {
                c += 1;
            }
            if c < end && u32le(t, entries + 8 * c as usize) == i {
                // Left on the entry: a node's step is asked again for the siblings that share its parent (`Kept`).
                *cursor = c;
                return u32le(t, entries + 8 * c as usize + 4);
            }
            *cursor = c;
            self.side(f, i)
        }

        /// Node `i`'s value in side list `f`: its block's entries searched.
        #[cold]
        #[inline(never)]
        pub fn side(&self, f: usize, i: u32) -> u32 {
            self.side_find(f, i).1
        }

        /// Node `i`'s value in side list `f`, 0 where it has none (a list of a few entries: a block's searched).
        #[inline]
        pub fn side_or(&self, f: usize, i: u32) -> u32 {
            match self.side_find(f, i) {
                (true, v) => v,
                (false, _) => 0,
            }
        }

        #[inline(always)]
        fn side_find(&self, f: usize, i: u32) -> (bool, u32) {
            let t = self.t;
            let table = self.v.columns[1] as usize + 8 * f;
            if !crate::TRUST_MAPPED && table.saturating_add(8) > t.len() {
                return (false, 0);
            }
            let (starts, entries) = (u32le(t, table) as usize, u32le(t, table + 4) as usize);
            let b = (i / SIDE_BLOCK) as usize;
            if !crate::TRUST_MAPPED && starts.saturating_add(4 * b).saturating_add(8) > t.len() {
                return (false, 0);
            }
            let (mut lo, mut hi) = (u32le(t, starts + 4 * b) as usize, u32le(t, starts + 4 * b + 4) as usize);
            let end = hi;
            if !crate::TRUST_MAPPED && (lo >= hi || entries.saturating_add(hi.saturating_mul(8)) > t.len()) {
                return (false, 0);
            }
            while lo < hi {
                let mid = lo + (hi - lo) / 2;
                if u32le(t, entries + 8 * mid) < i { lo = mid + 1 } else { hi = mid }
            }
            if lo < end && u32le(t, entries + 8 * lo) == i { (true, u32le(t, entries + 8 * lo + 4)) } else { (false, 0) }
        }

        /// The line (from 0) of the node's start, where the tape holds lines (`columns[4]`), else `None`: its line
        /// group's first line and the steps after it to its own, in one line (words folded), unless one is escaped.
        #[inline]
        pub fn line(&self, i: u32) -> Option<u32> {
            let base = self.v.columns[4] as usize;
            if base == 0 {
                return None;
            }
            let g = i / LINE_GROUP;
            let k = (i - g * LINE_GROUP) as usize;
            let at = base.checked_add((g as usize).checked_mul(LINE)?)?;
            if !crate::TRUST_MAPPED && at.checked_add(LINE).is_none_or(|e| e > self.t.len()) {
                return None;
            }
            let line: &[u8; LINE] = self.t[at..at + LINE].try_into().unwrap();
            let from = u32::from_le_bytes(line[..4].try_into().unwrap());
            // Steps 1..=k lie at bytes `LINE_STEPS + 1..=LINE_STEPS + k` inside the 64-byte line:
            // one wide 64-byte vector check & sum instead of a 16-byte loop (AD-009).
            let steps = B64::load(line, 0).keep(0, (LINE_STEPS + 1) as u8, (LINE_STEPS + k) as u8);
            if !steps.has(ESCAPE) {
                return Some(from.wrapping_add(steps.sum()));
            }
            let first = i - k as u32;
            Some((1..=k).fold(from, |l, j| {
                let b = line[LINE_STEPS + j];
                l.wrapping_add(if b != ESCAPE { u32::from(b) } else { self.side(SIDE_LINES, first + j as u32) })
            }))
        }

        /// The line (from 0) of the node's end, where the tape holds lines: its last leaf's start's (the node before
        /// its subtree's end) and the lines after it to the end, in two bits (3: from `SIDE_ENDS`).
        #[inline]
        pub fn end_line(&self, i: u32) -> Option<u32> {
            let base = self.v.columns[4] as usize;
            if base == 0 {
                return None;
            }
            let g = i / LINE_GROUP;
            let k = (i - g * LINE_GROUP) as usize;
            let at = base.checked_add((g as usize).checked_mul(LINE)?)?.checked_add(LINE_ENDS + k / 4)?;
            if !crate::TRUST_MAPPED && at >= self.t.len() {
                return None;
            }
            let ends = u32::from(self.t[at] >> (2 * (k % 4)) & 3);
            let last = i.saturating_add(self.size(i) - 1).min(self.v.nodes.saturating_sub(1));
            let line = self.line(last)?;
            Some(line.wrapping_add(if ends < 3 { ends } else { self.side(SIDE_ENDS, i) }))
        }

        /// Node `i`'s byte at field `at`, its escape's value from side list `f`.
        #[inline(always)]
        fn cell(&self, field: usize, f: usize, i: u32) -> u32 {
            let (g, r) = self.group(i);
            let b = g[self.at(field) + r];
            if b != ESCAPE { u32::from(b) } else { self.side(f, i) }
        }

        /// The node's code's number (`f16::number`).
        #[inline]
        pub fn number(&self, i: u32) -> u32 {
            let at = (self.v.columns[2] as usize).saturating_add(i as usize);
            if !crate::TRUST_MAPPED && at >= self.t.len() {
                return 0;
            }
            let byte = u32::from(self.t[at]);
            let v = self.v;
            if byte < v.cut {
                return byte;
            }
            v.cut.wrapping_add((byte - v.cut).wrapping_mul(v.per)).wrapping_add(self.side(SIDE_CODES, i))
        }

        /// The node's subtree's size, at least 1.
        #[inline]
        pub fn size(&self, i: u32) -> u32 {
            self.cell(SIZES, SIDE_SIZES, i).max(1)
        }

        /// The node's length in bytes.
        #[inline]
        pub fn length(&self, i: u32) -> u32 {
            self.cell(LENGTHS, SIDE_LENGTHS, i)
        }

        /// The node's start as the tape states it: its group's first start and the gaps after it to its own, in the
        /// same line (two words folded), unless one is escaped.
        #[inline]
        pub fn start_stated(&self, i: u32) -> u32 {
            let (g, r) = self.group(i);
            let from = u32::from_le_bytes(g[START..START + 4].try_into().unwrap());
            if r == 0 {
                return from;
            }
            // Gaps 1..=r: lanes 1..=r of the 16 bytes from GAPS, summed and checked for an escape in one vector each
            // (AD-009).
            let gaps = B16::load(g, self.at(GAPS)).keep(0, 1, r as u8);
            if !gaps.has(ESCAPE) {
                return from.wrapping_add(gaps.sum());
            }
            let first = i - r as u32;
            (first + 1..=i).fold(from, |sum, j| sum.wrapping_add(self.cell(GAPS, SIDE_GAPS, j)))
        }

        /// The node's start, held to the source.
        #[inline]
        pub fn start(&self, i: u32) -> u32 {
            self.start_stated(i).min(self.v.source_len)
        }

        /// The node's end, held between its start and the source's end.
        #[inline]
        pub fn end(&self, i: u32) -> u32 {
            self.span(i).1
        }

        /// The node's start and end together.
        #[inline]
        pub fn span(&self, i: u32) -> (u32, u32) {
            let stated = self.start_stated(i);
            let start = stated.min(self.v.source_len);
            (start, stated.wrapping_add(self.length(i)).max(start).min(self.v.source_len))
        }

        /// The node's start given the node before's: its gap added, or its group's first start.
        #[inline]
        pub fn start_next(&self, i: u32, prev: u32) -> u32 {
            let (g, r) = self.group(i);
            if r == 0 {
                return u32::from_le_bytes(g[START..START + 4].try_into().unwrap());
            }
            let b = g[self.at(GAPS) + r];
            prev.wrapping_add(if b != ESCAPE { u32::from(b) } else { self.side(SIDE_GAPS, i) })
        }

        /// The node's place among its parent's named children (0 at the root), where the tape holds places
        /// (`columns[3]`), else `None`.
        #[inline]
        pub fn place(&self, i: u32) -> Option<u32> {
            if self.v.columns[3] == 0 || (!crate::TRUST_MAPPED && self.v.stride > GROUP) {
                return None;
            }
            let (g, r) = self.group(i);
            let p = g[self.at(PLACES) + r];
            if p < STEP_SAME {
                return Some(u32::from(p));
            }
            Some(self.place_far(i, g, r))
        }

        /// An escaped place, or a wide family's member's: the place of the node its step names, and its byte past 240.
        #[cold]
        #[inline(never)]
        fn place_far(&self, i: u32, g: &[u8; LINE], r: usize) -> u32 {
            let p = g[self.at(PLACES) + r];
            if p == ESCAPE {
                return self.side(SIDE_PLACES, i);
            }
            let sb = g[self.at(STEPS) + r];
            if sb < STEP_SAME || sb == ESCAPE {
                return 0;
            }
            let back = usize::from(sb - (STEP_SAME - 1));
            if back > r || back as u32 > i {
                return 0;
            }
            self.cell(PLACES, SIDE_PLACES, i - back as u32).wrapping_add(u32::from(p - STEP_SAME))
        }

        /// The node's parent, or `NONE` at the root: its step back, in its own group. A step that would not move back
        /// (none, or past the first node) is the root's (decision 0463).
        #[inline]
        pub fn parent(&self, i: u32) -> u32 {
            let (g, r) = self.group(i);
            let b = g[self.at(STEPS) + r];
            let (j, step) = if b < STEP_SAME { (i, u32::from(b)) } else { self.step_far(i, g, r) };
            if step == 0 || step > j { NONE } else { j - step }
        }

        /// Field `f`'s bytes of group line `g` as lanes, and the lane its first node's byte is in (a field that ends
        /// the line is loaded from the line's last 16 bytes).
        #[inline(always)]
        fn lanes(&self, g: &[u8; LINE], f: usize) -> (B16, u32) {
            let at = self.at(f);
            let from = at.min(LINE - 16);
            (B16::load(g, from), (at - from) as u32)
        }

        /// Nodes `from..to`'s parents in order, `f(node, parent)` (`NONE` at the root; AD-009): a group at a time,
        /// its steps checked for escapes in one vector compare, then each node less its step.
        #[inline]
        pub fn parents(&self, from: u32, to: u32, mut f: impl FnMut(u32, u32)) {
            let gs = self.v.stride;
            if !crate::TRUST_MAPPED && (gs == 0 || gs > GROUP_NO_PLACES) {
                return;
            }
            let mut i = from;
            while i < to {
                let (g, r) = self.group(i);
                let r = r as u32;
                let gb = i.saturating_sub(r);
                let hi = (to.saturating_sub(gb)).min(gs);
                if !crate::TRUST_MAPPED && hi <= r {
                    break;
                }
                let (v, sh) = self.lanes(g, STEPS);
                if (v.ge(STEP_SAME) >> sh) & span(r, hi) == 0 {
                    let steps = &g[self.at(STEPS)..];
                    for k in r..hi {
                        let (x, step) = (gb + k, u32::from(steps[k as usize]));
                        f(x, if step == 0 || step > x { NONE } else { x - step });
                    }
                } else {
                    for k in r..hi {
                        f(gb + k, self.parent(gb + k));
                    }
                }
                let next = gb.saturating_add(hi);
                if !crate::TRUST_MAPPED && next <= i {
                    break;
                }
                i = next;
            }
        }

        /// An escaped step's node and value, or a wide family's member's: the earlier node it names, and its step.
        #[cold]
        #[inline(never)]
        fn step_far(&self, i: u32, g: &[u8; LINE], r: usize) -> (u32, u32) {
            let b = g[self.at(STEPS) + r];
            let (j, b) = if b != ESCAPE {
                let back = usize::from(b - (STEP_SAME - 1));
                if back > r || back as u32 > i {
                    return (i, 0);
                }
                (i - back as u32, g[self.at(STEPS) + r - back])
            } else {
                (i, b)
            };
            if b >= STEP_SAME && b != ESCAPE {
                return (i, 0);
            }
            (j, if b != ESCAPE { u32::from(b) } else { self.side(SIDE_STEPS, j) })
        }
    }
}

/// A tape's presence in its home (decision 0434 §4, step 6), as its reads find it: its header's bytes, and where the
/// home's auxiliary index lies after it. The layout and its writer are `rerail_tape_format::f16::presence`'s.
pub mod presence {
    /// The header's bytes: four u32s (its kinds' words, its fields' words, its presences, its faults).
    pub const HEAD: usize = 16;

    /// Where a home's auxiliary index lies after the presence at `at` that ends at `end` (decision 0656): its bytes
    /// rounded up to 16, counted from the presence (a view's presence counts from its batch's block, not its home), as
    /// `<ukl/reads/aux_index_tape.h>`'s `ukl_aux_in_home` finds it.
    pub fn aux_at(at: usize, end: usize) -> usize {
        end.saturating_sub(at)
            .checked_next_multiple_of(16)
            .and_then(|d| at.checked_add(d))
            .unwrap_or(usize::MAX)
    }
}

/// Whether the tape's block `block` (its nodes `PART * block ..`; `NONE`: the whole document) has a node of kind
/// `kind`, by its presence (decision 0434 §4, step 6): 1 where the tape has none to tell by (one stored without
/// it), and the document's answer where its blocks' presences are not held.
pub fn has_kind(t: &[u8], v: &TapeView, block: u32, kind: u32) -> u32 {
    let at = v.presence;
    if at == 0 {
        return 1;
    }
    if !crate::TRUST_MAPPED && (at as usize).saturating_add(16) > t.len() {
        return 0;
    }
    let kinds = u32_at(t, at, 0);
    let word = kind >> 6;
    if word >= kinds {
        return 0;
    }
    let (fields, count) = (u32_at(t, at, 4), u32_at(t, at, 8));
    // The block's presence follows the document's; `NONE` + 1 is the document's (0).
    let next = block.wrapping_add(1);
    let index = if next < count { next } else { 0 };
    let k64 = (u64::from(index)
        .saturating_mul(u64::from(kinds) + u64::from(fields))
        .saturating_add(u64::from(word)))
        .saturating_mul(8)
        .saturating_add(16);
    if !crate::TRUST_MAPPED
        && (k64 > u64::from(u32::MAX) || u64::from(at).saturating_add(k64).saturating_add(8) > t.len() as u64)
    {
        return 0;
    }
    ((word_at(t, at, k64 as u32) >> (kind & 63)) & 1) as u32
}

/// Named node `node`'s place among its parent's named children (decision 0656 step 4), past comments or not
/// (`tape_place`, `tape_place_past_comments`): 0 for the first, and for the root; from the tape's auxiliary index in
/// its home after its presence, the last every-`K`-th named sibling at or before it (SIBLINGS), then the tape's
/// siblings stepped to it, each named one (past comments: that is no comment, COMMENTS) counted (NAMED). The CLIF's
/// steps (`rerail_clif::reads::place_by`), written directly; the one Rust read of a place, the host's view reads'
/// and the join program's. `parent`, `number` and `end_of` are the tape's reads, in its format. `NONE` for a tape
/// without presence, which no writer makes.
pub fn place(t: &[u8], v: &TapeView, node: u32, past_comments: bool, parent: impl Fn(u32) -> u32, number: impl Fn(u32) -> u32, end_of: impl Fn(u32) -> u32) -> u32 {
    use crate::view::aux::*;
    let presence = v.presence;
    if presence == 0 {
        return NONE;
    }
    let p = parent(node);
    if p == NONE {
        return 0;
    }
    // The index after the presence, its bytes rounded up to 16 (`f16::presence::aux_at`, `ukl_aux_in_home`).
    let field = |k: u32| u32_at(t, presence, k);
    let len = (u64::from(field(0)) + u64::from(field(4)))
        .saturating_mul(u64::from(field(8)))
        .saturating_mul(8)
        .saturating_add(u64::from(field(12)) * 4);
    let aux64 = u64::from(presence).saturating_add((len.saturating_add(16 + 15)) & !15);
    if aux64.saturating_add(32) > t.len() as u64 {
        return NONE;
    }
    let aux = aux64 as u32;
    if u32_at(t, aux, 0) != crate::aux::MAGIC {
        return NONE;
    }
    // Section `kind`'s offset from the index (0: none of its version), its directory searched (`aux_section`).
    let sec_count = u32_at(t, aux, 4) >> 16;
    let section = |kind: u16, version: u16| {
        let want = u32::from(kind) | u32::from(version) << 16;
        (0..sec_count)
            .map(|e| 32 + 16 * e)
            .take_while(|&d| (aux as usize).saturating_add(d as usize).saturating_add(16) <= t.len())
            .find(|&d| u32_at(t, aux, d) == want)
            .map_or(0, |d| u32_at(t, aux, d + 8))
    };
    let (sib, named) = (section(SIBLINGS, SIBLINGS_VERSION), section(NAMED, NAMED_VERSION));
    let comments = if past_comments { section(COMMENTS, COMMENTS_VERSION) } else { 0 };
    let avail_at = |off: u32| t.len().saturating_sub((aux as usize).saturating_add(off as usize));
    let sibs = aux.wrapping_add(sib);
    let n = if sib != 0 && avail_at(sib) >= 16 {
        let raw = u32_at(t, sibs, 0);
        if crate::TRUST_MAPPED { raw } else { raw.min(((avail_at(sib) - 16) / 8).min(u32::MAX as usize) as u32) }
    } else {
        0
    };
    // Entry `i`'s parent (`k` 0) or node (`k` 4).
    let pair = |i: u32, k: u32| u32_at(t, sibs, 16 + 8 * i + k);
    let lower_bound = |mut lo: u32, mut hi: u32, below: &dyn Fn(u32) -> bool| {
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if below(mid) { lo = mid + 1 } else { hi = mid }
        }
        lo
    };
    let first = lower_bound(0, n, &|m| pair(m, 0) < p);
    let past = lower_bound(first, n, &|m| pair(m, 0) < p.saturating_add(1));
    let lo = lower_bound(first, past, &|m| pair(m, 4) <= node);
    let found = lo != first;
    let from = if found { pair(lo - 1, 4) } else { p + 1 };
    let mut i = (lo - first).wrapping_mul(K);
    if past_comments && found && comments != 0 && avail_at(comments) >= 16 {
        let base = aux.wrapping_add(comments);
        let counts_off = u32_at(t, base, 8) as usize;
        let idx = (lo - 1) as usize;
        if lo - 1 < u32_at(t, base, 4)
            && (crate::TRUST_MAPPED || counts_off.saturating_add(idx.saturating_mul(4)).saturating_add(4) <= avail_at(comments))
        {
            i = i.wrapping_sub(u32_at(t, base, ((lo - 1) << 2).wrapping_add(counts_off as u32)));
        }
    }
    // Code `code`'s bit in the code bitmap of the section at `sec` (0 where it is missing or the code past it).
    let bit = |sec: u32, code: u32| {
        if sec == 0 || avail_at(sec) < 16 {
            return false;
        }
        let base = aux.wrapping_add(sec);
        let word = code >> 6;
        let words = u32_at(t, base, 0);
        let max_words = if crate::TRUST_MAPPED { words } else { words.min(((avail_at(sec) - 16) / 8).min(u32::MAX as usize) as u32) };
        word < max_words && (word_at(t, base, 16 + 8 * word) >> (code & 63)) & 1 != 0
    };
    let mut c = from;
    let target = node.min(v.nodes);
    while c < target {
        let code = number(c);
        i += u32::from(bit(named, code) && !(past_comments && bit(comments, code)));
        let next = end_of(c);
        if next <= c {
            break;
        }
        c = next;
    }
    i
}

/// LZ4's block format, `t[from..to]`, decoded into `dst[..len]`: the bytes decoded, `len` for a whole block. The one
/// decoder (decision 0353 step 4b): the CLIF's `tape_lz4` (`z_lz4`, the JIT's and the kernels'), written directly, the
/// same steps and the same stops. A length's extension bytes are read one a step while the block has them; a
/// sequence whose literals pass `len` or `to`, whose match has no offset, reaches before `dst` or passes `len`, ends
/// the decode where the sequence began writing.
pub fn lz4(t: &[u8], from: usize, to: usize, dst: &mut [u8], len: usize) -> usize {
    let (to, len) = (to.min(t.len()), len.min(dst.len()));
    // A length of `nibble`: 15 is followed by bytes added to it, the last under 255.
    let length = |nibble: u8, s: &mut usize| -> usize {
        let mut n = u32::from(nibble);
        if n == 15 {
            while *s < to {
                let b = t[*s];
                *s += 1;
                n = n.saturating_add(u32::from(b));
                if b != 255 {
                    break;
                }
            }
        }
        n as usize
    };
    let (mut s, mut d) = (from, 0);
    while s < to {
        let token = t[s];
        s += 1;
        let lit = length(token >> 4, &mut s);
        if lit > len - d || lit > to - s {
            return d;
        }
        dst[d..d + lit].copy_from_slice(&t[s..s + lit]);
        (s, d) = (s + lit, d + lit);
        // A match's two offset bytes, else the block's last literals ended it.
        if to - s < 2 {
            return d;
        }
        let off = usize::from(u16::from_le_bytes([t[s], t[s + 1]]));
        s += 2;
        let raw_m = length(token & 15, &mut s);
        if off == 0 || off > d || len - d < 4 || raw_m > len - d - 4 {
            return d;
        }
        let m = raw_m + 4;
        if off >= m {
            dst.copy_within(d - off..d - off + m, d);
        } else {
            // A match that overlaps its own output repeats the `off` bytes before it.
            for k in d..d + m {
                dst[k] = dst[k - off];
            }
        }
        d += m;
    }
    d
}
