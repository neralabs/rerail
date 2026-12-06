//! The relation reads at `N` lanes: each a function of vectors, `N` rows or keys an operation, no call in it and none
//! per lane. They are `relation.h`'s reads (decision 0310's, written once in CLIF) in `std::simd`'s interface
//! (`rerail_simd` until it is stable), field for field; `tests` holds each to the compiled scalar read on every row
//! of a relation of many chunks, a frozen base, a delta's own rows and a chain of continuations. A relation (its descriptor `d`) and a column are
//! the same in every lane, as a join step reads one relation; rows, keys and hashes are each lane's.
//!
//! # Safety
//!
//! Each `unsafe` read takes `d`, a relation's descriptor (a filter's, for `bloom_may`; a column's directory, for
//! `col_get`) in a block mapped for the read, and rows or places within what it holds, as its compiled read does.
#![allow(unsafe_op_in_unsafe_fn, clippy::missing_safety_doc)]

use rerail_simd::prelude::*;
use rerail_simd::{LaneCount, SupportedLaneCount};

/// `N` rows, counts or 32-bit values.
pub type R<const N: usize> = Simd<u32, N>;
/// `N` 64-bit values or hashes.
pub type V<const N: usize> = Simd<u64, N>;
/// A mask of `N` lanes.
pub type M<const N: usize> = Mask<i32, N>;
/// `N` addresses.
pub type P<const N: usize> = Simd<*const u8, N>;

#[inline(always)]
fn s32<const N: usize>(x: u32) -> R<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    Simd::splat(x)
}
#[inline(always)]
fn s64<const N: usize>(x: u64) -> V<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    Simd::splat(x)
}

/// The word at each lane's address.
#[inline(always)]
unsafe fn gather32<const N: usize>(a: P<N>) -> R<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    Simd::gather_ptr(a.cast::<u32>())
}
/// The double word at each lane's address.
#[inline(always)]
unsafe fn gather64<const N: usize>(a: P<N>) -> V<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    Simd::gather_ptr(a.cast::<u64>())
}
/// The double word at `base + (ix << s)` for each lane: uses hardware AVX-512/AVX2 gathers when
/// `s <= 3` and all indices fit in signed `i32` (`< 2^31`), else scalar `ldr x, [base, w, uxtw #s]`.
#[inline(always)]
pub unsafe fn gather64_ix<const N: usize>(base: *const u8, ix: R<N>, s: u32) -> V<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    #[cfg(target_arch = "x86_64")]
    if s <= 3 && (N == 4 || N == 8 || N == 16) && !ix.simd_ge(s32(0x8000_0000)).any() {
        if N >= 8 && rerail_ukl_lanes::x86::avx512() {
            let mut out = [0u64; N];
            let ix_arr = ix.to_array();
            unsafe { x86_hw::gather64_avx512(base, ix_arr.as_ptr(), out.as_mut_ptr(), N, s) };
            return Simd::from_array(out);
        }
        if rerail_ukl_lanes::x86::avx2() {
            let mut out = [0u64; N];
            let ix_arr = ix.to_array();
            unsafe { x86_hw::gather64_avx2(base, ix_arr.as_ptr(), out.as_mut_ptr(), N, s) };
            return Simd::from_array(out);
        }
    }
    let ix = ix.to_array();
    let mut v = [0u64; N];
    for (v, &i) in v.iter_mut().zip(&ix) {
        *v = base.wrapping_add((i as usize) << s).cast::<u64>().read_unaligned();
    }
    Simd::from_array(v)
}
/// The word at `base + (ix << s)` for each lane: uses hardware AVX-512/AVX2/SVE2 gathers where
/// available (`s <= 3` on x86-64, `s == 2` on SVE2), else scalar `ldr`.
#[inline(always)]
pub unsafe fn gather32_ix<const N: usize>(base: *const u8, ix: R<N>, s: u32) -> R<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    #[cfg(target_arch = "x86_64")]
    if s <= 3 && (N == 8 || N == 16) && !ix.simd_ge(s32(0x8000_0000)).any() {
        if N == 16 && rerail_ukl_lanes::x86::avx512() {
            let mut out = [0u32; N];
            let ix_arr = ix.to_array();
            unsafe { x86_hw::gather32_avx512(base, ix_arr.as_ptr(), out.as_mut_ptr(), N, s) };
            return Simd::from_array(out);
        }
        if rerail_ukl_lanes::x86::avx2() {
            let mut out = [0u32; N];
            let ix_arr = ix.to_array();
            unsafe { x86_hw::gather32_avx2(base, ix_arr.as_ptr(), out.as_mut_ptr(), N, s) };
            return Simd::from_array(out);
        }
    }
    #[cfg(target_arch = "aarch64")]
    if s == 2 && (N == 4 || N == 8 || N == 16) && rerail_ukl_lanes::sve2::available() {
        use core::arch::aarch64::{vdupq_n_u32, vld1q_u32, vst1q_u32};
        let mut out = [0u32; N];
        let ix_arr = ix.to_array();
        let all_on = unsafe { vdupq_n_u32(u32::MAX) };
        for c in 0..N / 4 {
            let vix = unsafe { vld1q_u32(ix_arr.as_ptr().add(4 * c)) };
            let r = unsafe { rerail_ukl_lanes::sve2::gather_u32(base.cast::<u32>(), vix, all_on) };
            unsafe { vst1q_u32(out.as_mut_ptr().add(4 * c), r) };
        }
        return Simd::from_array(out);
    }
    let ix = ix.to_array();
    let mut v = [0u32; N];
    for (v, &i) in v.iter_mut().zip(&ix) {
        *v = base.wrapping_add((i as usize) << s).cast::<u32>().read_unaligned();
    }
    Simd::from_array(v)
}
/// Each lane of `v` whose bit of `on` is set written at `base + (ix << s)`, in lane order; uses
/// AVX-512 `vpscatterdq` when available (`s <= 3`, `ix < 2^31`), else branchless scalar writes.
#[inline(always)]
pub unsafe fn scatter64_ix<const N: usize>(v: V<N>, base: *mut u8, ix: R<N>, s: u32, on: u64)
where
    LaneCount<N>: SupportedLaneCount,
{
    #[cfg(target_arch = "x86_64")]
    if s <= 3 && (N == 8 || N == 16) && !ix.simd_ge(s32(0x8000_0000)).any() && rerail_ukl_lanes::x86::avx512() {
        let (v_arr, ix_arr) = (v.to_array(), ix.to_array());
        unsafe { x86_hw::scatter64_avx512(base, ix_arr.as_ptr(), v_arr.as_ptr(), N, s, on) };
        return;
    }
    let (v, ix) = (v.to_array(), ix.to_array());
    let mut sink = 0u64;
    for i in 0..N {
        let p = core::hint::select_unpredictable(on >> i & 1 != 0, base.wrapping_add((ix[i] as usize) << s).cast::<u64>(), &raw mut sink);
        p.write_unaligned(v[i]);
    }
}

#[cfg(target_arch = "x86_64")]
mod x86_hw {
    use core::arch::x86_64::*;

    #[target_feature(enable = "avx2")]
    pub unsafe fn gather32_avx2(base: *const u8, ix: *const u32, out: *mut u32, n: usize, s: u32) {
        let mut i = 0;
        while i + 8 <= n {
            let vi = _mm256_loadu_si256(ix.add(i).cast());
            let r = match s {
                0 => _mm256_i32gather_epi32::<1>(base.cast(), vi),
                1 => _mm256_i32gather_epi32::<2>(base.cast(), vi),
                2 => _mm256_i32gather_epi32::<4>(base.cast(), vi),
                _ => _mm256_i32gather_epi32::<8>(base.cast(), vi),
            };
            _mm256_storeu_si256(out.add(i).cast(), r);
            i += 8;
        }
    }

    #[target_feature(enable = "avx512f")]
    pub unsafe fn gather32_avx512(base: *const u8, ix: *const u32, out: *mut u32, n: usize, s: u32) {
        let mut i = 0;
        while i + 16 <= n {
            let vi = _mm512_loadu_si512(ix.add(i).cast());
            let r = match s {
                0 => _mm512_i32gather_epi32::<1>(vi, base.cast()),
                1 => _mm512_i32gather_epi32::<2>(vi, base.cast()),
                2 => _mm512_i32gather_epi32::<4>(vi, base.cast()),
                _ => _mm512_i32gather_epi32::<8>(vi, base.cast()),
            };
            _mm512_storeu_si512(out.add(i).cast(), r);
            i += 16;
        }
    }

    #[target_feature(enable = "avx2")]
    pub unsafe fn gather64_avx2(base: *const u8, ix: *const u32, out: *mut u64, n: usize, s: u32) {
        let mut i = 0;
        while i + 4 <= n {
            let vi = _mm_loadu_si128(ix.add(i).cast());
            let r = match s {
                0 => _mm256_i32gather_epi64::<1>(base.cast(), vi),
                1 => _mm256_i32gather_epi64::<2>(base.cast(), vi),
                2 => _mm256_i32gather_epi64::<4>(base.cast(), vi),
                _ => _mm256_i32gather_epi64::<8>(base.cast(), vi),
            };
            _mm256_storeu_si256(out.add(i).cast(), r);
            i += 4;
        }
    }

    #[target_feature(enable = "avx512f")]
    pub unsafe fn gather64_avx512(base: *const u8, ix: *const u32, out: *mut u64, n: usize, s: u32) {
        let mut i = 0;
        while i + 8 <= n {
            let vi = _mm256_loadu_si256(ix.add(i).cast());
            let r = match s {
                0 => _mm512_i32gather_epi64::<1>(vi, base.cast()),
                1 => _mm512_i32gather_epi64::<2>(vi, base.cast()),
                2 => _mm512_i32gather_epi64::<4>(vi, base.cast()),
                _ => _mm512_i32gather_epi64::<8>(vi, base.cast()),
            };
            _mm512_storeu_si512(out.add(i).cast(), r);
            i += 8;
        }
    }

    #[target_feature(enable = "avx512f")]
    pub unsafe fn scatter64_avx512(base: *mut u8, ix: *const u32, v: *const u64, n: usize, s: u32, on: u64) {
        let mut i = 0;
        while i + 8 <= n {
            let k = ((on >> i) & 0xFF) as __mmask8;
            if k != 0 {
                let vi = _mm256_loadu_si256(ix.add(i).cast());
                let vv = _mm512_loadu_si512(v.add(i).cast());
                match s {
                    0 => _mm512_mask_i32scatter_epi64::<1>(base.cast(), k, vi, vv),
                    1 => _mm512_mask_i32scatter_epi64::<2>(base.cast(), k, vi, vv),
                    2 => _mm512_mask_i32scatter_epi64::<4>(base.cast(), k, vi, vv),
                    _ => _mm512_mask_i32scatter_epi64::<8>(base.cast(), k, vi, vv),
                }
            }
            i += 8;
        }
    }
}

/// `p + u * k` as each lane's address.
#[inline(always)]
fn at<const N: usize>(p: *const u8, u: R<N>, k: u32) -> P<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    Simd::splat(p).wrapping_add((u.cast::<u64>() * s64(k as u64)).cast::<usize>())
}

#[inline(always)]
unsafe fn r64(p: *const u8, o: u64) -> u64 {
    p.wrapping_add(o as usize).cast::<u64>().read_unaligned()
}
#[inline(always)]
unsafe fn r32(p: *const u8, o: u64) -> u32 {
    p.wrapping_add(o as usize).cast::<u32>().read_unaligned()
}
/// The address a floor span (`RelSpan<T>`, decision 0736 flat 9) at `p + o` names, `align` being `T`'s alignment: its
/// 32-bit offset counts `align`s from its own place rounded down to one (the CLIF's `follow_rel`).
#[inline(always)]
unsafe fn follow(p: *const u8, o: u64, align: usize) -> *const u8 {
    let field = p.wrapping_add(o as usize);
    let units = field.cast::<i32>().read_unaligned() as isize;
    field.wrapping_sub(field as usize & (align - 1)).wrapping_offset(units * align as isize)
}

/// A floor span's length (its u32 after the offset).
#[inline(always)]
unsafe fn span_len(p: *const u8, o: u64) -> u32 {
    r32(p, o + 4)
}

use core::mem::{align_of, offset_of, size_of};
use rerail_delta_core::bloom::Bloom;
use rerail_delta_core::col::IntCol;
use rerail_delta_core::relation::{Index, Relation};
use rerail_delta_core::rows::{ColDir, Rows};

const BLOOM_WORDS: u64 = offset_of!(Bloom, words) as u64;
pub(crate) const REL_ROWS: u64 = offset_of!(Relation, rows) as u64;
const REL_DEAD: u64 = offset_of!(Relation, dead) as u64;
const COL_SIZE: usize = size_of::<ColDir>();
const COL_RUNS: u64 = offset_of!(ColDir, runs) as u64;
const COL_CHUNK: u64 = offset_of!(ColDir, chunk) as u64;
const ROWS_MIN_LOG: u64 = offset_of!(Rows, min_log) as u64;
const ROWS_COLS: u64 = offset_of!(Rows, cols) as u64;
/// A 4-byte column's `runs` that says its values are signed (`rows::SIGNED`): its high bits the low bits' sign.
const SIGNED: u32 = rerail_delta_core::rows::SIGNED as u32;
const _: () = assert!(
    offset_of!(IntCol, tag) == 0 && offset_of!(IntCol, bits) == 4 && offset_of!(IntCol, rbits) == 12 && offset_of!(IntCol, nruns) == 16
        && offset_of!(IntCol, base) == 24 && offset_of!(IntCol, slope) == 32 && offset_of!(IntCol, rmin) == 40
);

/// `clif_rel_key_mix`: a key hash `h` mixed with value `v`.
#[inline(always)]
pub fn key_mix<const N: usize>(h: V<N>, v: V<N>) -> V<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    // `rerail_blocks::mix`, in 32-bit lanes: two independent multiplies, no 64-bit one.
    let hv = h ^ v;
    let (x, y) = (hv.cast::<u32>(), (hv >> s64(32)).cast::<u32>());
    let turn = |z: R<N>| (z << s32(16)) | (z >> s32(16));
    let a = (x ^ turn(y)) * s32(0x9E37_79B1);
    let b = (y ^ turn(x)) * s32(0x85EB_CA77);
    let (a, b) = (a ^ (a >> s32(15)), b ^ (b >> s32(13)));
    joined(a ^ (b >> s32(16)), b ^ (a >> s32(16)))
}

pub use rerail_ukl_lanes::wide_ops::{key_mix_at_u16_slice, key_mix_const_slice, key_mix_slice};

/// `clif_bloom_hash` of each lane's key, as its low and high halves (the probe's bits, then its word's choice).
#[inline(always)]
pub fn bloom_hash<const N: usize>(key: V<N>) -> (R<N>, R<N>)
where
    LaneCount<N>: SupportedLaneCount,
{
    let (lo, hi) = (key.cast::<u32>(), (key >> s64(32)).cast::<u32>());
    let v6 = lo ^ (hi * s32(18446744072069020081u64 as u32));
    let v8 = v6 ^ (v6 >> s32(16));
    let v9 = v8 * s32(18446744071661406827u64 as u32);
    let v11 = v9 ^ (v9 >> s32(13));
    let v12 = v11 * s32(18446744072681074229u64 as u32);
    let v14 = v12 ^ (v12 >> s32(16));
    let v15 = v14 * s32(668265263);
    (v14, v15 ^ (v15 >> s32(15)))
}

/// The hash `(lo, hi)` as one 64-bit lane each.
#[inline(always)]
pub fn joined<const N: usize>(lo: R<N>, hi: R<N>) -> V<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    lo.cast::<u64>() | (hi.cast::<u64>() << s64(32))
}

/// `clif_bloom_may` of filter `d` for hashes `(lo, hi)` (`bloom_hash`): the lanes whose key the filter may hold.
#[inline(always)]
pub unsafe fn bloom_may<const N: usize>(d: *const u8, lo: R<N>, hi: R<N>) -> M<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    let n = u64::from(span_len(d, BLOOM_WORDS));
    if n == 0 {
        return Mask::splat(true);
    }
    let word = hi.cast::<u64>() & s64(n.wrapping_sub(1));
    let w = gather64(Simd::splat(follow(d, BLOOM_WORDS, 8)).wrapping_add((word << s64(3)).cast::<usize>()));
    // Five bits of the word, each by six bits of the hash's low half.
    let mut m = s64(0);
    for k in 0..5 {
        m |= s64(1) << ((lo >> s32(6 * k)) & s32(63)).cast::<u64>();
    }
    (w & m).simd_eq(m).cast::<i32>()
}

/// `clif_rel_dead` of relation `d`: the lanes whose row is dead.
#[inline(always)]
pub unsafe fn rel_dead<const N: usize>(d: *const u8, r: R<N>) -> M<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    let n = span_len(d, REL_DEAD);
    let w = r >> s32(6);
    let inside = w.simd_lt(s32(n));
    // A lane past the bits reads word 0's place (the descriptor's, when there are none), and is masked.
    let w = inside.select(w, s32(0));
    let base = if n == 0 { d } else { follow(d, REL_DEAD, 8) };
    let word = gather64(at(base, w, 8));
    let bit = (word >> (r & s32(63)).cast::<u64>()) & s64(1);
    bit.simd_ne(s64(0)).cast::<i32>() & inside
}

/// A relation's descriptor's indexes (`Relation::indexes`), an index's size, and its fields: its mask, buckets and
/// rows (`rerail_blocks::relation::Index`; `tests` holds them to it).
pub(crate) const REL_INDEXES: u64 = offset_of!(Relation, indexes) as u64;
pub(crate) const INDEX_SIZE: usize = size_of::<Index>();
pub(crate) const INDEX_MASK: u64 = offset_of!(Index, mask) as u64;
pub(crate) const INDEX_OFFS: u64 = offset_of!(Index, offs) as u64;
pub(crate) const INDEX_ROWS: u64 = offset_of!(Index, rows) as u64;

/// Index `index` of relation `d`: its descriptor.
#[inline(always)]
unsafe fn index_of(d: *const u8, index: u32) -> *const u8 {
    follow(d, REL_INDEXES, align_of::<Index>()).wrapping_add(index as usize * INDEX_SIZE)
}

/// `clif_rel_group` of relation `d`'s index `index` for key hashes `h`: each lane's group's first place in the index's
/// rows and its length (the read's `start << 32 | len`, as two vectors).
#[inline(always)]
pub unsafe fn rel_group<const N: usize>(d: *const u8, index: u32, h: V<N>) -> (R<N>, R<N>)
where
    LaneCount<N>: SupportedLaneCount,
{
    let ix = index_of(d, index);
    if span_len(ix, INDEX_OFFS) == 0 {
        return (s32(0), s32(0));
    }
    let slot = h & s64(r64(ix, INDEX_MASK));
    let a = Simd::splat(follow(ix, INDEX_OFFS, 4)).wrapping_add((slot << s64(2)).cast::<usize>());
    let lo = gather32(a);
    let hi = gather32(a.wrapping_add(Simd::splat(4)));
    (lo, hi - lo)
}

/// `clif_rel_group_row` of relation `d`'s index `index`: the row at each lane's place `q` of its rows.
#[inline(always)]
pub unsafe fn rel_group_row<const N: usize>(d: *const u8, index: u32, q: R<N>) -> R<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    gather32_ix(follow(index_of(d, index), INDEX_ROWS, 4), q, 2)
}

/// `rel_group_row` of `N` consecutive places from `q` of relation `d`'s index `index` (all in its rows): one load.
#[inline(always)]
pub unsafe fn rel_group_rows<const N: usize>(d: *const u8, index: u32, q: u32) -> R<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    Simd::from_array((follow(index_of(d, index), INDEX_ROWS, 4).wrapping_add(q as usize * 4) as *const [u32; N]).read_unaligned())
}

/// `clif_rel_len` of relation `d`.
#[inline(always)]
pub unsafe fn rel_len(d: *const u8) -> u32 {
    rows_len(d.wrapping_add(REL_ROWS as usize))
}

/// Each lane's place in a column of chunks doubling from `1 << shift` rows: the chunk and the row in it, as
/// `clif_col_at` finds them.
#[inline(always)]
pub fn chunk<const N: usize>(i: R<N>, shift: R<N>) -> (R<N>, R<N>)
where
    LaneCount<N>: SupportedLaneCount,
{
    let one = s32(1);
    let s = s32(31) - ((i >> shift) + one).leading_zeros();
    let off = i - (((one << s) - one) << shift);
    // The chunk's half: `shift + s - 2` bits (none, below two: the whole offset is the row).
    let e = (shift + s).cast::<i32>() - Simd::splat(2);
    let none = e.simd_lt(Simd::splat(0));
    let e = none.select(Simd::splat(0), e).cast::<u32>();
    let seg = (s << s32(2)) + none.select(s32(0), off >> e);
    let within = none.select(off, off & ((one << e) - one));
    (seg, within)
}

/// A 4-byte column's document high words (at each lane's `tab`, `n` of them): each lane's row's, by a search of all
/// lanes in step, each lane's bounds its own.
#[inline(always)]
unsafe fn doc_high<const N: usize>(tab: P<N>, n: R<N>, i: R<N>) -> R<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    let mut lo = s32(0);
    let mut hi = n;
    loop {
        let go = lo.simd_lt(hi);
        if !go.any() {
            break;
        }
        let mid = lo + ((hi - lo) >> s32(1));
        let key = gather32(tab.wrapping_add((mid.cast::<u64>() * s64(8) + s64(8)).cast::<usize>()));
        let le = go & key.simd_le(i);
        let gt = go & !le;
        lo = le.select(mid + s32(1), lo);
        hi = gt.select(mid, hi);
    }
    gather32(tab.wrapping_add((lo.cast::<u64>() * s64(8) + s64(4)).cast::<usize>()))
}

/// A sealed chunk's frozen column (`rerail_blocks::col::IntCol`, decision 0622): its fields' offsets, and its
/// encodings' tags (`col::CONST` ..). A test holds both to the blocks' (`the_frozen_column_layout_is_the_blocks`).
pub mod int_col {
    pub const AT_TAG: u64 = 0;
    pub const AT_BITS: u64 = 4;
    pub const AT_RBITS: u64 = 12;
    pub const AT_NRUNS: u64 = 16;
    pub const AT_BASE: u64 = 24;
    pub const AT_SLOPE: u64 = 32;
    pub const AT_RMIN: u64 = 40;
    /// Its packed values' and its runs' floor spans (`RelSpan<u64>`).
    pub const AT_DATA: u64 = core::mem::offset_of!(rerail_delta_core::col::IntCol, data) as u64;
    pub const AT_RUNS: u64 = core::mem::offset_of!(rerail_delta_core::col::IntCol, runs) as u64;
    pub const CONST: u32 = 0;
    pub const PACK: u32 = 1;
    pub const RUNS: u32 = 2;
    pub const LINE: u32 = 3;
    pub const GROUPS: u32 = 4;
    pub const DICT: u32 = 5;
    /// A `GROUPS` group's rows, and an entry's width bits.
    pub const GROUP_LOG: u64 = 7;
}

/// The mask of `w` bits (0..=64).
#[inline(always)]
fn mask_of(w: u64) -> u64 {
    if w >= 64 { u64::MAX } else { (1u64 << w) - 1 }
}

/// The value of `mask`'s bits at bit `bit` of the packed words at `words` (each column's words end with a spare one,
/// so the word after is read without a branch).
#[inline(always)]
unsafe fn packed(words: *const u8, bit: u64, mask: u64) -> u64 {
    let p = words.wrapping_add((bit >> 6) as usize * 8);
    let sh = bit & 63;
    // `hi << 1 << (63 - sh)` is `hi << (64 - sh)` without a shift by 64 where `sh` is 0.
    ((r64(p, 0) >> sh) | ((r64(p, 8) << 1) << (63 - sh))) & mask
}

/// `col_sealed(ic, i)`: value `i` of the frozen column at `ic` of a sealed chunk (`col::IntCol::get`, decision 0622),
/// the CLIF's `col_sealed` written directly: `CONST`'s base; `PACK`'s base and packed value; `LINE`'s line, residuals'
/// minimum and residual; `RUNS`' run found by a search of its starts; `DICT`'s code, then its value; `GROUPS`' group
/// minimum and residual at the group's width. The one reader of a sealed chunk: a lane whose chunk is sealed reads
/// through it, as `clif_col_get` does.
#[inline(never)]
pub unsafe fn col_sealed(ic: *const u8, i: u32) -> u64 {
    use int_col::*;
    let i = u64::from(i);
    let tag = r32(ic, AT_TAG);
    let bits = u64::from(r32(ic, AT_BITS));
    let base = r64(ic, AT_BASE);
    let mask = mask_of(bits);
    if tag == CONST {
        return base;
    }
    let data = follow(ic, AT_DATA, 8);
    let rbits = u64::from(r32(ic, AT_RBITS));
    let rmask = mask_of(rbits);
    match tag {
        PACK => base.wrapping_add(packed(data, i * bits, mask)),
        LINE => {
            // `(i * slope) >> 16` as `col::Dec::on_line` takes it in 128 bits: with `slope = sh * 2^16 + sl`, `sl` its
            // low 16 bits, `i * sh + ((i * sl) >> 16)` exactly, `i` a place in a chunk.
            let slope = r64(ic, AT_SLOPE);
            let t = i.wrapping_mul(((slope as i64) >> 16) as u64).wrapping_add(i.wrapping_mul(slope & 0xffff) >> 16);
            let r = if bits == 0 { 0 } else { packed(data, i * bits, mask) };
            base.wrapping_add(t).wrapping_add(r64(ic, AT_RMIN)).wrapping_add(r)
        }
        RUNS => {
            let starts = follow(ic, AT_RUNS, 8);
            let (mut lo, mut hi) = (0u64, u64::from(r32(ic, AT_NRUNS)));
            while hi - lo > 1 {
                let mid = lo + ((hi - lo) >> 1);
                if packed(starts, mid * rbits, rmask) <= i {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            base.wrapping_add(packed(data, lo * bits, mask))
        }
        DICT => {
            let k = packed(data, i * rbits, rmask);
            base.wrapping_add(packed(follow(ic, AT_RUNS, 8), k * bits, mask))
        }
        _ => {
            // `GROUPS`: the entries start past the minima's words, `(nruns * bits).div_ceil(64) + 1` of them; an entry's
            // width in its low 7 bits, its residuals' bit offset above.
            let runs = follow(ic, AT_RUNS, 8);
            let entries = ((u64::from(r32(ic, AT_NRUNS)) * bits).div_ceil(64) + 1) << 6;
            let k = i >> GROUP_LOG;
            let min = packed(runs, k * bits, mask);
            let e = packed(runs, entries + k * rbits, rmask);
            let w = e & ((1 << GROUP_LOG) - 1);
            let r = packed(data, (e >> GROUP_LOG) + (i & ((1 << GROUP_LOG) - 1)) * w, mask_of(w));
            base.wrapping_add(min).wrapping_add(r)
        }
    }
}

/// A chunk's directory word's low bit: the chunk sealed (`rerail_blocks::rows::SEALED`), the rest its frozen
/// column's offset from the directory.
const SEALED: u64 = 1;

/// `clif_col_get` of column `c` (the same in every lane) of chunks from `1 << shift` rows: row `i`'s value.
#[inline(always)]
pub unsafe fn col_get<const N: usize>(c: *const u8, shift: u32, i: R<N>) -> V<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    let (seg, within) = chunk(i, s32(shift));
    col_get_in(c, seg, within, i, seg.simd_eq(s32(seg[0])).all())
}

/// Each lane's value where its chunk (`chunks`, its directory word) is sealed, through `col_sealed` (its column at
/// its offset from the directory), the rest `raw`'s: `raw` is given the lanes not sealed, a sealed lane taking the first
/// unsealed one's chunk and place (none: no raw read).
#[inline(always)]
unsafe fn with_sealed<const N: usize>(dir: P<N>, chunks: V<N>, within: R<N>, raw: impl FnOnce(P<N>, V<N>, R<N>) -> V<N>) -> V<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    let tag = (chunks & s64(SEALED)).simd_ne(s64(0));
    let mut v = match (!tag).first_set() {
        Some(f) => {
            let ok = !tag;
            raw(ok.cast::<isize>().select(dir, Simd::splat(dir[f])), ok.select(chunks, s64(chunks[f])), ok.cast::<i32>().select(within, s32(within[f]))).to_array()
        }
        None => [0; N],
    };
    for (l, x) in v.iter_mut().enumerate() {
        if tag.test(l) {
            *x = col_sealed(dir[l].wrapping_add((chunks[l] & !SEALED) as usize), within[l]);
        }
    }
    Simd::from_array(v)
}

/// `within * width` as each lane's byte offset: a shift where the width is a power of two (NEON has no 64-bit
/// multiply).
#[inline(always)]
fn scaled<const N: usize>(within: R<N>, width: u32) -> V<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    if width.is_power_of_two() { within.cast::<u64>() << s64(u64::from(width.trailing_zeros())) } else { within.cast::<u64>() * s64(width as u64) }
}

/// `col_get` of row `i`, its chunk and its place in it found (`chunk`): one chunk for every column of a relation.
/// Where every lane's row is in one chunk (`one`), its address is one read. A sealed chunk's lanes read through
/// `col_sealed` (`with_sealed`).
#[inline(always)]
pub unsafe fn col_get_in<const N: usize>(c: *const u8, seg: R<N>, within: R<N>, i: R<N>, one: bool) -> V<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    // Each lane's chunk: its word of the directory, by its index from one base (a step's rows' chunks span more than
    // 8 words of it, so one load of 8 would not hold them).
    let chunks = if one { s64(r64(c, COL_CHUNK + 8 * seg[0] as u64)) } else { gather64_ix(c.wrapping_add(COL_CHUNK as usize), seg, 3) };
    if (chunks & s64(SEALED)).simd_eq(s64(0)).all() {
        return col_raw_in(c, chunks, within, i, one);
    }
    with_sealed(Simd::splat(c), chunks, within, |_, chunks, within| col_raw_in(c, chunks, within, i, false))
}

/// `col_get_in` of raw chunks (none sealed).
#[inline(always)]
unsafe fn col_raw_in<const N: usize>(c: *const u8, chunks: V<N>, within: R<N>, i: R<N>, one: bool) -> V<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    let width = r32(c, 0);
    let low = if one && (width == 4 || width == 8) {
        // Every lane's row in one chunk: its base and each lane's place in it.
        let base = c.wrapping_add(chunks[0] as usize);
        if width == 8 {
            return gather64_ix(base, within, 3);
        }
        gather32_ix(base, within, 2).cast::<u64>()
    } else {
        let a = Simd::splat(c).wrapping_add((scaled(within, width) + chunks).cast::<usize>());
        if width != 4 {
            return gather64(a);
        }
        gather32(a).cast::<u64>()
    };
    let dh = r32(c, COL_RUNS);
    if dh == 0 {
        return low;
    }
    if dh == SIGNED {
        return (low.cast::<u32>().cast::<i32>().cast::<i64>()).cast::<u64>();
    }
    let tab = c.wrapping_add((dh as i32 as i64 as usize).wrapping_mul(8));
    low | (doc_high(Simd::splat(tab), s32(r32(tab, 0)), i).cast::<u64>() << s64(32))
}

/// `clif_col_get` of each lane's own column `c`: row `i`, its chunk and its place in it found (`chunk`).
#[inline(always)]
unsafe fn col_get_each_in<const N: usize>(c: P<N>, seg: R<N>, within: R<N>, i: R<N>) -> V<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    let chunks = gather64(c.wrapping_add((seg.cast::<u64>() * s64(8) + s64(COL_CHUNK)).cast::<usize>()));
    if (chunks & s64(SEALED)).simd_eq(s64(0)).all() {
        return col_raw_each_in(c, chunks, within, i);
    }
    with_sealed(c, chunks, within, |c, chunks, within| col_raw_each_in(c, chunks, within, i))
}

/// `col_get_each_in` of raw chunks (none sealed).
#[inline(always)]
unsafe fn col_raw_each_in<const N: usize>(c: P<N>, chunks: V<N>, within: R<N>, i: R<N>) -> V<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    let width = gather32(c);
    // Each lane's width a power of two: its offset a shift.
    let off = if (width & (width - s32(1))).simd_eq(s32(0)).all() {
        within.cast::<u64>() << width.trailing_zeros().cast::<u64>()
    } else {
        within.cast::<u64>() * width.cast::<u64>()
    };
    let a = c.wrapping_add((off + chunks).cast::<usize>());
    let four = width.simd_eq(s32(4));
    let low = gather32(a);
    // The high words: an 8-byte lane's next word, a 4-byte lane's document's (none: zero).
    let high8 = gather32(four.cast::<isize>().select(a, a.wrapping_add(Simd::splat(4))));
    let dh = gather32(c.wrapping_add(Simd::splat(COL_RUNS as usize)));
    let signed = four & dh.simd_eq(s32(SIGNED));
    let searched = four & dh.simd_ne(s32(0)) & !signed;
    let high4 = if !searched.any() {
        s32(0)
    } else {
        let off = searched.select(dh, s32(0)).cast::<i32>().cast::<isize>() * Simd::splat(8);
        let tab = c.wrapping_offset(off);
        let n = searched.select(gather32(tab), s32(0));
        searched.select(doc_high(tab, n, i), s32(0))
    };
    let sign = (low.cast::<i32>() >> s32(31).cast::<i32>()).cast::<u32>();
    let high4 = signed.select(sign, high4);
    low.cast::<u64>() | (four.select(high4, high8).cast::<u64>() << s64(32))
}

/// A relation's rows (`rows`, at `REL_ROWS` of its descriptor): column `c`'s directory.
#[inline(always)]
pub unsafe fn rows_col(rows: *const u8, c: u32) -> *const u8 {
    follow(rows, ROWS_COLS, align_of::<ColDir>()).wrapping_add(c as usize * COL_SIZE)
}

/// `clif_rel_get` of relation `d`: column `c` of each lane's row `r` (a delta's, its base's under it, by the chain of
/// blocks each lane walks to its row's; a base in another block, `FAR_BASE`, in `far`, that block's start).
#[inline(always)]
pub unsafe fn rel_get<const N: usize>(d: *const u8, r: R<N>, c: u32, far: *const u8) -> V<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    rel_at(d, r, far).get(c)
}

/// Each lane's row of a relation, found once for all its columns (`rel_at`): its block's columns and the row's place
/// in their chunks (every column of a block has the same chunks).
pub struct RowAt<const N: usize>
where
    LaneCount<N>: SupportedLaneCount,
{
    /// Every lane's row in one block: its first column's directory.
    one: *const u8,
    /// Else each lane's block's.
    each: P<N>,
    seg: R<N>,
    within: R<N>,
    /// The row in its block.
    i: R<N>,
    /// Every lane's row in one chunk of one block.
    uniform: bool,
}

impl<const N: usize> RowAt<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    /// No row: a place a walk fills (`rel_at`) before it reads any column.
    #[inline(always)]
    pub fn none() -> Self {
        RowAt { one: core::ptr::null(), each: Simd::splat(core::ptr::null()), seg: Simd::splat(0), within: Simd::splat(0), i: Simd::splat(0), uniform: true }
    }

    /// Column `c` of each lane's row: `clif_rel_get`'s.
    #[inline(always)]
    pub unsafe fn get(&self, c: u32) -> V<N> {
        let o = c as usize * COL_SIZE;
        if !self.one.is_null() {
            return col_get_in(self.one.wrapping_add(o), self.seg, self.within, self.i, self.uniform);
        }
        col_get_each_in(self.each.wrapping_add(Simd::splat(o)), self.seg, self.within, self.i)
    }
}

/// A relation's descriptor's words the chain walk reads (`rerail_blocks::relation::Relation`; `tests` holds them to
/// it): its flags, its base's rows, its base's offset, its jump's offset and the rows below it.
pub(crate) const REL_FLAGS: u64 = offset_of!(Relation, flags) as u64;
pub(crate) const REL_BASE_ROWS: u64 = offset_of!(Relation, base_rows) as u64;
pub(crate) const REL_BASE_OFF: u64 = offset_of!(Relation, base_off) as u64;
pub(crate) const REL_JUMP_OFF: u64 = offset_of!(Relation, jump_off) as u64;
pub(crate) const REL_JUMP_ROWS: u64 = offset_of!(Relation, jump_rows) as u64;
/// A base in another block (`rerail_blocks::relation::FAR_BASE`, decision 0353 step 6).
pub(crate) const FAR_BASE: u32 = rerail_delta_core::relation::FAR_BASE;

/// Each lane's row `r` of relation `d` found (a delta's, its base's under it, by the chain of blocks each lane walks
/// to its row's), for `RowAt::get` of its columns. A base in another block (`FAR_BASE`) is its offset from `far`,
/// that block's start (`clif_rel_get`'s last argument); a descriptor's jump (an ancestor in its block) is taken where
/// the row lies below its rows, as `rerail_clif::relation::rel_get` walks.
#[inline(always)]
pub unsafe fn rel_at<const N: usize>(d: *const u8, r: R<N>, far: *const u8) -> RowAt<N>
where
    LaneCount<N>: SupportedLaneCount,
{
    if r64(d, REL_BASE_OFF) == 0 {
        let rows = d.wrapping_add(REL_ROWS as usize);
        let i = r - s32(r32(d, REL_BASE_ROWS));
        let (seg, within) = chunk(i, s32(r32(rows, ROWS_MIN_LOG)));
        let uniform = seg.simd_eq(s32(seg[0])).all();
        return RowAt { one: rows_col(rows, 0), each: Simd::splat(core::ptr::null()), seg, within, i, uniform };
    }
    // Each lane walks from the newest block to the one its row is in: down while its row is below the block's first.
    let mut b: P<N> = Simd::splat(d);
    let fars: P<N> = Simd::splat(far);
    let mut first;
    loop {
        first = gather32(b.wrapping_add(Simd::splat(REL_BASE_ROWS as usize)));
        let off = gather64(b.wrapping_add(Simd::splat(REL_BASE_OFF as usize)));
        let go = r.simd_lt(first) & off.simd_ne(s64(0)).cast::<i32>();
        if !go.any() {
            break;
        }
        let is_far = (gather32(b.wrapping_add(Simd::splat(REL_FLAGS as usize))) & s32(FAR_BASE)).simd_ne(s32(0));
        let base = is_far.cast::<isize>().select(fars, b).wrapping_add(off.cast::<usize>());
        let jump = gather64(b.wrapping_add(Simd::splat(REL_JUMP_OFF as usize)));
        let take = jump.simd_ne(s64(0)).cast::<i32>() & r.simd_lt(gather32(b.wrapping_add(Simd::splat(REL_JUMP_ROWS as usize))));
        let next = take.cast::<isize>().select(b.wrapping_add(jump.cast::<usize>()), base);
        b = go.cast::<isize>().select(next, b);
    }
    let rows = b.wrapping_add(Simd::splat(REL_ROWS as usize));
    let shift = gather32(rows.wrapping_add(Simd::splat(ROWS_MIN_LOG as usize)));
    // Each lane's columns: its rows' `cols` span (`follow`, lane by lane: its field's place rounded to `ColDir`'s
    // alignment, plus its units).
    let field = rows.wrapping_add(Simd::splat(ROWS_COLS as usize));
    let units = gather32(field).cast::<i32>().cast::<isize>();
    let align = align_of::<ColDir>();
    let cols: P<N> = field.wrapping_sub(field.addr() & Simd::splat(align - 1)).wrapping_offset(units * Simd::splat(align as isize));
    let i = r - first;
    let (seg, within) = chunk(i, shift);
    RowAt { one: core::ptr::null(), each: cols, seg, within, i, uniform: false }
}

// ---- One row a read: the scalar reads a join step makes outside its lanes, and the rows' write. ----

/// The seed a key's hash starts from (`rerail_blocks::SEED`; `tests` holds it to it).
pub const KEY_SEED: u64 = 0x243F_6A88_85A3_08D3;

/// A relation's rows' descriptor (`rerail_blocks::rows::Rows`, at `REL_ROWS` of a relation's): its rows claimed, the
/// rows its chunks hold, its rows' overflow count and its columns (`tests` holds them to it).
pub(crate) const ROWS_LEN: u64 = offset_of!(Rows, len) as u64;
pub(crate) const ROWS_RESERVED: u64 = offset_of!(Rows, reserved) as u64;
pub(crate) const ROWS_NEEDED: u64 = offset_of!(Rows, needed) as u64;
pub(crate) const ROWS_NCOLS: u64 = offset_of!(Rows, ncols) as u64;
/// An index's marks (`Index::marks`, decision 0671).
pub(crate) const INDEX_MARKS: u64 = offset_of!(Index, marks) as u64;

#[inline(always)]
unsafe fn atomic32<'a>(p: *const u8, o: u64) -> &'a core::sync::atomic::AtomicU32 {
    &*p.wrapping_add(o as usize).cast::<core::sync::atomic::AtomicU32>()
}

/// `clif_rows_len` of rows `rows`: the rows claimed, read while a writer claims them.
#[inline(always)]
pub unsafe fn rows_len(rows: *const u8) -> u32 {
    atomic32(rows, ROWS_LEN).load(core::sync::atomic::Ordering::Relaxed)
}

/// `clif_rows_put` of rows `rows`: `v` written as row `i`'s value in column `c`, at the column's width; 1. Where the
/// row is not below the rows the chunks hold, or the column not below the columns, nothing is written and the rows'
/// `needed` is counted (the overflow protocol, decision 0463); 0.
#[inline(always)]
pub unsafe fn rows_put(rows: *const u8, i: u32, c: u32, v: u64) -> u32 {
    let reserved = atomic32(rows, ROWS_RESERVED).load(core::sync::atomic::Ordering::Relaxed);
    if i >= reserved || c >= r32(rows, ROWS_NCOLS) {
        atomic32(rows, ROWS_NEEDED).fetch_add(1, core::sync::atomic::Ordering::Relaxed);
        return 0;
    }
    let dir = rows_col(rows, c);
    let width = r32(dir, 0);
    let (seg, within) = chunk::<1>(s32(i), s32(r32(rows, ROWS_MIN_LOG)));
    let p = dir.wrapping_add(r64(dir, COL_CHUNK + 8 * u64::from(seg[0])) as usize + within[0] as usize * width as usize).cast_mut();
    if width == 4 {
        p.cast::<u32>().write_unaligned(v as u32);
    } else {
        p.cast::<u64>().write_unaligned(v);
    }
    1
}

/// `clif_rel_group_mark` of relation `d`'s index `index`: entry `q` of its marks.
#[inline(always)]
pub unsafe fn rel_group_mark(d: *const u8, index: u32, q: u32) -> u32 {
    r32(follow(index_of(d, index), INDEX_MARKS, 4), 4 * u64::from(q))
}

/// The lanes' reads at one lane: a scalar caller's.
pub mod one {
    use super::*;

    #[inline(always)]
    pub unsafe fn rel_get(d: *const u8, r: u32, c: u32, far: *const u8) -> u64 {
        super::rel_get::<1>(d, s32(r), c, far)[0]
    }
    #[inline(always)]
    pub unsafe fn rel_dead(d: *const u8, r: u32) -> bool {
        super::rel_dead::<1>(d, s32(r)).test(0)
    }
    /// The group's first place in the index's rows and its length.
    #[inline(always)]
    pub unsafe fn rel_group(d: *const u8, index: u32, h: u64) -> (u32, u32) {
        let (start, len) = super::rel_group::<1>(d, index, s64(h));
        (start[0], len[0])
    }
    #[inline(always)]
    pub unsafe fn rel_group_row(d: *const u8, index: u32, q: u32) -> u32 {
        super::rel_group_row::<1>(d, index, s32(q))[0]
    }
    #[inline(always)]
    pub fn key_mix(h: u64, v: u64) -> u64 {
        super::key_mix::<1>(s64(h), s64(v))[0]
    }
    /// A key's hash: its values mixed in order into the seed (`rerail_blocks::key_hash`).
    #[inline(always)]
    pub fn key_hash(kv: &[i64]) -> u64 {
        kv.iter().fold(super::KEY_SEED, |h, &v| key_mix(h, v as u64))
    }
    #[inline(always)]
    pub fn bloom_hash(key: u64) -> u64 {
        let (lo, hi) = super::bloom_hash::<1>(s64(key));
        super::joined(lo, hi)[0]
    }
    /// Whether filter `d` may hold the key of hash `h` (`bloom_hash`'s).
    #[inline(always)]
    pub unsafe fn bloom_may(d: *const u8, h: u64) -> bool {
        super::bloom_may::<1>(d, s32(h as u32), s32((h >> 32) as u32)).test(0)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
