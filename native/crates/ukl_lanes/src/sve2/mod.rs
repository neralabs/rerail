//! AArch64 SVE2 operations for UglyKL's vector Rust (`rerail_ukl_vec::rs::Target::Sve2`).
//!
//! On 128-bit SVE2 CPUs (Cortex-X925, Neoverse-V2), `z0..z31`'s low 128 bits alias NEON's
//! `v0..v31` directly with zero conversion cost. This module pairs zero-overhead 128-bit register
//! operations with real SVE/SVE2 instructions where SVE2 beats NEON:
//! - `umulh` / `smulh`: single-instruction 32-bit multiply-high (`vmulhiq_u32`, `vmulhiq_s32`)
//! - `cnt z.s`: single-instruction 32-bit lane popcount (`vpopcntq_u32`)
//! - `eor3`: single-instruction 3-way XOR (`veor3q_u32`)
//! - predicated `ld1w` / `st1w`: fault-free masked loads/stores and vector gather/scatter
//! - `compact` + `cntp`: hardware stream compaction (`compact_u32`)
//!
//! Runtime detection ([`available`]) checks Linux `getauxval` for `HWCAP_SVE` and `HWCAP2_SVE2`
//! (Apple Silicon has no non-streaming SVE/SVE2; its matrix unit is SME2 in `crate::matrix::sme2`).

#[allow(clippy::module_inception)] // Generated/checked-in module path `ukl_lanes::sve2::sve2`.
pub mod sve2;
pub use sve2::{compact_u32, gather_u32, histogram_u32_sve2, scan_delimiters_u8_sve2, scatter_u32};

// The kernels' preludes at each width (rerail-ukl-vec's `rs::prelude`, checked in), as `neon::w{w}`.
pub mod w16;
pub mod w32;
pub mod w4;
pub mod w8;

#[cfg(test)]
mod tests;

/// Whether this CPU supports non-streaming AArch64 SVE + SVE2 at run time (cached atomically).
#[inline(always)]
pub fn available() -> bool {
    #[cfg(target_os = "linux")]
    {
        use core::sync::atomic::{AtomicU8, Ordering};
        static CACHED: AtomicU8 = AtomicU8::new(0);
        let v = CACHED.load(Ordering::Relaxed);
        if v != 0 {
            return v == 2;
        }
        const AT_HWCAP: usize = 16;
        const AT_HWCAP2: usize = 26;
        const HWCAP_SVE: usize = 1 << 22;
        const HWCAP2_SVE2: usize = 1 << 1;
        unsafe extern "C" {
            fn getauxval(kind: usize) -> usize;
        }
        // SAFETY: `getauxval` is a standard Linux libc/auxv query with no pointers or side effects.
        let (h1, h2) = unsafe { (getauxval(AT_HWCAP), getauxval(AT_HWCAP2)) };
        let ok = (h1 & HWCAP_SVE) != 0 && (h2 & HWCAP2_SVE2) != 0;
        CACHED.store(if ok { 2 } else { 1 }, Ordering::Relaxed);
        ok
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}
