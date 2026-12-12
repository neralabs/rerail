//! x86-64's operations of the generator's vector Rust (rerail-ukl-vec's `rs.rs`, decision 0747): its vocabulary, named
//! as NEON's operations, each with the same lanes' meaning at the target's width. `avx2` holds a register of 8 lanes
//! of 32 bits (a ymm), `avx512` one of 16 (a zmm). The generator's text names the register `Reg`, a signed lanes' view
//! of it `RegI` (the same bits) and a pair `Reg2`.
//!
//! Every operation is `#[inline(always)]` with no target feature of its own (rustc refuses the two together): it is
//! compiled as the kernel it is inlined into, whose functions carry their target's features (`rs::for_target`). So a
//! kernel is run only where `avx2()` or `avx512()` says the processor has them (rerail-ukl-rust's `kernels`).
//!
//! # Safety
//!
//! The operations are `unsafe`: they use the target's instructions, and the loads and stores read and write what
//! their pointers name, as NEON's do.

// The crate is `no_std`; an x86-64 build has std, whose run-time detection of the processor's features this is.
extern crate std;

pub mod avx2;
pub mod avx512;

// The kernels' preludes at each width (rerail-ukl-vec's `rs::prelude`, checked in), as `neon::w{w}`.
pub mod avx2_w16;
pub mod avx2_w32;
pub mod avx2_w8;
pub mod avx512_w16;
pub mod avx512_w32;

/// Whether the processor has what `avx2`'s kernels are compiled with (`rerail_ukl_vec::rs::Target::Avx2`'s features).
pub fn avx2() -> bool {
    std::is_x86_feature_detected!("avx2")
        && std::is_x86_feature_detected!("bmi1")
        && std::is_x86_feature_detected!("bmi2")
        && std::is_x86_feature_detected!("lzcnt")
        && std::is_x86_feature_detected!("popcnt")
}

/// Whether the processor has what `avx512`'s kernels are compiled with (`Target::Avx512`'s features).
pub fn avx512() -> bool {
    avx2()
        && std::is_x86_feature_detected!("fma")
        && std::is_x86_feature_detected!("avx512f")
        && std::is_x86_feature_detected!("avx512bw")
        && std::is_x86_feature_detected!("avx512dq")
        && std::is_x86_feature_detected!("avx512vl")
        && std::is_x86_feature_detected!("avx512vpopcntdq")
}

/// Whether the processor has carry-less multiply (`pclmulqdq`).
#[inline]
pub fn pclmulqdq() -> bool {
    std::is_x86_feature_detected!("pclmulqdq")
}

/// The operations of a register's lanes one at a time, or that move lanes (`crate::each`).
use crate::each::lanes;

#[cfg(test)]
mod tests;
