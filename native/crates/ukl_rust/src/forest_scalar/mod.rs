//! Random-forest UKL kernels as AOT SIMD Rust (1 lanes, Scalar), written by `rerail-forest`'s tests: do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-forest the_forest_kernels_rust` writes them again.

use crate::Kernel;

mod shared;
mod shared_1;
mod shared_2;
mod shared_3;
mod shared_4;
mod predictForest1LaneKernel;
mod predictValuesForest1LaneKernel;

/// The digest (`crate::digest` of `ukl_cpu_text(1)`, no defines) these kernels were written from.
pub const DIGEST: u64 = 0x144002aea032622a;

/// The forest kernels of digest `d`, each its name and Rust; none for another.
pub fn kernels(d: u64) -> Vec<(&'static str, Kernel)> {
    if d == DIGEST {
        vec![
            ("predictForest1LaneKernel", predictForest1LaneKernel::predictForest1LaneKernel_w1 as Kernel),
            ("predictValuesForest1LaneKernel", predictValuesForest1LaneKernel::predictValuesForest1LaneKernel_w1 as Kernel),
        ]
    } else {
        Vec::new()
    }
}
