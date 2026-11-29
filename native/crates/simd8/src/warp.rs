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

/// A one-bit carry's in at each lane: `f0` and `f1` the lane's carry out from an in of 0 and of 1, `cin` lane 0's in.
pub fn carry_in<T>(_f0: T, _f1: T, cin: T, _lane: usize) -> T {
    cin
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

/// A word of the warp's stage: its own room, where a step's words are put by their lanes before the warp writes them
/// out (the device's threadgroup memory).
pub type Staged = u32;

/// The stage's words written before this, seen by every lane after it.
pub fn sync() {}

/// The stage's first `n` words to `dst`, a word a lane in turn: each store the lanes' consecutive words.
///
/// # Safety
/// `dst` and `src` have room for `n` words.
pub unsafe fn copy(dst: *mut u32, src: *const Staged, n: usize, _lane: usize) {
    // SAFETY: the caller's.
    unsafe { core::ptr::copy_nonoverlapping(src, dst, n) };
}
