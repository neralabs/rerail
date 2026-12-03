//! Each wasm operation held to its lanes' meaning (NEON's, `rerail_ukl_vec::rs`'s vocabulary), lane by lane, on
//! values that cross every edge, as x86's are (`crate::each::vocabulary`).

extern crate std;

use crate::each::vocabulary;

/// A wasm module of `simd128` runs where it validates: always, once it is running.
fn always() -> bool {
    true
}

vocabulary!(simd128_operations_are_neons_at_4_lanes, simd128, 4, always);
