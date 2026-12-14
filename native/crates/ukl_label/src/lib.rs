//! The label passes' kernel Rust over format 16's documents (decision 0567): the batch it is launched over
//! (`label`), real documents and the host's parent read they are held to (`parent`), and the calling thread's
//! instruction counter (`counts`). Its tests keep the kernel's instructions a node within their bound; they are here,
//! apart from rerail-ukl-aot's kernels, so that checking them compiles only these.

pub mod counts;
pub mod label;
pub mod parent;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod paths;
#[cfg(test)]
mod tests;

/// The engine's kernels as Rust (`rerail-ukl-rust`): the label passes' parents, and the launch they take.
#[cfg(target_arch = "aarch64")]
pub use rerail_ukl_rust::label_parents_w8;
pub use rerail_ukl_rust::{Kernel, launch};

/// `label_parents` as Rust on this processor, each with its name: NEON's at 8 lanes; on x86-64, AVX2's at 8 and
/// AVX-512's at 16 where the processor has them (rerail-ukl-rust's `label_parents_avx2_w8`, `..._avx512_w16`); wasm's
/// SIMD at 8 (`label_parents_wasm_w8`).
pub fn kernels() -> Vec<(&'static str, Kernel)> {
    #[cfg(target_arch = "aarch64")]
    {
        let mut k: Vec<(&'static str, Kernel)> = vec![("NEON w8", rerail_ukl_rust::label_parents_w8::label_parents_w8)];
        if rerail_ukl_rust::sve2::available() {
            k.push(("SVE2 w8", rerail_ukl_rust::label_parents_sve2_w8::label_parents_w8));
        }
        k
    }
    #[cfg(target_arch = "x86_64")]
    {
        let mut k: Vec<(&'static str, Kernel)> = Vec::new();
        if rerail_ukl_rust::x86::avx2() {
            k.push(("AVX2 w8", rerail_ukl_rust::label_parents_avx2_w8::label_parents_w8));
        }
        if rerail_ukl_rust::x86::avx512() {
            k.push(("AVX-512 w16", rerail_ukl_rust::label_parents_avx512_w16::label_parents_w16));
        }
        k
    }
    #[cfg(target_arch = "wasm32")]
    {
        vec![("wasm SIMD w8", rerail_ukl_rust::label_parents_wasm_w8::label_parents_w8 as Kernel)]
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64", target_arch = "wasm32")))]
    {
        Vec::new()
    }
}
