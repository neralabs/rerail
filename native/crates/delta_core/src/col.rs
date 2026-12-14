//! Frozen integer columns' format and reads (moved from `rerail_blocks::col`, whose writers choose and pack them).
//!
//! - `CONST`: every value is `base`. No bytes.
//! - `PACK`: `v - base` in `bits` bits, packed into 64-bit words (frame of reference).
//! - `RUNS`: runs of equal values: each run's value (`v - base`, `bits` bits) and its first position (`rbits`).
//!   A sorted column with repeats, as a canonical order's leading column is.
//! - `LINE`: `v - (base + i * slope / 2^16)`, less `rmin`, in `bits` bits (MLDB's `Predictor`): a column that grows
//!   with its position, as ids in canonical order do.
//! - `GROUPS` (decision 0456 K2): groups of 128 values, each its own minimum (`bits` bits, less `base`) and width;
//!   a value is its group's minimum and its residual, packed at the group's width from the group's bit offset (each
//!   group's width and offset one `rbits`-bit entry). The random-access counterpart of a delta varint: a sorted id
//!   column's 128 values span a small range, and a group that crosses a document costs that group alone.
//!
//! - `DICT` (decision 0622 step 4, MLDB's table): the column's distinct values, sorted, each less `base` in `bits` bits
//!   (`runs`, `nruns` of them), and each row's index among them in `rbits` bits (`data`). A column of few values
//!   spread wide (atoms, kinds, a few documents' ids): its codes take the bits its count needs, not its range. Taken
//!   for a relation's sealed chunks only (`rerail_blocks::col::for_reads`), where it is smaller than every other encoding.
//!
//! Reads are arithmetic on the words: the same on a GPU, where a column is read for its bandwidth and the extra
//! instructions to decode it cost nothing.

use crate::flat::RelSpan;
use crate::structure;

pub const CONST: u32 = 0;
pub const PACK: u32 = 1;
pub const RUNS: u32 = 2;
pub const LINE: u32 = 3;
pub const GROUPS: u32 = 4;
pub const DICT: u32 = 5;

/// A `GROUPS` group's values, as a shift.
pub const GROUP_LOG: u32 = 7;
pub const GROUP: usize = 1 << GROUP_LOG;
/// Bits of a group's width in its entry (widths 0..=64), below its offset.
pub const WIDTH_BITS: u32 = 7;

/// The encodings' names, by tag.
pub const TAG_NAMES: [&str; 6] = ["const", "pack", "runs", "line", "groups", "dict"];

structure! {
    pub struct IntCol {
        pub tag: u32,
        /// Bits a value (or a run's value, or a residual) takes.
        pub bits: u32,
        pub n: u32,
        /// `RUNS`: bits a run's first position takes, and the run count.
        pub rbits: u32,
        pub nruns: u32,
        pub pad: u32,
        pub base: i64,
        /// `LINE`: the slope, in 1/65,536ths a row, and the residuals' minimum.
        pub slope: i64,
        pub rmin: i64,
        /// Packed values (one spare word at the end, so a read never branches on a word boundary).
        pub data: RelSpan<u64>,
        /// `RUNS`: packed first positions.
        pub runs: RelSpan<u64>,
    }
}

pub fn bits_for(range: u64) -> u32 {
    64 - range.leading_zeros()
}

#[inline]
pub fn read(words: &[u64], i: usize, bits: u32) -> u64 {
    if bits == 0 {
        return 0;
    }
    assert!(bits <= 64, "IntCol::read bits {bits} > 64");
    let bit = i.checked_mul(bits as usize).expect("IntCol::read bit offset overflow");
    let (w, sh) = (bit >> 6, bit & 63);
    let two = words[w] as u128 | (words[w + 1] as u128) << 64;
    let mask = if bits == 64 { u64::MAX } else { (1u64 << bits) - 1 };
    (two >> sh) as u64 & mask
}

/// Words `n` values of `bits` bits take, and the spare one.
pub fn words(n: usize, bits: u32) -> usize {
    n.checked_mul(bits as usize)
        .map(|b| b.div_ceil(64))
        .and_then(|w| w.checked_add(1))
        .expect("IntCol::words bit length overflow")
}

impl IntCol {
    #[inline]
    pub fn len(&self) -> usize {
        self.n as usize
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// The column resolved for reads: its fields and words loaded once.
    #[inline]
    pub fn dec(&self) -> Dec<'_> {
        Dec::of(Fields { tag: self.tag, bits: self.bits, rbits: self.rbits, n: self.n as usize, nruns: self.nruns as usize, base: self.base, slope: self.slope, rmin: self.rmin }, self.data.as_slice(), self.runs.as_slice())
    }

    #[inline]
    fn run_start(&self, k: usize) -> usize {
        read(self.runs.as_slice(), k, self.rbits) as usize
    }

    /// Values at places `at` into `out` (as `get` reads each), its kind matched once for them all.
    #[inline]
    pub fn gather(&self, at: &[u32], out: &mut [i64]) {
        debug_assert_eq!(at.len(), out.len());
        census::note(census::Read::Sealed(self, census::GATHER, at.len()));
        match self.tag {
            CONST => out.fill(self.base),
            PACK => {
                assert!((1..=64).contains(&self.bits), "IntCol PACK bits {} out of range", self.bits);
                let (d, bits, mask) = (self.data.as_slice(), self.bits, u64::MAX >> (64 - self.bits));
                if let Some(lo) = contiguous(at) {
                    unpack(d, lo as usize, bits, mask, self.base, out);
                    return;
                }
                for (o, &i) in out.iter_mut().zip(at) {
                    *o = self.base.wrapping_add(rd(d, i as usize, bits, mask) as i64);
                }
            }
            // A few places (a probe's candidates scattered over a relation's chunks come one or two to a chunk): each
            // read from the descriptor's fields (`get`), no `Dec` made for them.
            _ if at.len() <= 2 => out.iter_mut().zip(at).for_each(|(o, &i)| *o = self.get_any(i as usize)),
            _ => self.dec().gather(at, out),
        }
    }

    /// Value `i`, read from the descriptor's fields: no `Dec` made (a sealed chunk's read, decision 0622, is one of
    /// these per row read at random). A constant or packed column's read is inline at the caller; the others' are
    /// one call (`get_coded`). As one function of every encoding, each read set up the frame of the largest (six
    /// register pairs) and ran a `Dec` of the column for `RUNS`: in idc's trace, 3.7 s of samples (2026-11-27).
    #[inline(always)]
    pub fn get(&self, i: usize) -> i64 {
        census::note(census::Read::Sealed(self, census::SINGLE, 1));
        match self.tag {
            CONST => self.base,
            // PACK takes at least one bit.
            PACK => {
                assert!((1..=64).contains(&self.bits), "IntCol PACK bits {} out of range", self.bits);
                self.base.wrapping_add(rd(self.data.as_slice(), i, self.bits, u64::MAX >> (64 - self.bits)) as i64)
            }
            _ => self.get_coded(i),
        }
    }

    /// `get` of a column of runs, a line, groups or a dictionary, out of line: a reader's loop over a packed column
    /// keeps its one load and shift inlined, not a call a value.
    #[inline(never)]
    fn get_coded(&self, i: usize) -> i64 {
        self.get_any(i)
    }

    /// Values `lo..lo + out.len()` into `out`, in order, its kind resolved once for them all: a plain packing
    /// unpacked (`unpack`), the others decoded as a window (`Dec::fill`), not a `get` (and its call and its
    /// descriptor's fields) a value.
    #[inline]
    pub fn read_range(&self, lo: usize, out: &mut [i64]) {
        census::note(census::Read::Sealed(self, census::RANGE, out.len()));
        match self.tag {
            CONST => out.fill(self.base),
            PACK => {
                assert!((1..=64).contains(&self.bits), "IntCol PACK bits {} out of range", self.bits);
                unpack(self.data.as_slice(), lo, self.bits, u64::MAX >> (64 - self.bits), self.base, out)
            }
            _ => self.dec().fill(lo, out),
        }
    }

    /// `get` of any kind, inlined where it is called (a gather's few places, `gather`; `get_coded`).
    #[inline(always)]
    fn get_any(&self, i: usize) -> i64 {
        match self.tag {
            CONST => self.base,
            PACK => {
                assert!((1..=64).contains(&self.bits), "IntCol PACK bits {} out of range", self.bits);
                self.base.wrapping_add(rd(self.data.as_slice(), i, self.bits, u64::MAX >> (64 - self.bits)) as i64)
            }
            // The last run starting at or before `i` (run 0 starts at 0), read from the descriptor: a search of a
            // fixed number of halvings, each step's choice a select, not a branch (as a branch, each step's side was
            // the data's: half mispredicted). A column read at random has few runs (`RUNS_FOR_READS`).
            RUNS => {
                let (runs, rmask) = (self.runs.as_slice(), mask_of(self.rbits));
                let (mut at, mut len) = (0usize, self.nruns as usize);
                while len > 1 {
                    let half = len / 2;
                    let start = rd(runs, at + half, self.rbits, rmask) as usize;
                    at += half * usize::from(start <= i);
                    len -= half;
                }
                self.base.wrapping_add(rd(self.data.as_slice(), at, self.bits, mask_of(self.bits)) as i64)
            }
            LINE => {
                let r = if self.bits == 0 { 0 } else { rd(self.data.as_slice(), i, self.bits, mask_of(self.bits)) };
                let t = ((i as i128 * self.slope as i128) >> 16) as i64;
                self.base.wrapping_add(t).wrapping_add(self.rmin).wrapping_add(r as i64)
            }
            GROUPS => {
                let (runs, k) = (self.runs.as_slice(), i >> GROUP_LOG);
                let entries = words(self.nruns as usize, self.bits) * 64;
                let min = rd_bit(runs, k * self.bits as usize, mask_of(self.bits));
                let e = rd_bit(runs, entries + k * self.rbits as usize, mask_of(self.rbits));
                let w = (e & ((1 << WIDTH_BITS) - 1)) as u32;
                let r = rd_bit(self.data.as_slice(), (e >> WIDTH_BITS) as usize + (i & (GROUP - 1)) * w as usize, mask_of(w));
                self.base.wrapping_add(min as i64).wrapping_add(r as i64)
            }
            DICT => {
                let k = rd(self.data.as_slice(), i, self.rbits, mask_of(self.rbits));
                self.base.wrapping_add(rd(self.runs.as_slice(), k as usize, self.bits, mask_of(self.bits)) as i64)
            }
            _ => self.dec().get(i),
        }
    }

    /// Every value in order, decoded as it goes (a run's value once per run, not a search per row).
    pub fn for_each(&self, mut f: impl FnMut(i64)) {
        let n = self.len();
        match self.tag {
            CONST => (0..n).for_each(|_| f(self.base)),
            RUNS => {
                let d = self.data.as_slice();
                for k in 0..self.nruns as usize {
                    let end = if k + 1 < self.nruns as usize { self.run_start(k + 1) } else { n };
                    let v = self.base.wrapping_add(read(d, k, self.bits) as i64);
                    for _ in self.run_start(k)..end {
                        f(v);
                    }
                }
            }
            // Resolved once (`dec`), not per value as `get` resolves a grouped or lined column.
            _ => {
                let d = self.dec();
                (0..n).for_each(|i| f(d.get(i)))
            }
        }
    }

    /// The first position in `lo..hi` whose value is not less than `key`, the column sorted over that range.
    pub fn lower_bound(&self, lo: usize, hi: usize, key: i64) -> usize {
        census::note(census::Read::Sealed(self, census::SEARCH, 1));
        self.dec().lower_bound(lo, hi, key)
    }

    /// `lo..hi`'s positions whose value is `key`, the column sorted over that range.
    pub fn equal_range(&self, lo: usize, hi: usize, key: i64) -> (usize, usize) {
        census::note(census::Read::Sealed(self, census::SEARCH, 1));
        self.dec().equal_range(lo, hi, key)
    }

    pub fn bytes(&self) -> usize {
        (self.data.len() + self.runs.len()) * 8
    }

    pub fn tag_name(&self) -> &'static str {
        TAG_NAMES[self.tag as usize]
    }
}

/// The first of `at` when `at` is consecutive places (`at[j] == at[0] + j`): checked eight at a time, one compare of
/// all eight (a probe's candidates and a scan's rows mostly are).
#[inline(always)]
fn contiguous(at: &[u32]) -> Option<u32> {
    let (&lo, n) = (at.first()?, at.len());
    if n < 4 || at[n - 1].wrapping_sub(lo) as usize != n - 1 {
        return None;
    }
    let mut j = 0;
    while j + 8 <= n {
        let b: &[u32; 8] = at[j..j + 8].try_into().expect("eight places");
        let mut ok = true;
        for (x, &v) in b.iter().enumerate() {
            ok &= v.wrapping_sub(lo) as usize == j + x;
        }
        if !ok {
            return None;
        }
        j += 8;
    }
    at[j..].iter().enumerate().all(|(x, &v)| v.wrapping_sub(lo) as usize == j + x).then_some(lo)
}

/// Packed values `lo..lo + out.len()` (each `bits` wide, plus `base`) into `out`, in order: the bit position stepped,
/// not multiplied a value, two words read a value as `rd` reads them.
#[inline(always)]
fn unpack(words: &[u64], lo: usize, bits: u32, mask: u64, base: i64, out: &mut [i64]) {
    unpack_bits(words, lo * bits as usize, bits, mask, base, out);
}

/// Phase 6 (E14): delegates bit-packed decoding to `rerail_ukl_lanes::wide_ops::unpack_bits_i64`
/// (NEON, runtime AVX-512F, runtime AVX2, unaligned 1..=57-bit fast paths, and scalar fallback).
#[inline(always)]
fn unpack_bits(words: &[u64], bit: usize, bits: u32, mask: u64, base: i64, out: &mut [i64]) {
    rerail_ukl_lanes::wide_ops::unpack_bits_i64(words, bit, bits, mask, base, out);
}

/// Measurement aid: the columns' reads (a sealed chunk's, `IntCol`'s, and a chunk not sealed, `rows::ColDir`'s),
/// told to a hook its census sets (`rerail_blocks::col::reads`, which keeps them by chunk, relation and column). Only
/// with the `census` feature (the engine's test builds), and only while a hook is set: one relaxed load a read then;
/// nothing without the feature.
pub mod census {
    use super::IntCol;
    /// How the values were read (`rerail_blocks::col::reads::HOW`'s places).
    pub const SINGLE: usize = 0;
    pub const GATHER: usize = 1;
    pub const RANGE: usize = 3;
    pub const SEARCH: usize = 5;
    /// The kinds past the six tags: a chunk not sealed, 4 bytes, 4 bytes under key runs, 8 bytes.
    pub const RAW4: usize = 6;
    pub const RAW4_RUNS: usize = 7;
    pub const RAW8: usize = 8;

    /// A read, as the hook is told it.
    pub enum Read<'a> {
        /// A sealed chunk's values read: how (`SINGLE` ...), and how many.
        Sealed(&'a IntCol, usize, usize),
        /// A chunk not sealed of the column at this address (its `ColDir`), of a kind (`RAW4` ...): how, how many.
        Raw(usize, usize, usize, usize),
        /// A sealed chunk of the column at this address found, to be read.
        Via(usize),
    }
    /// The hook.
    pub type Hook = fn(Read<'_>);
    #[cfg(feature = "census")]
    // state: measurement (the census's hook while it counts; test builds only)
    static HOOK: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

    /// The hook every read tells from now on (`None`: none).
    pub fn set(hook: Option<Hook>) {
        #[cfg(feature = "census")]
        HOOK.store(hook.map_or(0, |h| h as usize), core::sync::atomic::Ordering::Relaxed);
        #[cfg(not(feature = "census"))]
        let _ = hook;
    }

    /// Read `r` told to the hook where one is set.
    #[inline(always)]
    pub fn note(r: Read<'_>) {
        #[cfg(feature = "census")]
        {
            let h = HOOK.load(core::sync::atomic::Ordering::Relaxed);
            if h != 0 {
                // SAFETY: a nonzero word is a `Hook` `set` stored.
                let f: Hook = unsafe { core::mem::transmute::<usize, Hook>(h) };
                f(r);
            }
        }
        #[cfg(not(feature = "census"))]
        let _ = r;
    }
}

/// Value `i` of `bits` bits (`mask` its mask, `bits > 0`) from packed words: two loads and two shifts, no branch.
#[inline(always)]
pub fn rd(words: &[u64], i: usize, bits: u32, mask: u64) -> u64 {
    let bit = if crate::TRUST_MAPPED {
        i * bits as usize
    } else {
        i.checked_mul(bits as usize).expect("IntCol::rd bit offset overflow")
    };
    let (w, sh) = (bit >> 6, (bit & 63) as u32);
    let (a, b) = if crate::TRUST_MAPPED {
        debug_assert!(w + 1 < words.len());
        // SAFETY: `trust-mapped` enabled; column's words end with a spare one.
        unsafe { (*words.get_unchecked(w), *words.get_unchecked(w + 1)) }
    } else {
        (words[w], words[w + 1])
    };
    // `b << 1 << (63 - sh)` is `b << (64 - sh)` without a shift by 64 when `sh` is 0.
    ((a >> sh) | ((b << 1) << (63 - sh))) & mask
}

/// The value of `mask`'s bits at bit `bit` of packed words: `rd` from a bit position.
#[inline(always)]
pub fn rd_bit(words: &[u64], bit: usize, mask: u64) -> u64 {
    let (w, sh) = (bit >> 6, (bit & 63) as u32);
    let (a, b) = if crate::TRUST_MAPPED {
        debug_assert!(w + 1 < words.len());
        // SAFETY: `trust-mapped` enabled; `GROUPS`' words end with spare words.
        unsafe { (*words.get_unchecked(w), *words.get_unchecked(w + 1)) }
    } else {
        (words[w], words[w + 1])
    };
    ((a >> sh) | ((b << 1) << (63 - sh))) & mask
}

/// The mask of `w` bits, `w` up to 64: no branch.
#[inline(always)]
pub fn mask_of(w: u32) -> u64 {
    if !crate::TRUST_MAPPED {
        assert!(w <= 64, "IntCol mask_of width {w} > 64");
    }
    ((1u128 << w) - 1) as u64
}

/// The first position in `lo..hi` whose value (`f`, non-decreasing) is not less than `key`. One guess by
/// interpolation between the ends, a gallop from it to bracket the answer, then a binary search of the bracket.
/// A sorted column of a packed block is near linear (keys, run values, leading columns, starts), so the guess
/// lands within a few positions and a search reads about six values where a binary one reads `log2 n`. A
/// skewed column costs at most about twice the binary search.
#[inline]
fn search(mut lo: usize, mut hi: usize, key: i64, f: impl Fn(usize) -> i64) -> usize {
    if hi - lo > 8 {
        let (a, b) = (f(lo), f(hi - 1));
        if key <= a {
            return lo;
        }
        if key > b {
            return hi;
        }
        // f(lo) < key <= f(hi - 1): the answer is in lo + 1..=hi - 1.
        let g = lo + ((key as i128 - a as i128) * (hi - 1 - lo) as i128 / (b as i128 - a as i128)) as usize;
        (lo, hi) = (lo + 1, hi - 1);
        let g = g.clamp(lo, hi);
        let mut step = 1;
        if f(g) < key {
            lo = g + 1;
            let mut p = g;
            while p + step < hi {
                let q = p + step;
                if f(q) < key {
                    (lo, p, step) = (q + 1, q, step << 1);
                } else {
                    hi = q;
                    break;
                }
            }
        } else {
            hi = g;
            let mut p = g;
            while p - lo >= step {
                let q = p - step;
                if f(q) >= key {
                    (hi, p, step) = (q, q, step << 1);
                } else {
                    lo = q + 1;
                    break;
                }
            }
        }
    }
    while lo < hi {
        let m = (lo + hi) / 2;
        if f(m) < key { lo = m + 1 } else { hi = m }
    }
    lo
}

/// The end of `key`'s positions from `a` (whose value is `key`) in `a..hi`: a gallop, then a binary search.
#[inline]
fn upper_from(a: usize, hi: usize, key: i64, f: impl Fn(usize) -> i64) -> usize {
    let (mut lo, mut end, mut p, mut step) = (a + 1, hi, a, 1);
    while p + step < hi {
        let q = p + step;
        if f(q) == key {
            (lo, p, step) = (q + 1, q, step << 1);
        } else {
            end = q;
            break;
        }
    }
    while lo < end {
        let m = (lo + end) / 2;
        if f(m) == key { lo = m + 1 } else { end = m }
    }
    lo
}

/// An `IntCol` resolved for reads: its descriptor's fields and its words' slices loaded once, so a probe's reads
/// are arithmetic on registers (a descriptor's spans are atomics, which a compiler does not merge).
#[derive(Clone, Copy)]
pub struct Dec<'a> {
    pub tag: u32,
    pub bits: u32,
    pub mask: u64,
    pub rbits: u32,
    pub rmask: u64,
    pub n: usize,
    pub nruns: usize,
    /// `GROUPS`: the bit where the groups' entries start in `runs`, past their minima.
    pub entries: usize,
    pub base: i64,
    pub slope: i64,
    pub rmin: i64,
    pub data: &'a [u64],
    pub runs: &'a [u64],
}

/// An encoding's fields, wherever its descriptor keeps them (an `IntCol`'s, or a flat `IntTable`'s body).
#[derive(Clone, Copy, Debug)]
pub struct Fields {
    pub tag: u32,
    pub bits: u32,
    pub rbits: u32,
    pub n: usize,
    pub nruns: usize,
    pub base: i64,
    pub slope: i64,
    pub rmin: i64,
}

impl<'a> Dec<'a> {
    /// An encoding resolved for reads from its fields and its words.
    #[inline]
    pub fn of(f: Fields, data: &'a [u64], runs: &'a [u64]) -> Dec<'a> {
        let mask = |b: u32| {
            assert!(b <= 64, "IntCol::Dec bit width {b} > 64");
            if b == 0 { 0 } else if b == 64 { u64::MAX } else { (1u64 << b) - 1 }
        };
        let entries = if f.tag == GROUPS {
            words(f.nruns, f.bits).checked_mul(64).expect("IntCol::Dec entries bit offset overflow")
        } else {
            0
        };
        Dec {
            tag: f.tag,
            bits: f.bits,
            mask: mask(f.bits),
            rbits: f.rbits,
            rmask: mask(f.rbits),
            n: f.n,
            nruns: f.nruns,
            entries,
            base: f.base,
            slope: f.slope,
            rmin: f.rmin,
            data,
            runs,
        }
    }
}

impl Dec<'_> {
    #[inline]
    pub fn len(&self) -> usize {
        self.n
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// Packed value `k` (a value of `PACK`, a run's value of `RUNS`).
    #[inline(always)]
    fn val(&self, k: usize) -> i64 {
        self.base.wrapping_add(rd(self.data, k, self.bits, self.mask) as i64)
    }

    /// `LINE`'s value `i`: the line, its residuals' minimum and the residual, exact modulo 2^64.
    #[inline(always)]
    fn on_line(&self, i: usize) -> i64 {
        let r = if self.bits == 0 { 0 } else { rd(self.data, i, self.bits, self.mask) };
        let t = ((i as i128 * self.slope as i128) >> 16) as i64;
        self.base.wrapping_add(t).wrapping_add(self.rmin).wrapping_add(r as i64)
    }

    /// `GROUPS`' value `i`: its group's minimum, then its residual at the group's width from the group's offset.
    #[inline(always)]
    fn grp(&self, i: usize) -> i64 {
        let k = i >> GROUP_LOG;
        let min = rd_bit(self.runs, k * self.bits as usize, self.mask);
        let e = rd_bit(self.runs, self.entries + k * self.rbits as usize, self.rmask);
        let w = (e & ((1 << WIDTH_BITS) - 1)) as u32;
        let r = rd_bit(self.data, (e >> WIDTH_BITS) as usize + (i & (GROUP - 1)) * w as usize, mask_of(w));
        self.base.wrapping_add(min as i64).wrapping_add(r as i64)
    }

    /// `DICT`'s value `i`: its index among the sorted distinct values, then that value.
    #[inline(always)]
    fn dct(&self, i: usize) -> i64 {
        let k = rd(self.data, i, self.rbits, self.rmask) as usize;
        self.base.wrapping_add(rd(self.runs, k, self.bits, self.mask) as i64)
    }

    /// Run `k`'s first position (`n` past the last run).
    #[inline(always)]
    fn start(&self, k: usize) -> usize {
        if k >= self.nruns { self.n } else { rd(self.runs, k, self.rbits, self.rmask) as usize }
    }

    /// The run holding position `i`.
    #[inline]
    fn run_of(&self, i: usize) -> usize {
        let (mut lo, mut hi) = (0usize, self.nruns);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if self.start(mid) <= i { lo = mid } else { hi = mid }
        }
        lo
    }

    /// The runs `lo..hi` covers.
    #[inline]
    fn runs_over(&self, lo: usize, hi: usize) -> (usize, usize) {
        let a = if lo == 0 { 0 } else { self.run_of(lo) };
        let b = if hi >= self.n { self.nruns } else { self.run_of(hi - 1) + 1 };
        (a, b)
    }

    #[inline]
    pub fn get(&self, i: usize) -> i64 {
        match self.tag {
            CONST => self.base,
            PACK => self.val(i),
            RUNS => self.val(self.run_of(i)),
            GROUPS => self.grp(i),
            DICT => self.dct(i),
            _ => self.on_line(i),
        }
    }

    /// Values at places `at` into `out`, its kind matched once for them all. A run (`RUNS`) or group (`GROUPS`) read
    /// is kept while the places stay in it, as a probe's candidates do (ascending, often in one run or group): its
    /// search or its entry's words read once for them, not per value.
    pub fn gather(&self, at: &[u32], out: &mut [i64]) {
        match self.tag {
            CONST => out.fill(self.base),
            PACK => match contiguous(at) {
                Some(lo) => unpack(self.data, lo as usize, self.bits, self.mask, self.base, out),
                None => out.iter_mut().zip(at).for_each(|(o, &i)| *o = self.val(i as usize)),
            },
            RUNS => {
                let (mut lo, mut hi, mut v) = (1usize, 0usize, 0i64);
                for (o, &i) in out.iter_mut().zip(at) {
                    let i = i as usize;
                    if !(lo..hi).contains(&i) {
                        let k = self.run_of(i);
                        (lo, hi, v) = (self.start(k), self.start(k + 1), self.val(k));
                    }
                    *o = v;
                }
            }
            GROUPS => {
                let (mut g, mut min, mut off, mut w) = (usize::MAX, 0i64, 0usize, 0u32);
                for (o, &i) in out.iter_mut().zip(at) {
                    let i = i as usize;
                    if i >> GROUP_LOG != g {
                        g = i >> GROUP_LOG;
                        min = self.base.wrapping_add(rd_bit(self.runs, g * self.bits as usize, self.mask) as i64);
                        let e = rd_bit(self.runs, self.entries + g * self.rbits as usize, self.rmask);
                        (off, w) = ((e >> WIDTH_BITS) as usize, (e & ((1 << WIDTH_BITS) - 1)) as u32);
                    }
                    *o = min.wrapping_add(rd_bit(self.data, off + (i & (GROUP - 1)) * w as usize, mask_of(w)) as i64);
                }
            }
            DICT => out.iter_mut().zip(at).for_each(|(o, &i)| *o = self.dct(i as usize)),
            _ => out.iter_mut().zip(at).for_each(|(o, &i)| *o = self.on_line(i as usize)),
        }
    }

    /// Values `lo..lo + out.len()` into `out`, in order: a run's value once per run, its first run found by one
    /// search (`get` searches for each value's).
    pub fn fill(&self, lo: usize, out: &mut [i64]) {
        match self.tag {
            CONST => out.fill(self.base),
            PACK => unpack(self.data, lo, self.bits, self.mask, self.base, out),
            RUNS => {
                let (mut k, mut i) = (if lo == 0 { 0 } else { self.run_of(lo) }, 0);
                while i < out.len() {
                    let end = self.start(k + 1).min(lo + out.len()) - lo;
                    out[i..end].fill(self.val(k));
                    (i, k) = (end, k + 1);
                }
            }
            // A group at a time: its minimum and entry read once, its residuals unpacked at its width.
            GROUPS => {
                let mut i = 0;
                while i < out.len() {
                    let at = lo + i;
                    let k = at >> GROUP_LOG;
                    let end = ((k + 1) << GROUP_LOG).min(lo + out.len()) - lo;
                    let min = rd_bit(self.runs, k * self.bits as usize, self.mask);
                    let e = rd_bit(self.runs, self.entries + k * self.rbits as usize, self.rmask);
                    let w = (e & ((1 << WIDTH_BITS) - 1)) as u32;
                    let base = self.base.wrapping_add(min as i64);
                    let o = &mut out[i..end];
                    if w == 0 {
                        o.fill(base);
                    } else {
                        unpack_bits(self.data, (e >> WIDTH_BITS) as usize + (at & (GROUP - 1)) * w as usize, w, mask_of(w), base, o);
                    }
                    i = end;
                }
            }
            // The indices unpacked, then each the distinct value it names.
            DICT => {
                unpack(self.data, lo, self.rbits, self.rmask, 0, out);
                for o in out.iter_mut() {
                    *o = self.base.wrapping_add(rd(self.runs, *o as usize, self.bits, self.mask) as i64);
                }
            }
            // The residuals unpacked, then the line added: in 64 bits where the last position's fits there.
            _ => {
                let end = (lo + out.len()) as i128 * self.slope as i128;
                if end.abs() >= 1 << 62 {
                    out.iter_mut().enumerate().for_each(|(j, o)| *o = self.on_line(lo + j));
                    return;
                }
                let add = self.base.wrapping_add(self.rmin);
                if self.bits == 0 {
                    out.fill(0);
                } else {
                    unpack(self.data, lo, self.bits, self.mask, 0, out);
                }
                for (j, o) in out.iter_mut().enumerate() {
                    *o = o.wrapping_add(add).wrapping_add(((lo + j) as i64 * self.slope) >> 16);
                }
            }
        }
    }

    /// The first position in `lo..hi` whose value is not less than `key`, the column sorted over that range.
    #[inline]
    pub fn lower_bound(&self, lo: usize, hi: usize, key: i64) -> usize {
        if lo >= hi {
            return lo;
        }
        match self.tag {
            CONST => if self.base < key { hi } else { lo },
            PACK => search(lo, hi, key, |i| self.val(i)),
            RUNS => {
                // A run at a time: the search reads the runs' values, not the rows.
                let (a, b) = self.runs_over(lo, hi);
                self.start(search(a, b, key, |k| self.val(k))).clamp(lo, hi)
            }
            GROUPS => search(lo, hi, key, |i| self.grp(i)),
            DICT => search(lo, hi, key, |i| self.dct(i)),
            _ => search(lo, hi, key, |i| self.on_line(i)),
        }
    }

    /// `lo..hi`'s positions whose value is `key`, the column sorted over that range: one search, and the end
    /// found from the start (a run's end, or a gallop over a key's few rows).
    #[inline]
    pub fn equal_range(&self, lo: usize, hi: usize, key: i64) -> (usize, usize) {
        if lo >= hi {
            return (lo, lo);
        }
        match self.tag {
            CONST => {
                let p = self.lower_bound(lo, hi, key);
                if self.base == key { (lo, hi) } else { (p, p) }
            }
            PACK => {
                let a = search(lo, hi, key, |i| self.val(i));
                if a == hi || self.val(a) != key { (a, a) } else { (a, upper_from(a, hi, key, |i| self.val(i))) }
            }
            RUNS => {
                let (ra, rb) = self.runs_over(lo, hi);
                let r = search(ra, rb, key, |k| self.val(k));
                let at = self.start(r).clamp(lo, hi);
                if r == rb || self.val(r) != key { (at, at) } else { (at, self.start(r + 1).min(hi)) }
            }
            GROUPS => {
                let a = search(lo, hi, key, |i| self.grp(i));
                if a == hi || self.grp(a) != key { (a, a) } else { (a, upper_from(a, hi, key, |i| self.grp(i))) }
            }
            DICT => {
                let a = search(lo, hi, key, |i| self.dct(i));
                if a == hi || self.dct(a) != key { (a, a) } else { (a, upper_from(a, hi, key, |i| self.dct(i))) }
            }
            _ => {
                let a = search(lo, hi, key, |i| self.on_line(i));
                if a == hi || self.on_line(a) != key { (a, a) } else { (a, upper_from(a, hi, key, |i| self.on_line(i))) }
            }
        }
    }
}

#[cfg(test)]
mod unpack_tests {
    extern crate std;
    use super::*;
    use std::vec;

    fn unpack_scalar_ref(words: &[u64], mut bit: usize, bits: u32, mask: u64, base: i64, out: &mut [i64]) {
        for o in out.iter_mut() {
            let (w, sh) = (bit >> 6, (bit & 63) as u32);
            let (a, b) = (words[w], words[w + 1]);
            *o = base.wrapping_add((((a >> sh) | ((b << 1) << (63 - sh))) & mask) as i64);
            bit += bits as usize;
        }
    }

    #[test]
    fn simd_unpack_bits_matches_scalar_all_widths_and_bench() {
        // Deterministic pseudo-random packed bit stream with trailing spare word.
        let n_words = 2048usize;
        let words: std::vec::Vec<u64> = (0..n_words)
            .map(|i| (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xA5A5_5A5A_1234_5678)
            .collect();
        for bits in 0u32..=64 {
            let mask = if bits == 0 { 0 } else if bits == 64 { u64::MAX } else { (1u64 << bits) - 1 };
            for &bit_off in &[0usize, 1, 3, 7, 8, 13, 31, 63] {
                for &len in &[0usize, 1, 3, 4, 7, 8, 15, 16, 33, 129] {
                    let base = if (bits + len as u32) & 1 == 0 { -1_000_000_007i64 } else { 42i64 };
                    let mut got = vec![0i64; len];
                    let mut want = vec![0i64; len];
                    unpack_bits(&words, bit_off, bits, mask, base, &mut got);
                    unpack_scalar_ref(&words, bit_off, bits, mask, base, &mut want);
                    assert_eq!(got, want, "unpack_bits mismatch bits={bits} off={bit_off} len={len}");
                }
            }
        }
        // Benchmark 1024-row unpack across representative widths (8, 12, 16, 20, 32).
        for &bits in &[8u32, 12, 16, 20, 32] {
            let mask = if bits == 64 { u64::MAX } else { (1u64 << bits) - 1 };
            let mut out = vec![0i64; 1024];
            let iters = 20_000usize;
            let t0 = std::time::Instant::now();
            for _ in 0..iters {
                unpack_scalar_ref(core::hint::black_box(&words), 0, bits, mask, 1000, &mut out);
                core::hint::black_box(&out);
            }
            let dt_sc = t0.elapsed().as_secs_f64();
            let t1 = std::time::Instant::now();
            for _ in 0..iters {
                unpack_bits(core::hint::black_box(&words), 0, bits, mask, 1000, &mut out);
                core::hint::black_box(&out);
            }
            let dt_hw = t1.elapsed().as_secs_f64();
            let gv_sc = (1024.0 * iters as f64) / dt_sc / 1e9;
            let gv_hw = (1024.0 * iters as f64) / dt_hw / 1e9;
            std::eprintln!("BENCH [E14 IntCol unpack_bits {bits:2}b] hw={gv_hw:.2} Gvals/s vs scalar={gv_sc:.2} Gvals/s ({:.2}x)", dt_sc / dt_hw);
        }
    }
}

