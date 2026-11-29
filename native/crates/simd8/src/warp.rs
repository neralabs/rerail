//! A warp of one lane: tier 1's warp passes (decision 0726, `stage1_sum_w` and `stage1_from_w`) as the CPU runs them,
//! a block a step. The device's warp (`<ukl/warp.h>`) has the same calls over its SIMD group, a block a lane, each
//! call across the lanes a ballot, a shuffle or a sum; with one lane each is the lane's own value or the step's.

use crate::portable::V;

/// The warp's lanes.
pub fn width() -> usize {
    1
}

/// Lane `k`'s `x`.
pub fn at(x: u64, _k: usize) -> u64 {
    x
}

/// Lane `k`'s block `x`.
pub fn at_v(x: V, _k: usize) -> V {
    x
}

/// The lane before's `x`, lane 0's `before` (the step before's last lane's).
pub fn up(_x: u64, before: u64, _lane: usize) -> u64 {
    before
}

/// The lane before's block `x`, lane 0's `before`.
pub fn up_v(_x: V, before: V, _lane: usize) -> V {
    before
}

/// A one-bit carry's in at each lane: `f0` and `f1` the lane's carry out from an in of 0 and of 1, `cin` lane 0's in.
pub fn carry_in(_f0: u64, _f1: u64, cin: u64, _lane: usize) -> u64 {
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
