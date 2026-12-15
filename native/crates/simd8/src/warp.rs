//! A warp of one lane: tier 1's warp passes (decision 0726, `stage1_sum_w` and `stage1_from_w`) as the CPU runs them,
//! a block a step. The device's warp (`<ukl/warp.h>`) has the same calls over its SIMD group, a block a lane, each
//! call across the lanes a ballot, a shuffle or a sum; with one lane each is the lane's own value or the step's. A
//! mask is a lane's word (`rerail_simd8::lane16`, `lane32`, `lane64`), a block its bytes.

/// The warp's lanes.
pub fn width() -> usize {
    1
}

/// Lane `k`'s `x`.
pub fn at<T>(x: T, _k: usize) -> T {
    x
}

/// Lane `k`'s block `x`.
pub fn at_v<T>(x: T, _k: usize) -> T {
    x
}

/// The lane before's `x`, lane 0's `before` (the step before's last lane's).
pub fn up<T>(_x: T, before: T, _lane: usize) -> T {
    before
}

/// The lane before's block `x`, lane 0's `before`.
pub fn up_v<T>(_x: T, before: T, _lane: usize) -> T {
    before
}

/// The lanes where `x` is not 0, a bit a lane.
pub fn ballot<T: PartialEq + From<bool>>(x: T) -> u64 {
    u64::from(x != T::from(false))
}

/// A one-bit carry's in at lane `lane` (`width()` and below; at `width()` the warp's out): `b0` and `b1` the lanes'
/// outs from an in of 0 and of 1 (`ballot`), `cin` lane 0's in. A lane whose out is the same from either in sets the
/// in of the lanes after it; each lane between that negates its in (out 1 from 0, 0 from 1) flips it, each that passes
/// it on keeps it.
pub fn carry_pick<T: PartialEq + From<bool>>(b0: u64, b1: u64, cin: T, lane: usize) -> T {
    let below = if lane >= 64 { u64::MAX } else { (1u64 << lane) - 1 };
    let fixed = !(b0 ^ b1) & below;
    let (mut v, mut upto) = (cin != T::from(false), 0u64);
    if fixed != 0 {
        let j = 63 - fixed.leading_zeros();
        v = b0 >> j & 1 != 0;
        upto = if j >= 63 { u64::MAX } else { (2u64 << j) - 1 };
    }
    T::from(v ^ ((b0 & !b1 & below & !upto).count_ones() & 1 != 0))
}

/// The sum of `x` over the lanes before this one.
pub fn exclusive_sum(_x: usize, _lane: usize) -> usize {
    0
}

/// The sum of `x` over the lanes.
pub fn sum(x: usize) -> usize {
    x
}

/// Whether `b` holds at any lane.
pub fn any(b: bool) -> bool {
    b
}

/// Whether the warp's stores write the records' lists (the device's other shapes write masks: `<ukl/warp.h>`'s
/// `UKL_T1_SHAPE`); a warp of one lane always does.
#[inline(always)]
pub fn lists() -> bool {
    true
}

/// Word `slot` (16 bits, of `slots` a block) of lane block `q`'s masks at `dst`, as `bits`: the device's masks' shape
/// (`<ukl/warp.h>`'s `UKL_T1_SHAPE` 2) alone; a warp of one lane writes the lists.
///
/// # Safety
/// None: it writes nothing.
#[inline(always)]
pub unsafe fn put_mask(_dst: *mut u32, _q: u32, _slot: usize, _slots: usize, _bits: u64) {}

/// The long records among a lane block's records `rec` (its bytes from `base`; the device's SIMD group's,
/// `<ukl/warp.h>`'s `ukl_g_put_long`, its chunk's words of their state at `st`): a warp of one lane finds none.
///
/// # Safety
/// None: it writes nothing.
#[inline(always)]
pub unsafe fn put_long(_st: u32, _base: u32, _rec: u64, _lane: usize) {}

/// The lane's records' starts (`base` plus each bit of `bits`, its block `_block`), numbered from `first`, at `dst[first..]`: the warp's
/// records a run of `total` from `at`, each lane's at its place in it. A warp of one lane writes its own in place (the
/// device's SIMD group stages the run and writes it out together, `<ukl/warp.h>`'s `ukl_g_put_exact`).
///
/// # Safety
/// `dst` has room for the run.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
pub unsafe fn put_exact(dst: *mut u32, _at: usize, _total: usize, first: usize, base: u32, mut bits: u64, _lane: usize, _block: u32) {
    let mut c = first;
    while bits != 0 {
        // SAFETY: the caller's.
        unsafe { *dst.add(c) = base.wrapping_add(bits.trailing_zeros()) };
        bits &= bits.wrapping_sub(1);
        c += 1;
    }
}

/// Of the lane's records `all` (numbered from `first`), those of `mine` (type `_ty`) as their numbers at `dst[place..]`: the
/// warp's a run of `total` from `at`, as `put_exact`'s.
///
/// # Safety
/// `dst` has room for the run.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
pub unsafe fn put_numbers(dst: *mut u32, _at: usize, _total: usize, place: usize, first: usize, all: u64, mut mine: u64, _lane: usize, _block: u32, _ty: u32) {
    let mut c = place;
    while mine != 0 {
        let below = all & ((1u64 << mine.trailing_zeros()) - 1);
        // SAFETY: the caller's.
        unsafe { *dst.add(c) = (first + below.count_ones() as usize) as u32 };
        mine &= mine.wrapping_sub(1);
        c += 1;
    }
}
