//! simdjson's `simd8x64` operations in Rust: 64 bytes in registers, compared, looked up by nibble
//! and packed into a 64-bit mask, one bit a byte. simdjson writes its stage 1 once over these
//! operations and compiles it for each implementation; so does a kernel here (`dispatch!`).
//!
//! The backends:
//!
//! - `Vector`: `std::simd`'s interface (`rerail-simd`, its operations `portable`'s), the target's vector code at build
//!   time: NEON's four 16-byte registers on aarch64, AVX2's two 32-byte ones on x86-64 (the engine's x86-64-v3
//!   build), SSE's four elsewhere;
//! - `Fallback`: the 64 bytes as an array, byte by byte (simdjson's fallback is scalar too), for tests.
//!
//! A kernel is a generic function over `Simd8x64`, marked `#[inline(always)]`: `dispatch!` runs it on `Vector`, so
//! every operation inlines into one loop. Nothing is chosen at run time: the build's target features are the
//! vector code's (simdjson chose an implementation at run time; its NEON, Haswell and Westmere ones were here by hand
//! until `std::simd`'s interface matched each).
//!
//! The operations' results are vectors of `0xff` (true) and `0` (false) bytes, as simdjson's
//! `simd8<bool>`; `to_bitmask` packs one into the mask.

pub mod blocks;
pub mod micro;
pub mod portable;
pub mod swar;
pub mod token;
pub mod lane;
pub use lane::{lane16, lane32, lane64};
pub mod warp;
pub mod words;

/// Bulk slice-level byte classification & scanning (`A3`): automatically dispatches to 512-bit
/// Apple SME2 (`svtbl2_u8` / `svcmpeq_n_u8`), Apple AMX (`GENLUT` Mode 13), AVX-512 (`vpermi2b` /
/// `vpshufb`), ARM64 SVE2 (`MATCH`), or NEON/AVX2 via `rerail_ukl_lanes::wide_ops`.
pub mod slice {
    pub use rerail_ukl_lanes::wide_ops::{
        classify_ascii128 as classify_ascii128_slice,
        classify_u4 as classify_u4_slice,
        count_eq_u8 as count_byte_slice,
        find_crlf_masks_u8,
        find_eq_masks_u8,
        try_stage1_ascii128_masks,
        try_stage1_ascii128_masks_hi,
        try_stage1_ascii128_masks_u16,
        try_stage1_ascii128_masks_utf8_cont,
    };

    /// Scan `src` for any byte in `delims` (`delims.len() <= 16`), writing matched offsets into `out`.
    /// Automatically dispatches to ARM64 SVE2 hardware `MATCH` when available.
    pub fn scan_delimiters_slice(src: &[u8], delims: &[u8], out: &mut Vec<u32>) {
        out.clear();
        #[cfg(target_arch = "aarch64")]
        if !delims.is_empty() && delims.len() <= 16 && rerail_ukl_lanes::sve2::available() {
            let mut pad = [delims[0]; 16];
            for (i, &d) in delims.iter().enumerate() {
                pad[i] = d;
            }
            let mut tmp = vec![0u32; src.len()];
            let n = unsafe { rerail_ukl_lanes::sve2::scan_delimiters_u8_sve2(src, &pad, &mut tmp) };
            tmp.truncate(n);
            *out = tmp;
            return;
        }
        // Fast 256-entry LUT or wide_ops ASCII-128 scan for non-SVE2 hosts:
        if delims.iter().all(|&b| b < 128) && src.len() >= 1024 {
            let mut lut = [0u8; 128];
            for &d in delims {
                lut[d as usize] = 1;
            }
            let mut flags = vec![0u8; src.len()];
            classify_ascii128_slice(&mut flags, src, &lut);
            let mut masks = vec![0u64; flags.len().div_ceil(64)];
            find_eq_masks_u8(&mut masks, &flags, 1);
            for (w, &m0) in masks.iter().enumerate() {
                let mut m = m0;
                while m != 0 {
                    let j = m.trailing_zeros();
                    m &= m - 1;
                    out.push((w * 64) as u32 + j);
                }
            }
            return;
        }
        for (i, &b) in src.iter().enumerate() {
            if delims.contains(&b) {
                out.push(i as u32);
            }
        }
    }
}

/// A backend: the 64-byte vector type and its operations.
///
/// # Safety
///
/// Each operation uses the backend's CPU instructions: call them only where the CPU runs the
/// backend (`Backend::runs`), as `dispatch!` does.
#[allow(clippy::missing_safety_doc, reason = "every operation's contract is the trait's, under `# Safety` above")]
pub unsafe trait Simd8x64 {
    /// 64 bytes.
    type V: Copy;
    /// Which backend this is.
    const BACKEND: Backend;

    /// 64 bytes from `b`.
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    unsafe fn load(b: &[u8; 64]) -> Self::V;
    /// Each byte is `x`.
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    unsafe fn splat(x: u8) -> Self::V;
    /// Byte by byte, `a == b`: `0xff` or `0`.
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    unsafe fn eq(a: Self::V, b: Self::V) -> Self::V;
    /// Byte by byte, `a & b`.
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    unsafe fn and(a: Self::V, b: Self::V) -> Self::V;
    /// Byte by byte, `a | b`.
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    unsafe fn or(a: Self::V, b: Self::V) -> Self::V;
    /// Each byte's high nibble (`b >> 4`).
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    unsafe fn high_nibbles(a: Self::V) -> Self::V;
    /// Each byte's low nibble (`b & 15`).
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    unsafe fn low_nibbles(a: Self::V) -> Self::V;
    /// Byte by byte, `table[i]` for each nibble `i` of `idx` (`vqtbl1q_u8`, `pshufb`).
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    unsafe fn lookup_16(idx: Self::V, table: &[u8; 16]) -> Self::V;
    /// Bit `i`: byte `i` is not 0.
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    unsafe fn nonzero(a: Self::V) -> u64;
    /// Bit `i`: byte `i`'s high bit (of a compare's result: it is true).
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    unsafe fn to_bitmask(a: Self::V) -> u64;
    /// True where `a & b` is not zero (NEON's `vtst`): a class test kept as a vector, so tests
    /// are combined before one `to_bitmask`.
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    unsafe fn test(a: Self::V, b: Self::V) -> Self::V;
    /// True where a byte is `x` or above, unsigned.
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    unsafe fn ge(a: Self::V, x: u8) -> Self::V;
    /// Bytes 1 to 63 of `a`, then `next`: each byte's next one (simdjson's `prev`, the other way),
    /// for a pair of bytes tested at once.
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    unsafe fn shift_in(a: Self::V, next: u8) -> Self::V;
    /// Byte by byte, `a ^ b`.
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    unsafe fn xor(a: Self::V, b: Self::V) -> Self::V;
    /// Each byte's `k`th byte before it (`k` 1, 2 or 3), the first `k` from the end of `before`, the
    /// block before (simdjson's `prev<N>`).
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    unsafe fn prev(a: Self::V, before: Self::V, k: usize) -> Self::V;
    /// Byte by byte, `a - b` saturated at 0: not zero where `a > b`, unsigned (simdjson's `gt_bits`).
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    unsafe fn gt_bits(a: Self::V, b: Self::V) -> Self::V;
    /// The 32 bytes at `b`: the bits of the bytes that are `x`, and of those that are `y` (simdjson's
    /// `backslash_and_quote::copy_and_find`, without the copy).
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    unsafe fn marks32(b: &[u8; 32], x: u8, y: u8) -> (u32, u32);

    /// Bit `i`: byte `i` is `x`.
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    #[inline(always)]
    unsafe fn eq_mask(a: Self::V, x: u8) -> u64 {
        unsafe { Self::to_bitmask(Self::eq(a, Self::splat(x))) }
    }

    /// Each byte's classes by simdjson's nibble tables: `lo[b & 15] & hi[b >> 4]`. A class is a bit
    /// set in both tables: the low nibbles and the high nibbles it holds.
    ///
    /// # Safety
    /// The CPU runs `Self::BACKEND`'s instructions (the backend `best` names, or one the target has).
    #[inline(always)]
    unsafe fn classify(a: Self::V, lo: &[u8; 16], hi: &[u8; 16]) -> Self::V {
        unsafe { Self::and(Self::lookup_16(Self::low_nibbles(a), lo), Self::lookup_16(Self::high_nibbles(a), hi)) }
    }
}

/// The backends: `Avx512` (512-bit AVX-512BW, runtime-dispatched on x86-64 CPUs that have it),
/// `Vector` (compile-time `rerail-simd`: NEON on aarch64, AVX2/SSE on x86-64), and `Fallback` for tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Backend {
    #[cfg(target_arch = "x86_64")]
    Avx512 = 0,
    Vector = 1,
    Fallback = 2,
}

/// Cached runtime check for AVX-512F + AVX-512BW on x86-64.
#[cfg(target_arch = "x86_64")]
#[inline(always)]
pub fn avx512_available() -> bool {
    use core::sync::atomic::{AtomicU8, Ordering};
    static CACHED: AtomicU8 = AtomicU8::new(0);
    match CACHED.load(Ordering::Relaxed) {
        1 => false,
        2 => true,
        _ => {
            let ok = std::is_x86_feature_detected!("avx512f") && std::is_x86_feature_detected!("avx512bw");
            CACHED.store(if ok { 2 } else { 1 }, Ordering::Relaxed);
            ok
        }
    }
}

impl Backend {
    /// Every backend, best first.
    #[cfg(target_arch = "x86_64")]
    pub const ALL: [Backend; 3] = [Backend::Avx512, Backend::Vector, Backend::Fallback];
    /// Every backend, best first.
    #[cfg(not(target_arch = "x86_64"))]
    pub const ALL: [Backend; 2] = [Backend::Vector, Backend::Fallback];

    /// Whether this CPU runs the backend.
    pub fn runs(self) -> bool {
        match self {
            #[cfg(target_arch = "x86_64")]
            Backend::Avx512 => avx512_available(),
            Backend::Vector | Backend::Fallback => true,
        }
    }
}

/// The best backend on this CPU.
pub fn best() -> Backend {
    #[cfg(target_arch = "x86_64")]
    if avx512_available() {
        return Backend::Avx512;
    }
    Backend::Vector
}

/// A kernel, compiled for `Avx512` (runtime-dispatched on x86-64), `Vector`, and `Fallback` (for tests).
///
/// ```ignore
/// #[inline(always)]
/// unsafe fn count<S: Simd8x64>(src: &[u8], x: u8) -> u32 { … }
/// rerail_simd8::dispatch! {
///     /// How many bytes of `src` are `x`.
///     pub fn count_x(src: &[u8], x: u8) -> u32 = count, on count_x_on;
/// }
/// ```
///
/// gives `count_x(src, x)` on the CPU's best backend (`Avx512` on AVX-512BW x86-64 CPUs, else `Vector`),
/// and `count_x_on(backend, src, x)` on a given one (for tests). The kernel must be `#[inline(always)]`,
/// so its operations inline into it.
#[macro_export]
macro_rules! dispatch {
    ($(#[$m:meta])* $vis:vis fn $name:ident($($arg:ident: $ty:ty),* $(,)?) -> $ret:ty = $kernel:ident, on $on:ident;) => {
        $(#[$m])*
        $vis fn $name($($arg: $ty),*) -> $ret {
            #[cfg(target_arch = "x86_64")]
            if $crate::avx512_available() {
                #[target_feature(enable = "avx512f,avx512bw")]
                unsafe fn __avx512($($arg: $ty),*) -> $ret {
                    // SAFETY: `avx512_available()` checked AVX-512F + AVX-512BW.
                    unsafe { $kernel::<$crate::Avx512>($($arg),*) }
                }
                // SAFETY: `avx512_available()` checked AVX-512F + AVX-512BW.
                return unsafe { __avx512($($arg),*) };
            }
            // SAFETY: `Vector` is the build's code, which this CPU runs.
            unsafe { $kernel::<$crate::Vector>($($arg),*) }
        }

        /// As the kernel's dispatched function, on `backend`.
        #[allow(dead_code)]
        $vis fn $on(backend: $crate::Backend, $($arg: $ty),*) -> Option<$ret> {
            match backend {
                #[cfg(target_arch = "x86_64")]
                $crate::Backend::Avx512 => {
                    if !$crate::avx512_available() {
                        return None;
                    }
                    #[target_feature(enable = "avx512f,avx512bw")]
                    unsafe fn __avx512($($arg: $ty),*) -> $ret {
                        unsafe { $kernel::<$crate::Avx512>($($arg),*) }
                    }
                    // SAFETY: `avx512_available()` checked above.
                    Some(unsafe { __avx512($($arg),*) })
                }
                // SAFETY: `Vector` is the build's code, which this CPU runs.
                $crate::Backend::Vector => Some(unsafe { $kernel::<$crate::Vector>($($arg),*) }),
                // SAFETY: the fallback is plain Rust.
                $crate::Backend::Fallback => Some(unsafe { $kernel::<$crate::Fallback>($($arg),*) }),
            }
        }
    };
}

/// 512-bit AVX-512BW `Simd8x64` backend: 64 bytes in ONE `zmm` register (`_mm512_shuffle_epi8`,
/// `_mm512_cmpeq_epi8_mask`, `_mm512_test_epi8_mask`, `_mm512_movepi8_mask`), automatically
/// runtime-dispatched by `dispatch!` across all 17 language lexers and format-16 tape scanning.
#[cfg(target_arch = "x86_64")]
pub struct Avx512;

#[cfg(target_arch = "x86_64")]
unsafe impl Simd8x64 for Avx512 {
    type V = core::arch::x86_64::__m512i;
    const BACKEND: Backend = Backend::Avx512;

    #[inline(always)]
    unsafe fn load(b: &[u8; 64]) -> Self::V {
        unsafe { core::arch::x86_64::_mm512_loadu_si512(b.as_ptr().cast()) }
    }
    #[inline(always)]
    unsafe fn splat(x: u8) -> Self::V {
        unsafe { core::arch::x86_64::_mm512_set1_epi8(x as i8) }
    }
    #[inline(always)]
    unsafe fn eq(a: Self::V, b: Self::V) -> Self::V {
        use core::arch::x86_64::*;
        unsafe { _mm512_movm_epi8(_mm512_cmpeq_epi8_mask(a, b)) }
    }
    #[inline(always)]
    unsafe fn and(a: Self::V, b: Self::V) -> Self::V {
        unsafe { core::arch::x86_64::_mm512_and_si512(a, b) }
    }
    #[inline(always)]
    unsafe fn or(a: Self::V, b: Self::V) -> Self::V {
        unsafe { core::arch::x86_64::_mm512_or_si512(a, b) }
    }
    #[inline(always)]
    unsafe fn xor(a: Self::V, b: Self::V) -> Self::V {
        unsafe { core::arch::x86_64::_mm512_xor_si512(a, b) }
    }
    #[inline(always)]
    unsafe fn high_nibbles(a: Self::V) -> Self::V {
        use core::arch::x86_64::*;
        unsafe { _mm512_and_si512(_mm512_srli_epi16::<4>(a), _mm512_set1_epi8(0x0f)) }
    }
    #[inline(always)]
    unsafe fn low_nibbles(a: Self::V) -> Self::V {
        use core::arch::x86_64::*;
        unsafe { _mm512_and_si512(a, _mm512_set1_epi8(0x0f)) }
    }
    #[inline(always)]
    unsafe fn lookup_16(idx: Self::V, table: &[u8; 16]) -> Self::V {
        use core::arch::x86_64::*;
        unsafe {
            let t = _mm512_broadcast_i32x4(_mm_loadu_si128(table.as_ptr().cast()));
            _mm512_shuffle_epi8(t, _mm512_and_si512(idx, _mm512_set1_epi8(0x0f)))
        }
    }
    #[inline(always)]
    unsafe fn nonzero(a: Self::V) -> u64 {
        unsafe { core::arch::x86_64::_mm512_test_epi8_mask(a, a) }
    }
    #[inline(always)]
    unsafe fn to_bitmask(a: Self::V) -> u64 {
        unsafe { core::arch::x86_64::_mm512_movepi8_mask(a) }
    }
    #[inline(always)]
    unsafe fn test(a: Self::V, b: Self::V) -> Self::V {
        use core::arch::x86_64::*;
        unsafe { _mm512_movm_epi8(_mm512_test_epi8_mask(a, b)) }
    }
    #[inline(always)]
    unsafe fn ge(a: Self::V, x: u8) -> Self::V {
        use core::arch::x86_64::*;
        unsafe { _mm512_movm_epi8(_mm512_cmpge_epu8_mask(a, _mm512_set1_epi8(x as i8))) }
    }
    #[inline(always)]
    unsafe fn shift_in(a: Self::V, next: u8) -> Self::V {
        use core::arch::x86_64::*;
        unsafe {
            let next_v = _mm512_set1_epi8(next as i8);
            let hi = _mm512_alignr_epi32::<4>(next_v, a);
            _mm512_alignr_epi8::<1>(hi, a)
        }
    }
    #[inline(always)]
    unsafe fn prev(a: Self::V, before: Self::V, k: usize) -> Self::V {
        use core::arch::x86_64::*;
        unsafe {
            let lo = _mm512_alignr_epi32::<12>(a, before);
            match k {
                1 => _mm512_alignr_epi8::<15>(a, lo),
                2 => _mm512_alignr_epi8::<14>(a, lo),
                3 => _mm512_alignr_epi8::<13>(a, lo),
                _ => unreachable!("prev of 1, 2 or 3 bytes"),
            }
        }
    }
    #[inline(always)]
    unsafe fn gt_bits(a: Self::V, b: Self::V) -> Self::V {
        unsafe { core::arch::x86_64::_mm512_subs_epu8(a, b) }
    }
    #[inline(always)]
    unsafe fn marks32(b: &[u8; 32], x: u8, y: u8) -> (u32, u32) {
        use core::arch::x86_64::*;
        unsafe {
            let v = _mm256_loadu_si256(b.as_ptr().cast());
            let mx = _mm256_movemask_epi8(_mm256_cmpeq_epi8(v, _mm256_set1_epi8(x as i8))) as u32;
            let my = _mm256_movemask_epi8(_mm256_cmpeq_epi8(v, _mm256_set1_epi8(y as i8))) as u32;
            (mx, my)
        }
    }
    #[inline(always)]
    unsafe fn eq_mask(a: Self::V, x: u8) -> u64 {
        use core::arch::x86_64::*;
        unsafe { _mm512_cmpeq_epi8_mask(a, _mm512_set1_epi8(x as i8)) }
    }
    #[inline(always)]
    unsafe fn classify(a: Self::V, lo: &[u8; 16], hi: &[u8; 16]) -> Self::V {
        use core::arch::x86_64::*;
        unsafe {
            let mask = _mm512_set1_epi8(0x0f);
            let lo_t = _mm512_broadcast_i32x4(_mm_loadu_si128(lo.as_ptr().cast()));
            let hi_t = _mm512_broadcast_i32x4(_mm_loadu_si128(hi.as_ptr().cast()));
            let l = _mm512_shuffle_epi8(lo_t, _mm512_and_si512(a, mask));
            let h = _mm512_shuffle_epi8(hi_t, _mm512_and_si512(_mm512_srli_epi16::<4>(a), mask));
            _mm512_and_si512(l, h)
        }
    }
}

/// `std::simd`'s interface (`rerail-simd`): each operation `portable`'s, the build's target's vector code.
pub struct Vector;

unsafe impl Simd8x64 for Vector {
    type V = portable::V;
    const BACKEND: Backend = Backend::Vector;

    #[inline(always)]
    unsafe fn load(b: &[u8; 64]) -> Self::V {
        portable::load(b)
    }
    #[inline(always)]
    unsafe fn splat(x: u8) -> Self::V {
        portable::splat(x)
    }
    #[inline(always)]
    unsafe fn eq(a: Self::V, b: Self::V) -> Self::V {
        portable::eq(a, b)
    }
    #[inline(always)]
    unsafe fn and(a: Self::V, b: Self::V) -> Self::V {
        portable::and(a, b)
    }
    #[inline(always)]
    unsafe fn or(a: Self::V, b: Self::V) -> Self::V {
        portable::or(a, b)
    }
    #[inline(always)]
    unsafe fn high_nibbles(a: Self::V) -> Self::V {
        portable::high_nibbles(a)
    }
    #[inline(always)]
    unsafe fn low_nibbles(a: Self::V) -> Self::V {
        portable::low_nibbles(a)
    }
    #[inline(always)]
    unsafe fn lookup_16(idx: Self::V, table: &[u8; 16]) -> Self::V {
        portable::lookup_16(idx, table)
    }
    #[inline(always)]
    unsafe fn nonzero(a: Self::V) -> u64 {
        portable::nonzero(a)
    }
    #[inline(always)]
    unsafe fn to_bitmask(a: Self::V) -> u64 {
        portable::to_bitmask(a)
    }
    #[inline(always)]
    unsafe fn test(a: Self::V, b: Self::V) -> Self::V {
        portable::test(a, b)
    }
    #[inline(always)]
    unsafe fn ge(a: Self::V, x: u8) -> Self::V {
        portable::ge(a, x)
    }
    #[inline(always)]
    unsafe fn shift_in(a: Self::V, next: u8) -> Self::V {
        portable::shift_in(a, next)
    }
    #[inline(always)]
    unsafe fn xor(a: Self::V, b: Self::V) -> Self::V {
        portable::xor(a, b)
    }
    #[inline(always)]
    unsafe fn prev(a: Self::V, before: Self::V, k: usize) -> Self::V {
        portable::prev(a, before, k)
    }
    #[inline(always)]
    unsafe fn gt_bits(a: Self::V, b: Self::V) -> Self::V {
        portable::gt_bits(a, b)
    }
    #[inline(always)]
    unsafe fn marks32(b: &[u8; 32], x: u8, y: u8) -> (u32, u32) {
        portable::marks32(b, x, y)
    }
    #[inline(always)]
    unsafe fn eq_mask(a: Self::V, x: u8) -> u64 {
        portable::eq_mask(a, x)
    }
    #[inline(always)]
    unsafe fn classify(a: Self::V, lo: &[u8; 16], hi: &[u8; 16]) -> Self::V {
        portable::classify(a, lo, hi)
    }
}

/// simdjson's fallback: the bytes one by one.
pub struct Fallback;

unsafe impl Simd8x64 for Fallback {
    type V = [u8; 64];
    const BACKEND: Backend = Backend::Fallback;

    #[inline(always)]
    unsafe fn load(b: &[u8; 64]) -> Self::V {
        *b
    }
    #[inline(always)]
    unsafe fn splat(x: u8) -> Self::V {
        [x; 64]
    }
    #[inline(always)]
    unsafe fn eq(a: Self::V, b: Self::V) -> Self::V {
        std::array::from_fn(|i| if a[i] == b[i] { 0xff } else { 0 })
    }
    #[inline(always)]
    unsafe fn and(a: Self::V, b: Self::V) -> Self::V {
        std::array::from_fn(|i| a[i] & b[i])
    }
    #[inline(always)]
    unsafe fn or(a: Self::V, b: Self::V) -> Self::V {
        std::array::from_fn(|i| a[i] | b[i])
    }
    #[inline(always)]
    unsafe fn high_nibbles(a: Self::V) -> Self::V {
        a.map(|b| b >> 4)
    }
    #[inline(always)]
    unsafe fn low_nibbles(a: Self::V) -> Self::V {
        a.map(|b| b & 15)
    }
    #[inline(always)]
    unsafe fn lookup_16(idx: Self::V, table: &[u8; 16]) -> Self::V {
        idx.map(|i| table[usize::from(i & 15)])
    }
    #[inline(always)]
    unsafe fn nonzero(a: Self::V) -> u64 {
        a.iter().enumerate().fold(0, |m, (i, &b)| m | u64::from(b != 0) << i)
    }
    #[inline(always)]
    unsafe fn to_bitmask(a: Self::V) -> u64 {
        a.iter().enumerate().fold(0, |m, (i, &b)| m | u64::from(b >> 7) << i)
    }
    #[inline(always)]
    unsafe fn test(a: Self::V, b: Self::V) -> Self::V {
        std::array::from_fn(|i| if a[i] & b[i] != 0 { 0xff } else { 0 })
    }
    #[inline(always)]
    unsafe fn ge(a: Self::V, x: u8) -> Self::V {
        a.map(|b| if b >= x { 0xff } else { 0 })
    }
    #[inline(always)]
    unsafe fn shift_in(a: Self::V, next: u8) -> Self::V {
        std::array::from_fn(|i| if i < 63 { a[i + 1] } else { next })
    }
    #[inline(always)]
    unsafe fn xor(a: Self::V, b: Self::V) -> Self::V {
        std::array::from_fn(|i| a[i] ^ b[i])
    }
    #[inline(always)]
    unsafe fn gt_bits(a: Self::V, b: Self::V) -> Self::V {
        std::array::from_fn(|i| a[i].saturating_sub(b[i]))
    }
    #[inline(always)]
    unsafe fn marks32(b: &[u8; 32], x: u8, y: u8) -> (u32, u32) {
        b.iter().enumerate().fold((0, 0), |(mx, my), (i, &c)| (mx | u32::from(c == x) << i, my | u32::from(c == y) << i))
    }
    #[inline(always)]
    unsafe fn prev(a: Self::V, before: Self::V, k: usize) -> Self::V {
        std::array::from_fn(|i| if i >= k { a[i - k] } else { before[64 + i - k] })
    }
    /// 8 bytes a word (SWAR): each equal byte's low bit, the 8 gathered into one byte by a
    /// multiply.
    #[inline(always)]
    unsafe fn eq_mask(a: Self::V, x: u8) -> u64 {
        const LO7: u64 = 0x7f7f_7f7f_7f7f_7f7f;
        const ONES: u64 = 0x0101_0101_0101_0101;
        let mut m = 0;
        for k in 0..8 {
            let w = u64::from_le_bytes(a[8 * k..8 * k + 8].try_into().expect("8 bytes"));
            let v = w ^ (ONES * u64::from(x));
            let hit = (!(((v & LO7) + LO7) | v) >> 7) & ONES;
            m |= (hit.wrapping_mul(0x0102_0408_1020_4080) >> 56) << (8 * k);
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Per backend: the masks of `eq`, `classify`, `nonzero`, `test`, `ge`, `shift_in`, `xor`, `prev`, `gt_bits` and
    /// `marks32` over a block.
    #[inline(always)]
    unsafe fn masks<S: Simd8x64>(b: &[u8; 64]) -> [u64; 14] {
        const LO: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 3, 5, 9, 17, 33, 65, 129, 255];
        const HI: [u8; 16] = [255, 1, 2, 4, 8, 16, 32, 64, 128, 6, 10, 18, 34, 66, 130, 0];
        unsafe {
            let v = S::load(b);
            let c = S::classify(v, &LO, &HI);
            [
                S::eq_mask(v, b'x'),
                S::nonzero(c),
                S::nonzero(S::and(c, S::splat(0x11))),
                S::to_bitmask(S::or(S::eq(v, S::splat(b'{')), S::eq(v, S::splat(0x80)))),
                S::to_bitmask(S::test(c, S::splat(0x11))),
                S::to_bitmask(S::or(S::ge(v, 0x80), S::ge(v, 0x7b))),
                S::eq_mask(S::shift_in(v, b'x'), b'x'),
                S::eq_mask(S::xor(v, S::splat(b'x' ^ b'{')), b'{'),
                S::eq_mask(S::prev(v, S::splat(b'x'), 1), b'x'),
                S::eq_mask(S::prev(v, S::splat(b'x'), 2), b'x'),
                S::eq_mask(S::prev(v, S::splat(b'x'), 3), b'x'),
                S::nonzero(S::gt_bits(v, S::splat(0x7b))),
                u64::from(S::marks32(b[..32].try_into().expect("32 bytes"), b'x', b'{').0) | u64::from(S::marks32(b[32..].try_into().expect("32 bytes"), b'x', b'{').0) << 32,
                u64::from(S::marks32(b[..32].try_into().expect("32 bytes"), b'x', 0x80).1) | u64::from(S::marks32(b[32..].try_into().expect("32 bytes"), b'x', 0x80).1) << 32,
            ]
        }
    }

    dispatch! {
        fn block_masks(b: &[u8; 64]) -> [u64; 14] = masks, on block_masks_on;
    }

    #[test]
    fn every_backend_the_cpu_runs_gives_the_fallbacks_masks() {
        let mut ran = Vec::new();
        let mut b = [0u8; 64];
        let mut x = 0x2545_f491_4f6c_dd1du64;
        for _ in 0..2000 {
            for c in &mut b {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                *c = [b'x', b'{', 0x80, (x >> 8) as u8][(x % 4) as usize];
            }
            // The fallback's SWAR compare, as a byte by byte one.
            for x in [b'x', b'{', 0x80, (x >> 8) as u8, 0, 0xff] {
                let bytes = (0..64).fold(0u64, |m, i| m | u64::from(b[i] == x) << i);
                // SAFETY: the fallback is plain Rust.
                assert_eq!(unsafe { Fallback::eq_mask(Fallback::load(&b), x) }, bytes);
            }
            let want = block_masks_on(Backend::Fallback, &b).unwrap();
            assert_eq!(want[5], (0..64).fold(0u64, |m, i| m | u64::from(b[i] >= 0x7b) << i));
            assert_eq!(want[6], (0..64).fold(0u64, |m, i| m | u64::from(b.get(i + 1).copied().unwrap_or(b'x') == b'x') << i));
            assert_eq!(want[7], (0..64).fold(0u64, |m, i| m | u64::from(b[i] == b'x') << i));
            for k in 1..=3 {
                assert_eq!(want[7 + k], (0..64).fold(0u64, |m, i| m | u64::from(i < k || b[i - k] == b'x') << i));
            }
            assert_eq!(want[11], (0..64).fold(0u64, |m, i| m | u64::from(b[i] > 0x7b) << i), "gt_bits");
            assert_eq!(want[12], (0..64).fold(0u64, |m, i| m | u64::from(b[i] == b'x') << i), "marks32's first");
            assert_eq!(want[13], (0..64).fold(0u64, |m, i| m | u64::from(b[i] == 0x80) << i), "marks32's second");
            assert_eq!(block_masks(&b), want);
            for be in Backend::ALL {
                if let Some(got) = block_masks_on(be, &b) {
                    assert_eq!(got, want, "{be:?}");
                    if !ran.contains(&be) {
                        ran.push(be);
                    }
                }
            }
        }
        eprintln!("backends run: {ran:?}, best {:?}", best());
        assert!(ran.contains(&best()));
    }

    #[test]
    fn a3_slice_classify_and_scan_delimiters_match_scalar() {
        let mut src = Vec::with_capacity(65_555);
        for i in 0..65_555usize {
            src.push(match i % 37 {
                0 => b'{',
                5 => b'}',
                11 => b'(',
                17 => b')',
                23 => b';',
                29 => b'\n',
                31 => 0xC3, // non-ASCII UTF-8 lead byte
                _ => b'a' + (i % 26) as u8,
            });
        }
        let mut lut128 = [0u8; 128];
        for &b in b"{}();,\n" {
            lut128[b as usize] = 1;
        }
        for b in b'a'..=b'z' {
            lut128[b as usize] = 2;
        }
        let mut got_cls = vec![0u8; src.len()];
        crate::slice::classify_ascii128_slice(&mut got_cls, &src, &lut128);
        let want_cls: Vec<u8> = src.iter().map(|&b| if b < 128 { lut128[b as usize] } else { 0 }).collect();
        assert_eq!(got_cls, want_cls);

        let delims = b"{}();\n";
        let mut got_pos = Vec::new();
        crate::slice::scan_delimiters_slice(&src, delims, &mut got_pos);
        let want_pos: Vec<u32> = src
            .iter()
            .enumerate()
            .filter_map(|(i, b)| delims.contains(b).then_some(i as u32))
            .collect();
        assert_eq!(got_pos, want_pos);
    }
}
