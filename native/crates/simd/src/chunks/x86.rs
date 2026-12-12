//! The x86-64 chunks: a lane type's chunk is one 128-bit register (SSE2, every x86-64), its operations SSE2's, or a
//! later extension's where the build enables it (`target_feature`: SSE4.1's 32-bit products, minimums and 64-bit
//! equality, SSE4.2's 64-bit compares, AVX2's shifts by each lane's own amount). An operation with no instruction in
//! the build's set is each lane's (`bin_lanes`), as the generic fallback's. With AVX2 (the engine's x86-64-v3 build)
//! a wide chunk is one 256-bit register, two chunks (`Chunks::W`): the driver takes them first.
use super::*;
use core::arch::x86_64::*;

#[inline(always)]
unsafe fn ld<T>(p: *const T) -> __m128i {
    unsafe { _mm_loadu_si128(p.cast()) }
}
#[inline(always)]
unsafe fn st<T>(p: *mut T, v: __m128i) {
    unsafe { _mm_storeu_si128(p.cast(), v) }
}
#[inline(always)]
fn ones() -> __m128i {
    unsafe { _mm_set1_epi32(-1) }
}
#[inline(always)]
fn zero() -> __m128i {
    unsafe { _mm_setzero_si128() }
}
#[inline(always)]
fn not(a: __m128i) -> __m128i {
    unsafe { _mm_xor_si128(a, ones()) }
}
/// `m`'s lanes of `x`, the rest of `y`.
#[inline(always)]
fn sel(m: __m128i, x: __m128i, y: __m128i) -> __m128i {
    unsafe { _mm_or_si128(_mm_and_si128(m, x), _mm_andnot_si128(m, y)) }
}
#[allow(dead_code)]
/// Whether every 32-bit lane of `b` is its first: a shift by one amount, which SSE2 has.
#[inline(always)]
fn uniform32(b: __m128i) -> bool {
    unsafe { _mm_movemask_epi8(_mm_cmpeq_epi32(b, _mm_shuffle_epi32::<0>(b))) == 0xffff }
}
#[allow(dead_code)]
#[inline(always)]
fn uniform64(b: __m128i) -> bool {
    unsafe { _mm_movemask_epi8(_mm_cmpeq_epi32(b, _mm_shuffle_epi32::<0b01_00_01_00>(b))) == 0xffff }
}
/// The low lane of `b` as a shift count (the register's low 64 bits).
#[allow(dead_code)]
#[inline(always)]
fn count(b: __m128i) -> __m128i {
    unsafe { _mm_move_epi64(b) }
}

// ---- 8-bit lanes. ----

mod w8 {
    use super::*;
    #[inline(always)]
    pub fn mul(a: __m128i, b: __m128i) -> __m128i {
        unsafe {
            let even = _mm_mullo_epi16(a, b);
            let odd = _mm_mullo_epi16(_mm_srli_epi16::<8>(a), _mm_srli_epi16::<8>(b));
            _mm_or_si128(_mm_and_si128(even, _mm_set1_epi16(0xff)), _mm_slli_epi16::<8>(odd))
        }
    }
    #[inline(always)]
    pub fn lt(a: __m128i, b: __m128i, signed: bool) -> __m128i {
        unsafe {
            if signed {
                _mm_cmplt_epi8(a, b)
            } else {
                let f = _mm_set1_epi8(i8::MIN);
                _mm_cmplt_epi8(_mm_xor_si128(a, f), _mm_xor_si128(b, f))
            }
        }
    }
    #[inline(always)]
    pub fn min(a: __m128i, b: __m128i, signed: bool) -> __m128i {
        if signed { sel(lt(a, b, true), a, b) } else { unsafe { _mm_min_epu8(a, b) } }
    }
    #[inline(always)]
    pub fn max(a: __m128i, b: __m128i, signed: bool) -> __m128i {
        if signed { sel(lt(a, b, true), b, a) } else { unsafe { _mm_max_epu8(a, b) } }
    }
    #[inline(always)]
    pub fn zeros(a: __m128i) -> u32 {
        unsafe { _mm_movemask_epi8(_mm_cmpeq_epi8(a, zero())) as u32 }
    }
    /// `a` shifted by `b` (modulo 8) where every lane of `b` is one amount (x86 has no shift of each byte by its own):
    /// the 16-bit shift and the bits that crossed from the next byte masked off; an arithmetic shift is the logical
    /// one with the sign bit's place subtracted back (`(u ^ m) - m`). None where the amounts differ.
    #[inline(always)]
    pub fn shift(a: __m128i, b: __m128i, left: bool, signed: bool) -> Option<__m128i> {
        unsafe {
            let b = _mm_and_si128(b, _mm_set1_epi8(7));
            let k = (_mm_cvtsi128_si32(b) & 7) as u32;
            if _mm_movemask_epi8(_mm_cmpeq_epi8(b, _mm_set1_epi8(k as i8))) != 0xffff {
                return None;
            }
            Some(shift_by(a, k, left, signed))
        }
    }
    /// `a` shifted by `k` (below 8).
    #[inline(always)]
    pub fn shift_by(a: __m128i, k: u32, left: bool, signed: bool) -> __m128i {
        unsafe {
            let c = _mm_cvtsi32_si128(k as i32);
            if left {
                _mm_and_si128(_mm_sll_epi16(a, c), _mm_set1_epi8((0xffu8 << k) as i8))
            } else {
                let u = _mm_and_si128(_mm_srl_epi16(a, c), _mm_set1_epi8((0xffu8 >> k) as i8));
                if signed {
                    let m = _mm_set1_epi8((0x80u8 >> k) as i8);
                    _mm_sub_epi8(_mm_xor_si128(u, m), m)
                } else {
                    u
                }
            }
        }
    }
}

// ---- 16-bit lanes. ----

mod w16 {
    use super::*;
    #[inline(always)]
    pub fn mul(a: __m128i, b: __m128i) -> __m128i {
        unsafe { _mm_mullo_epi16(a, b) }
    }
    #[inline(always)]
    pub fn lt(a: __m128i, b: __m128i, signed: bool) -> __m128i {
        unsafe {
            if signed {
                _mm_cmplt_epi16(a, b)
            } else {
                let f = _mm_set1_epi16(i16::MIN);
                _mm_cmplt_epi16(_mm_xor_si128(a, f), _mm_xor_si128(b, f))
            }
        }
    }
    #[inline(always)]
    pub fn min(a: __m128i, b: __m128i, signed: bool) -> __m128i {
        if signed {
            unsafe { _mm_min_epi16(a, b) }
        } else {
            #[cfg(target_feature = "sse4.1")]
            unsafe {
                _mm_min_epu16(a, b)
            }
            #[cfg(not(target_feature = "sse4.1"))]
            {
                sel(lt(a, b, false), a, b)
            }
        }
    }
    #[inline(always)]
    pub fn max(a: __m128i, b: __m128i, signed: bool) -> __m128i {
        if signed {
            unsafe { _mm_max_epi16(a, b) }
        } else {
            #[cfg(target_feature = "sse4.1")]
            unsafe {
                _mm_max_epu16(a, b)
            }
            #[cfg(not(target_feature = "sse4.1"))]
            {
                sel(lt(a, b, false), b, a)
            }
        }
    }
    #[inline(always)]
    pub fn zeros(a: __m128i) -> u32 {
        unsafe {
            let z = _mm_cmpeq_epi16(a, zero());
            let packed = _mm_packs_epi16(z, z);
            (_mm_movemask_epi8(packed) as u32) & 0xff
        }
    }
    #[inline(always)]
    pub fn shift(a: __m128i, b: __m128i, left: bool, signed: bool) -> Option<__m128i> {
        unsafe {
            let b = _mm_and_si128(b, _mm_set1_epi16(15));
            let k = (_mm_cvtsi128_si32(b) & 15) as i16;
            if _mm_movemask_epi8(_mm_cmpeq_epi16(b, _mm_set1_epi16(k))) != 0xffff {
                return None;
            }
            let c = _mm_cvtsi32_si128(k as i32);
            Some(if left {
                _mm_sll_epi16(a, c)
            } else if signed {
                _mm_sra_epi16(a, c)
            } else {
                _mm_srl_epi16(a, c)
            })
        }
    }
}

// ---- 32-bit lanes. ----

mod w32 {
    use super::*;
    #[inline(always)]
    pub fn mul(a: __m128i, b: __m128i) -> __m128i {
        #[cfg(target_feature = "sse4.1")]
        unsafe {
            _mm_mullo_epi32(a, b)
        }
        #[cfg(not(target_feature = "sse4.1"))]
        unsafe {
            let p02 = _mm_mul_epu32(a, b);
            let p13 = _mm_mul_epu32(_mm_srli_epi64::<32>(a), _mm_srli_epi64::<32>(b));
            _mm_unpacklo_epi32(_mm_shuffle_epi32::<0b00_00_10_00>(p02), _mm_shuffle_epi32::<0b00_00_10_00>(p13))
        }
    }
    /// `a` shifted by each lane of `b` (modulo 32); none where the build has no instruction for it.
    #[inline(always)]
    pub fn shift(a: __m128i, b: __m128i, left: bool, signed: bool) -> Option<__m128i> {
        unsafe {
            let b = _mm_and_si128(b, _mm_set1_epi32(31));
            #[cfg(target_feature = "avx2")]
            {
                Some(if left {
                    _mm_sllv_epi32(a, b)
                } else if signed {
                    _mm_srav_epi32(a, b)
                } else {
                    _mm_srlv_epi32(a, b)
                })
            }
            #[cfg(not(target_feature = "avx2"))]
            {
                if !uniform32(b) {
                    return None;
                }
                let c = _mm_and_si128(b, _mm_set_epi32(0, 0, 0, -1));
                Some(if left {
                    _mm_sll_epi32(a, c)
                } else if signed {
                    _mm_sra_epi32(a, c)
                } else {
                    _mm_srl_epi32(a, c)
                })
            }
        }
    }
    #[inline(always)]
    pub fn lt(a: __m128i, b: __m128i, signed: bool) -> __m128i {
        unsafe {
            if signed {
                _mm_cmplt_epi32(a, b)
            } else {
                let f = _mm_set1_epi32(i32::MIN);
                _mm_cmplt_epi32(_mm_xor_si128(a, f), _mm_xor_si128(b, f))
            }
        }
    }
    #[inline(always)]
    pub fn min(a: __m128i, b: __m128i, signed: bool) -> __m128i {
        #[cfg(target_feature = "sse4.1")]
        unsafe {
            if signed { _mm_min_epi32(a, b) } else { _mm_min_epu32(a, b) }
        }
        #[cfg(not(target_feature = "sse4.1"))]
        sel(lt(a, b, signed), a, b)
    }
    #[inline(always)]
    pub fn max(a: __m128i, b: __m128i, signed: bool) -> __m128i {
        #[cfg(target_feature = "sse4.1")]
        unsafe {
            if signed { _mm_max_epi32(a, b) } else { _mm_max_epu32(a, b) }
        }
        #[cfg(not(target_feature = "sse4.1"))]
        sel(lt(a, b, signed), b, a)
    }
    /// The zero lanes, a bit each.
    #[inline(always)]
    pub fn zeros(a: __m128i) -> u32 {
        unsafe { _mm_movemask_ps(_mm_castsi128_ps(_mm_cmpeq_epi32(a, zero()))) as u32 }
    }
}

// ---- 64-bit lanes. ----

mod w64 {
    use super::*;
    /// A 64-bit product from 32-bit ones: the low halves' whole product, the cross products a word up.
    #[inline(always)]
    pub fn mul(a: __m128i, b: __m128i) -> __m128i {
        unsafe {
            let lo = _mm_mul_epu32(a, b);
            let cross = _mm_add_epi64(_mm_mul_epu32(_mm_srli_epi64::<32>(a), b), _mm_mul_epu32(a, _mm_srli_epi64::<32>(b)));
            _mm_add_epi64(lo, _mm_slli_epi64::<32>(cross))
        }
    }
    /// Each lane all ones where negative: its high word's sign, spread.
    #[inline(always)]
    fn sign(a: __m128i) -> __m128i {
        unsafe { _mm_shuffle_epi32::<0b11_11_01_01>(_mm_srai_epi32::<31>(a)) }
    }
    /// `a` shifted by each lane of `b` (modulo 64): an arithmetic shift is the logical one of `a ^ s`, `^ s` again
    /// (`s` the sign); none where the build has no instruction for it.
    #[inline(always)]
    pub fn shift(a: __m128i, b: __m128i, left: bool, signed: bool) -> Option<__m128i> {
        unsafe {
            let b = _mm_and_si128(b, _mm_set1_epi64x(63));
            let s = if signed && !left { sign(a) } else { zero() };
            let x = _mm_xor_si128(a, s);
            #[cfg(target_feature = "avx2")]
            let r = if left { _mm_sllv_epi64(x, b) } else { _mm_srlv_epi64(x, b) };
            #[cfg(not(target_feature = "avx2"))]
            let r = {
                if !uniform64(b) {
                    return None;
                }
                let c = count(b);
                if left { _mm_sll_epi64(x, c) } else { _mm_srl_epi64(x, c) }
            };
            Some(_mm_xor_si128(r, s))
        }
    }
    #[inline(always)]
    pub fn eq(a: __m128i, b: __m128i) -> __m128i {
        #[cfg(target_feature = "sse4.1")]
        unsafe {
            _mm_cmpeq_epi64(a, b)
        }
        #[cfg(not(target_feature = "sse4.1"))]
        unsafe {
            let c = _mm_cmpeq_epi32(a, b);
            _mm_and_si128(c, _mm_shuffle_epi32::<0b10_11_00_01>(c))
        }
    }
    /// `a < b`; none without SSE4.2's compare.
    #[inline(always)]
    #[allow(unused_variables)]
    pub fn lt(a: __m128i, b: __m128i, signed: bool) -> Option<__m128i> {
        #[cfg(target_feature = "sse4.2")]
        unsafe {
            Some(if signed {
                _mm_cmpgt_epi64(b, a)
            } else {
                let f = _mm_set1_epi64x(i64::MIN);
                _mm_cmpgt_epi64(_mm_xor_si128(b, f), _mm_xor_si128(a, f))
            })
        }
        #[cfg(not(target_feature = "sse4.2"))]
        None
    }
    /// The zero lanes, a bit each.
    #[inline(always)]
    pub fn zeros(a: __m128i) -> u32 {
        unsafe { _mm_movemask_pd(_mm_castsi128_pd(eq(a, zero()))) as u32 }
    }
}

// ---- AVX2: a wide chunk, one 256-bit register (two chunks). ----

#[cfg(target_feature = "avx2")]
mod y {
    use core::arch::x86_64::*;
    #[inline(always)]
    pub unsafe fn ld<T>(p: *const T) -> __m256i {
        unsafe { _mm256_loadu_si256(p.cast()) }
    }
    #[inline(always)]
    pub unsafe fn st<T>(p: *mut T, v: __m256i) {
        unsafe { _mm256_storeu_si256(p.cast(), v) }
    }
    #[inline(always)]
    pub fn zero() -> __m256i {
        unsafe { _mm256_setzero_si256() }
    }
    #[inline(always)]
    pub fn not(a: __m256i) -> __m256i {
        unsafe { _mm256_xor_si256(a, _mm256_set1_epi32(-1)) }
    }
    /// `m`'s lanes of `x`, the rest of `y`.
    #[inline(always)]
    pub fn sel(m: __m256i, x: __m256i, y: __m256i) -> __m256i {
        unsafe { _mm256_blendv_epi8(y, x, m) }
    }

    pub mod w8 {
        use super::*;
        #[inline(always)]
        pub fn add(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_add_epi8(a, b) }
        }
        #[inline(always)]
        pub fn sub(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_sub_epi8(a, b) }
        }
        #[inline(always)]
        pub fn mul(a: __m256i, b: __m256i) -> __m256i {
            unsafe {
                let even = _mm256_mullo_epi16(a, b);
                let odd = _mm256_mullo_epi16(_mm256_srli_epi16::<8>(a), _mm256_srli_epi16::<8>(b));
                _mm256_or_si256(_mm256_and_si256(even, _mm256_set1_epi16(0xff)), _mm256_slli_epi16::<8>(odd))
            }
        }
        /// `a` shifted by `b` (modulo 8) where every lane of `b` is one amount, as the chunk's (`super::super::w8`).
        #[inline(always)]
        pub fn shift(a: __m256i, b: __m256i, left: bool, signed: bool) -> Option<__m256i> {
            unsafe {
                let b = _mm256_and_si256(b, _mm256_set1_epi8(7));
                let k = (_mm256_cvtsi256_si32(b) & 7) as u32;
                if _mm256_movemask_epi8(_mm256_cmpeq_epi8(b, _mm256_set1_epi8(k as i8))) != -1 {
                    return None;
                }
                Some(shift_by(a, k, left, signed))
            }
        }
        /// `a` shifted by `k` (below 8).
        #[inline(always)]
        pub fn shift_by(a: __m256i, k: u32, left: bool, signed: bool) -> __m256i {
            unsafe {
                let c = _mm_cvtsi32_si128(k as i32);
                if left {
                    _mm256_and_si256(_mm256_sll_epi16(a, c), _mm256_set1_epi8((0xffu8 << k) as i8))
                } else {
                    let u = _mm256_and_si256(_mm256_srl_epi16(a, c), _mm256_set1_epi8((0xffu8 >> k) as i8));
                    if signed {
                        let m = _mm256_set1_epi8((0x80u8 >> k) as i8);
                        _mm256_sub_epi8(_mm256_xor_si256(u, m), m)
                    } else {
                        u
                    }
                }
            }
        }
        #[inline(always)]
        pub fn eq(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_cmpeq_epi8(a, b) }
        }
        #[inline(always)]
        pub fn lt(a: __m256i, b: __m256i, signed: bool) -> __m256i {
            unsafe {
                let f = _mm256_set1_epi8(if signed { 0 } else { i8::MIN });
                _mm256_cmpgt_epi8(_mm256_xor_si256(b, f), _mm256_xor_si256(a, f))
            }
        }
        #[inline(always)]
        pub fn min(a: __m256i, b: __m256i, signed: bool) -> __m256i {
            unsafe { if signed { _mm256_min_epi8(a, b) } else { _mm256_min_epu8(a, b) } }
        }
        #[inline(always)]
        pub fn max(a: __m256i, b: __m256i, signed: bool) -> __m256i {
            unsafe { if signed { _mm256_max_epi8(a, b) } else { _mm256_max_epu8(a, b) } }
        }
        /// The zero lanes, a bit each.
        #[inline(always)]
        pub fn zeros(a: __m256i) -> u64 {
            unsafe { _mm256_movemask_epi8(_mm256_cmpeq_epi8(a, zero())) as u32 as u64 }
        }
    }

    pub mod w16 {
        use super::*;
        #[inline(always)]
        pub fn add(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_add_epi16(a, b) }
        }
        #[inline(always)]
        pub fn sub(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_sub_epi16(a, b) }
        }
        #[inline(always)]
        pub fn mul(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_mullo_epi16(a, b) }
        }
        #[inline(always)]
        pub fn shift(a: __m256i, b: __m256i, left: bool, signed: bool) -> Option<__m256i> {
            unsafe {
                let b = _mm256_and_si256(b, _mm256_set1_epi16(15));
                let k = (_mm256_cvtsi256_si32(b) & 15) as i16;
                if _mm256_movemask_epi8(_mm256_cmpeq_epi16(b, _mm256_set1_epi16(k))) != -1 {
                    return None;
                }
                let c = _mm_cvtsi32_si128(k as i32);
                Some(if left {
                    _mm256_sll_epi16(a, c)
                } else if signed {
                    _mm256_sra_epi16(a, c)
                } else {
                    _mm256_srl_epi16(a, c)
                })
            }
        }
        #[inline(always)]
        pub fn eq(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_cmpeq_epi16(a, b) }
        }
        #[inline(always)]
        pub fn lt(a: __m256i, b: __m256i, signed: bool) -> __m256i {
            unsafe {
                let f = _mm256_set1_epi16(if signed { 0 } else { i16::MIN });
                _mm256_cmpgt_epi16(_mm256_xor_si256(b, f), _mm256_xor_si256(a, f))
            }
        }
        #[inline(always)]
        pub fn min(a: __m256i, b: __m256i, signed: bool) -> __m256i {
            unsafe { if signed { _mm256_min_epi16(a, b) } else { _mm256_min_epu16(a, b) } }
        }
        #[inline(always)]
        pub fn max(a: __m256i, b: __m256i, signed: bool) -> __m256i {
            unsafe { if signed { _mm256_max_epi16(a, b) } else { _mm256_max_epu16(a, b) } }
        }
        #[inline(always)]
        pub fn zeros(a: __m256i) -> u64 {
            unsafe {
                let z = _mm256_cmpeq_epi16(a, zero());
                let lo = _mm256_castsi256_si128(z);
                let hi = _mm256_extracti128_si256::<1>(z);
                (_mm_movemask_epi8(_mm_packs_epi16(lo, hi)) as u32 as u64) & 0xffff
            }
        }
    }

    pub mod w32 {
        use super::*;
        #[inline(always)]
        pub fn add(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_add_epi32(a, b) }
        }
        #[inline(always)]
        pub fn sub(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_sub_epi32(a, b) }
        }
        #[inline(always)]
        pub fn mul(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_mullo_epi32(a, b) }
        }
        /// `a` shifted by each lane of `b` (modulo 32).
        #[inline(always)]
        pub fn shift(a: __m256i, b: __m256i, left: bool, signed: bool) -> Option<__m256i> {
            unsafe {
                let b = _mm256_and_si256(b, _mm256_set1_epi32(31));
                Some(if left {
                    _mm256_sllv_epi32(a, b)
                } else if signed {
                    _mm256_srav_epi32(a, b)
                } else {
                    _mm256_srlv_epi32(a, b)
                })
            }
        }
        #[inline(always)]
        pub fn eq(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_cmpeq_epi32(a, b) }
        }
        #[inline(always)]
        pub fn lt(a: __m256i, b: __m256i, signed: bool) -> __m256i {
            unsafe {
                let f = _mm256_set1_epi32(if signed { 0 } else { i32::MIN });
                _mm256_cmpgt_epi32(_mm256_xor_si256(b, f), _mm256_xor_si256(a, f))
            }
        }
        #[inline(always)]
        pub fn min(a: __m256i, b: __m256i, signed: bool) -> __m256i {
            unsafe { if signed { _mm256_min_epi32(a, b) } else { _mm256_min_epu32(a, b) } }
        }
        #[inline(always)]
        pub fn max(a: __m256i, b: __m256i, signed: bool) -> __m256i {
            unsafe { if signed { _mm256_max_epi32(a, b) } else { _mm256_max_epu32(a, b) } }
        }
        /// The zero lanes, a bit each.
        #[inline(always)]
        pub fn zeros(a: __m256i) -> u64 {
            unsafe { _mm256_movemask_ps(_mm256_castsi256_ps(_mm256_cmpeq_epi32(a, zero()))) as u32 as u64 }
        }
    }

    pub mod w64 {
        use super::*;
        #[inline(always)]
        pub fn add(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_add_epi64(a, b) }
        }
        #[inline(always)]
        pub fn sub(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_sub_epi64(a, b) }
        }
        /// A 64-bit product from 32-bit ones: the low halves' whole product, the cross products a word up.
        #[inline(always)]
        pub fn mul(a: __m256i, b: __m256i) -> __m256i {
            unsafe {
                let lo = _mm256_mul_epu32(a, b);
                let cross = _mm256_add_epi64(_mm256_mul_epu32(_mm256_srli_epi64::<32>(a), b), _mm256_mul_epu32(a, _mm256_srli_epi64::<32>(b)));
                _mm256_add_epi64(lo, _mm256_slli_epi64::<32>(cross))
            }
        }
        /// `a` shifted by each lane of `b` (modulo 64): an arithmetic shift is the logical one of `a ^ s`, `^ s` again
        /// (`s` the sign, each lane's high word's spread).
        #[inline(always)]
        pub fn shift(a: __m256i, b: __m256i, left: bool, signed: bool) -> Option<__m256i> {
            unsafe {
                let b = _mm256_and_si256(b, _mm256_set1_epi64x(63));
                let s = if signed && !left { _mm256_shuffle_epi32::<0b11_11_01_01>(_mm256_srai_epi32::<31>(a)) } else { zero() };
                let x = _mm256_xor_si256(a, s);
                let r = if left { _mm256_sllv_epi64(x, b) } else { _mm256_srlv_epi64(x, b) };
                Some(_mm256_xor_si256(r, s))
            }
        }
        #[inline(always)]
        pub fn eq(a: __m256i, b: __m256i) -> __m256i {
            unsafe { _mm256_cmpeq_epi64(a, b) }
        }
        #[inline(always)]
        pub fn lt(a: __m256i, b: __m256i, signed: bool) -> __m256i {
            unsafe {
                let f = _mm256_set1_epi64x(if signed { 0 } else { i64::MIN });
                _mm256_cmpgt_epi64(_mm256_xor_si256(b, f), _mm256_xor_si256(a, f))
            }
        }
        #[inline(always)]
        pub fn min(a: __m256i, b: __m256i, signed: bool) -> __m256i {
            sel(lt(a, b, signed), a, b)
        }
        #[inline(always)]
        pub fn max(a: __m256i, b: __m256i, signed: bool) -> __m256i {
            sel(lt(a, b, signed), b, a)
        }
        /// The zero lanes, a bit each.
        #[inline(always)]
        pub fn zeros(a: __m256i) -> u64 {
            unsafe { _mm256_movemask_pd(_mm256_castsi256_pd(_mm256_cmpeq_epi64(a, zero()))) as u32 as u64 }
        }
    }
}

/// A lane type's chunk: its width's module `$w`, `$l` lanes.
macro_rules! x86 {
    (@shift $w:ident, $a:expr, $b:expr, $left:expr, $signed:expr) => { $w::shift($a, $b, $left, $signed) };
    (@lt w64, $a:expr, $b:expr, $signed:expr) => { w64::lt($a, $b, $signed) };
    (@lt $w:ident, $a:expr, $b:expr, $signed:expr) => { Some($w::lt($a, $b, $signed)) };
    (@min w64, $a:expr, $b:expr, $signed:expr) => { w64::lt($a, $b, $signed).map(|m| sel(m, $a, $b)) };
    (@min $w:ident, $a:expr, $b:expr, $signed:expr) => { Some($w::min($a, $b, $signed)) };
    (@max w64, $a:expr, $b:expr, $signed:expr) => { w64::lt($a, $b, $signed).map(|m| sel(m, $b, $a)) };
    (@max $w:ident, $a:expr, $b:expr, $signed:expr) => { Some($w::max($a, $b, $signed)) };
    ($t:ty, $signed:literal, $bits:literal, $l:literal, $w:ident, add $add:ident, sub $sub:ident, eq $eq:expr) => {
        impl Chunks for $t {
            const L: usize = $l;
            const SIGNED: bool = $signed;
            #[inline(always)]
            unsafe fn bin<const OP: u8>(pa: *const $t, pb: *const $t, o: *mut $t) {
                unsafe {
                    let (a, b) = (ld(pa), ld(pb));
                    let eq: fn(__m128i, __m128i) -> __m128i = $eq;
                    let r = match OP {
                        ADD => $add(a, b),
                        SUB => $sub(a, b),
                        MUL => $w::mul(a, b),
                        AND => _mm_and_si128(a, b),
                        OR => _mm_or_si128(a, b),
                        XOR => _mm_xor_si128(a, b),
                        SHL | SHR => match x86!(@shift $w, a, b, OP == SHL, $signed) {
                            Some(r) => r,
                            None => return bin_lanes::<$t, OP>(pa, pb, o),
                        },
                        EQ => eq(a, b),
                        LT | LE | MIN | MAX => {
                            let lt = |x, y| x86!(@lt $w, x, y, $signed);
                            let r = match OP {
                                LT => lt(a, b),
                                LE => lt(b, a).map(not),
                                MIN => x86!(@min $w, a, b, $signed),
                                _ => x86!(@max $w, a, b, $signed),
                            };
                            match r {
                                Some(r) => r,
                                None => return bin_lanes::<$t, OP>(pa, pb, o),
                            }
                        }
                        _ => return bin_lanes::<$t, OP>(pa, pb, o),
                    };
                    st(o, r)
                }
            }
            #[inline(always)]
            unsafe fn un<const OP: u8>(a: *const $t, o: *mut $t) {
                unsafe {
                    match OP {
                        NOT => st(o, not(ld(a))),
                        _ => un_lanes::<$t, OP>(a, o),
                    }
                }
            }
            #[inline(always)]
            unsafe fn any(a: *const $t) -> bool {
                unsafe { $w::zeros(ld(a)) != (1 << $l) - 1 }
            }
            #[inline(always)]
            unsafe fn all(a: *const $t) -> bool {
                unsafe { $w::zeros(ld(a)) == 0 }
            }
            #[inline(always)]
            unsafe fn bitmask(a: *const $t) -> u64 {
                unsafe { (!$w::zeros(ld(a)) & ((1u32 << $l) - 1)) as u64 }
            }
            #[cfg(target_feature = "avx2")]
            const W: usize = 2 * $l;
            #[cfg(target_feature = "avx2")]
            #[inline(always)]
            unsafe fn binw<const OP: u8>(pa: *const $t, pb: *const $t, o: *mut $t) {
                unsafe {
                    let (a, b) = (y::ld(pa), y::ld(pb));
                    let r = match OP {
                        ADD => y::$w::add(a, b),
                        SUB => y::$w::sub(a, b),
                        MUL => y::$w::mul(a, b),
                        AND => _mm256_and_si256(a, b),
                        OR => _mm256_or_si256(a, b),
                        XOR => _mm256_xor_si256(a, b),
                        SHL | SHR => match y::$w::shift(a, b, OP == SHL, $signed) {
                            Some(r) => r,
                            None => {
                                Self::bin::<OP>(pa, pb, o);
                                return Self::bin::<OP>(pa.add($l), pb.add($l), o.add($l));
                            }
                        },
                        EQ => y::$w::eq(a, b),
                        LT => y::$w::lt(a, b, $signed),
                        LE => y::not(y::$w::lt(b, a, $signed)),
                        MIN => y::$w::min(a, b, $signed),
                        MAX => y::$w::max(a, b, $signed),
                        _ => {
                            Self::bin::<OP>(pa, pb, o);
                            return Self::bin::<OP>(pa.add($l), pb.add($l), o.add($l));
                        }
                    };
                    y::st(o, r)
                }
            }
            #[cfg(target_feature = "avx2")]
            #[inline(always)]
            unsafe fn unw<const OP: u8>(a: *const $t, o: *mut $t) {
                unsafe {
                    match OP {
                        NOT => y::st(o, y::not(y::ld(a))),
                        _ => {
                            Self::un::<OP>(a, o);
                            Self::un::<OP>(a.add($l), o.add($l))
                        }
                    }
                }
            }
            #[cfg(target_feature = "avx2")]
            #[inline(always)]
            unsafe fn anyw(a: *const $t) -> bool {
                unsafe { y::$w::zeros(y::ld(a)) != (1u64 << (2 * $l)) - 1 }
            }
            #[cfg(target_feature = "avx2")]
            #[inline(always)]
            unsafe fn allw(a: *const $t) -> bool {
                unsafe { y::$w::zeros(y::ld(a)) == 0 }
            }
            #[cfg(target_feature = "avx2")]
            #[inline(always)]
            unsafe fn bitmaskw(a: *const $t) -> u64 {
                unsafe { !y::$w::zeros(y::ld(a)) & ((1u64 << (2 * $l)) - 1) }
            }
            scalar_ops!($t, $bits);
        }
    };
}

x86!(u8, false, 8, 16, w8, add _mm_add_epi8, sub _mm_sub_epi8, eq |a, b| _mm_cmpeq_epi8(a, b));
x86!(i8, true, 8, 16, w8, add _mm_add_epi8, sub _mm_sub_epi8, eq |a, b| _mm_cmpeq_epi8(a, b));
x86!(u16, false, 16, 8, w16, add _mm_add_epi16, sub _mm_sub_epi16, eq |a, b| _mm_cmpeq_epi16(a, b));
x86!(i16, true, 16, 8, w16, add _mm_add_epi16, sub _mm_sub_epi16, eq |a, b| _mm_cmpeq_epi16(a, b));
x86!(u32, false, 32, 4, w32, add _mm_add_epi32, sub _mm_sub_epi32, eq |a, b| _mm_cmpeq_epi32(a, b));
x86!(i32, true, 32, 4, w32, add _mm_add_epi32, sub _mm_sub_epi32, eq |a, b| _mm_cmpeq_epi32(a, b));
x86!(u64, false, 64, 2, w64, add _mm_add_epi64, sub _mm_sub_epi64, eq w64::eq);
x86!(i64, true, 64, 2, w64, add _mm_add_epi64, sub _mm_sub_epi64, eq w64::eq);
x86!(usize, false, 64, 2, w64, add _mm_add_epi64, sub _mm_sub_epi64, eq w64::eq);
x86!(isize, true, 64, 2, w64, add _mm_add_epi64, sub _mm_sub_epi64, eq w64::eq);

/// `chunks::cast`'s x86-64 code: widens 4B -> 8B and narrows 8B -> 4B using AVX-512F (8 lanes/step),
/// AVX2 (4 lanes/step), or SSE2 (4 lanes/step).
///
/// # Safety
/// As `chunks::cast`, `N` a multiple of 4.
#[inline(always)]
pub unsafe fn cast<T: Chunks, U: Chunks, const N: usize>(a: *const T, o: *mut U) -> bool {
    let (st_, su) = (size_of::<T>(), size_of::<U>());
    unsafe {
        if st_ == 4 && su == 8 {
            let mut i = 0;
            #[cfg(target_feature = "avx512f")]
            while i + 8 <= N {
                let v = _mm256_loadu_si256(a.add(i).cast());
                let w = if T::SIGNED { _mm512_cvtepi32_epi64(v) } else { _mm512_cvtepu32_epi64(v) };
                _mm512_storeu_si512(o.add(i).cast(), w);
                i += 8;
            }
            #[cfg(target_feature = "avx2")]
            while i + 4 <= N {
                let v = ld(a.add(i));
                let w = if T::SIGNED { _mm256_cvtepi32_epi64(v) } else { _mm256_cvtepu32_epi64(v) };
                y::st(o.add(i), w);
                i += 4;
            }
            while i < N {
                let v = ld(a.add(i));
                let s = if T::SIGNED { _mm_srai_epi32::<31>(v) } else { zero() };
                let o = o.add(i).cast::<u64>();
                st(o, _mm_unpacklo_epi32(v, s));
                st(o.add(2), _mm_unpackhi_epi32(v, s));
                i += 4;
            }
            return true;
        }
        if st_ == 8 && su == 4 {
            let mut i = 0;
            #[cfg(target_feature = "avx512f")]
            while i + 8 <= N {
                let v = _mm512_loadu_si512(a.add(i).cast());
                _mm256_storeu_si256(o.add(i).cast(), _mm512_cvtepi64_epi32(v));
                i += 8;
            }
            #[cfg(target_feature = "avx2")]
            while i + 8 <= N {
                let lo = _mm256_castsi256_ps(y::ld(a.add(i)));
                let hi = _mm256_castsi256_ps(y::ld(a.add(i + 4)));
                // Pack low 32 bits of each 64-bit lane across both 256-bit halves, then restore order [0,1,2,3,4,5,6,7].
                let shuf = _mm256_castps_si256(_mm256_shuffle_ps::<0b10_00_10_00>(lo, hi));
                let perm = _mm256_permute4x64_epi64::<0b11_01_10_00>(shuf);
                y::st(o.add(i), perm);
                i += 8;
            }
            while i < N {
                let p = a.add(i).cast::<u64>();
                let (x, y) = (_mm_castsi128_ps(ld(p)), _mm_castsi128_ps(ld(p.add(2))));
                st(o.add(i), _mm_castps_si128(_mm_shuffle_ps::<0b10_00_10_00>(x, y)));
                i += 4;
            }
            return true;
        }
    }
    false
}

/// `swizzle_dyn` of `N` bytes (16 to 64, a multiple of 16) with SSSE3: each 16 indices looked up in each 16 bytes of
/// the table (`pshufb`), an index outside those 16 saturated past 0x7f so that lookup gives 0.
///
/// # Safety
/// `t`, `ix` and `o` hold `N` bytes.
#[cfg(target_feature = "ssse3")]
#[inline(always)]
pub unsafe fn swizzle_dyn<const N: usize>(t: *const u8, ix: *const u8, o: *mut u8) {
    unsafe {
        // AVX-512VBMI: 64-byte full dynamic swizzle in 2 instructions (`vpcmpub` + `vpermb` zero-masked)!
        #[cfg(all(target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vbmi"))]
        if N == 64 {
            let tv = _mm512_loadu_si512(t.cast());
            let iv = _mm512_loadu_si512(ix.cast());
            let km = _mm512_cmplt_epu8_mask(iv, _mm512_set1_epi8(64));
            _mm512_storeu_si512(o.cast(), _mm512_maskz_permutexvar_epi8(km, iv, tv));
            return;
        }
        // AVX2: process 32 indices per step with `_mm256_shuffle_epi8` (half the instructions of SSSE3).
        #[cfg(target_feature = "avx2")]
        if N == 32 || N == 64 {
            let past = _mm256_set1_epi8(0x70);
            for j in 0..N / 32 {
                let iv = y::ld(ix.add(32 * j));
                let mut r = y::zero();
                for k in 0..N / 16 {
                    let tk = _mm256_broadcastsi128_si256(ld(t.add(16 * k)));
                    let at = _mm256_adds_epu8(_mm256_sub_epi8(iv, _mm256_set1_epi8((16 * k) as i8)), past);
                    r = _mm256_or_si256(r, _mm256_shuffle_epi8(tk, at));
                }
                y::st(o.add(32 * j), r);
            }
            return;
        }
        for j in 0..N / 16 {
            let i = ld(ix.add(16 * j));
            let mut r = zero();
            for k in 0..N / 16 {
                // An index below 16 * k wraps to 0xd0 or more, one past these 16 is 16 or more: either, with 0x70
                // added (saturated), has its top bit set, which `pshufb` reads as 0.
                let at = _mm_adds_epu8(_mm_sub_epi8(i, _mm_set1_epi8((16 * k) as i8)), _mm_set1_epi8(0x70));
                r = _mm_or_si128(r, _mm_shuffle_epi8(ld(t.add(16 * k)), at));
            }
            st(o.add(16 * j), r);
        }
    }
}

/// `n` one-byte lanes at `a` (a multiple of 16) shifted by `k` (below 8) into `o`: `Simd >> scalar` (`std::simd`'s
/// shift by one amount), with no test that the amounts are one, as a shift by a vector of them needs.
///
/// # Safety
/// `a` and `o` hold `n` bytes.
#[inline(always)]
pub unsafe fn shift_bytes(a: *const u8, o: *mut u8, n: usize, k: u32, left: bool, signed: bool) {
    unsafe {
        let mut i = 0;
        #[cfg(target_feature = "avx2")]
        while i + 32 <= n {
            y::st(o.add(i), y::w8::shift_by(y::ld(a.add(i)), k, left, signed));
            i += 32;
        }
        while i < n {
            st(o.add(i), w8::shift_by(ld(a.add(i)), k, left, signed));
            i += 16;
        }
    }
}

/// `n` one-byte lanes at `a` (`n` 16 to 64, a multiple of 16) moved by `off` into `o`, as NEON's `shift8`
/// (`shift_elements_left` and `_right`): each register of `o` is a `palignr` of the two it starts in, at `off mod 16`.
///
/// # Safety
/// `a` and `o` hold `n` bytes.
#[cfg(target_feature = "ssse3")]
#[inline(always)]
pub unsafe fn shift8(a: *const u8, o: *mut u8, n: usize, off: isize, pad: u8) {
    #[cfg(target_feature = "avx2")]
    if n.is_multiple_of(32) {
        return unsafe { shift8_avx2(a, o, n, off, pad) };
    }
    unsafe {
        let padv = _mm_set1_epi8(pad as i8);
        let regs = n as isize / 16;
        let reg = |j: isize| if (0..regs).contains(&j) { ld(a.add(16 * j as usize)) } else { padv };
        let r = off.rem_euclid(16);
        for k in 0..regs {
            let j = (16 * k + off).div_euclid(16);
            let (lo, hi) = (reg(j), reg(j + 1));
            macro_rules! at {
                ($($r:literal)*) => {
                    match r {
                        $($r => _mm_alignr_epi8::<$r>(hi, lo),)*
                        _ => lo,
                    }
                };
            }
            st(o.add(16 * k as usize), at!(1 2 3 4 5 6 7 8 9 10 11 12 13 14 15));
        }
    }
}

/// `shift8` of 32-byte registers (AVX2, simdjson haswell's `prev`): output register `k` starts at byte `t = 32 k + off`,
/// `r = t mod 32` into register `m`. `vpalignr` shifts within each 128-bit half, so its halves are paired across
/// registers first: `mid` is `m`'s high half and `m + 1`'s low one, and the output is `palignr(mid, m, r)` for `r`
/// below 16, `palignr(m + 1, mid, r - 16)` above.
///
/// # Safety
/// `a` and `o` hold `n` bytes, a multiple of 32.
#[cfg(target_feature = "avx2")]
#[inline(always)]
unsafe fn shift8_avx2(a: *const u8, o: *mut u8, n: usize, off: isize, pad: u8) {
    unsafe {
        let padv = _mm256_set1_epi8(pad as i8);
        let regs = n as isize / 32;
        let reg = |j: isize| if (0..regs).contains(&j) { y::ld(a.add(32 * j as usize)) } else { padv };
        let r = off.rem_euclid(32);
        for k in 0..regs {
            let m = (32 * k + off).div_euclid(32);
            let (lo, hi) = (reg(m), reg(m + 1));
            let mid = _mm256_permute2x128_si256::<0x21>(lo, hi);
            macro_rules! at {
                ($($r:literal $q:literal)*) => {
                    match r {
                        0 => lo,
                        16 => mid,
                        $($r => _mm256_alignr_epi8::<$r>(mid, lo), $q => _mm256_alignr_epi8::<$r>(hi, mid),)*
                        _ => unreachable!(),
                    }
                };
            }
            y::st(o.add(32 * k as usize), at!(1 17 2 18 3 19 4 20 5 21 6 22 7 23 8 24 9 25 10 26 11 27 12 28 13 29 14 30 15 31));
        }
    }
}
