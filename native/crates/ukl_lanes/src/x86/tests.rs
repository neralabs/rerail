//! Each x86 operation held to its lanes' meaning (NEON's, `rerail_ukl_vec::rs`'s vocabulary), lane by lane, on
//! values that cross every edge (0, 1, the top bit, all ones, counts past 31 and negative ones); at each width the
//! processor has.

extern crate std;

use crate::each::vocabulary;

vocabulary!(avx2_operations_are_neons_at_8_lanes, avx2, 8, super::avx2);
vocabulary!(avx512_operations_are_neons_at_16_lanes, avx512, 16, super::avx512);
