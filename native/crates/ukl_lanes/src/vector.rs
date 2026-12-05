//! The lanes' operations as the target's vector instructions: `rerail-simd`'s (std::simd's interface on stable, its
//! `chunks`: NEON on AArch64, SSE on x86-64), for each integer element. What is here is only what that has no form
//! for, built on its operations: a lanes' condition as a 32-bit word in each lane whatever its element's width (so a
//! comparison of 64-bit lanes is narrowed to words, and a select of 64-bit lanes widens the words), greater-than and
//! not-equal (its less-than swapped, its equal negated), and a select by such words. Each element's operations are its
//! integer's ([`El::Int`]), named by its type: one instantiation, no test of types. `None` where there is no vector
//! form (a select or conversion of 8- or 16-bit lanes): the caller's scalar form then.

use crate::{El, cmp_op};
use rerail_simd::chunks::{self, Chunks};

/// `a`'s bits as `[W; N]`, `T` and `W` of one size.
#[inline(always)]
fn as_<T: Copy, W: Copy, const N: usize>(a: [T; N]) -> [W; N] {
    // A runtime test, not a `const` one: the callers' branches for other widths are instantiated too, never run.
    assert!(size_of::<T>() == size_of::<W>());
    // SAFETY: of one size, both plain integers.
    unsafe { core::mem::transmute_copy(&a) }
}

/// `C`'s operation `OP` on each register of `a` and `b` (`rerail-simd`'s `Chunks::bin`), the arrays taken and given by
/// value, into an array of its own. Not `rerail-simd`'s `bin_n`, which writes through a pointer into uninitialized
/// memory: inlined into a large function, LLVM could not prove that apart from its inputs, and tested their overlap at
/// run time (the label passes' parents took 6 to 9 instructions a node more).
#[inline(always)]
fn bin_v<C: Chunks, const OP: u8, const N: usize>(a: [C; N], b: [C; N]) -> [C; N] {
    if C::L == 1 || !N.is_multiple_of(C::L) {
        // Each lane's (16-bit lanes have no chunk code): `from_fn`, not `bin_n`'s loop of writes through a pointer.
        return core::array::from_fn(|i| C::bin1::<OP>(a[i], b[i]));
    }
    let mut r = a;
    for c in 0..N / C::L {
        // SAFETY: `c * L + L <= N` in each.
        unsafe { C::bin::<OP>(a.as_ptr().add(c * C::L), b.as_ptr().add(c * C::L), r.as_mut_ptr().add(c * C::L)) };
    }
    r
}

/// `C`'s operation `OP` on each register of `a` (`Chunks::un`), as [`bin_v`].
#[inline(always)]
fn un_v<C: Chunks, const OP: u8, const N: usize>(a: [C; N]) -> [C; N] {
    if C::L == 1 || !N.is_multiple_of(C::L) {
        return core::array::from_fn(|i| C::un1::<OP>(a[i]));
    }
    let mut r = a;
    for c in 0..N / C::L {
        // SAFETY: `c * L + L <= N`.
        unsafe { C::un::<OP>(a.as_ptr().add(c * C::L), r.as_mut_ptr().add(c * C::L)) };
    }
    r
}

/// Each lane's condition (all ones or none, of `C`'s width) as a 32-bit word.
#[inline(always)]
fn words<C: Chunks + Default, const N: usize>(m: [C; N]) -> [u32; N] {
    match size_of::<C>() {
        4 => as_(m),
        8 => {
            let m: [u64; N] = as_(m);
            // An array of its own, as `bin_v`'s, not memory not yet written.
            let mut w: [u32; N] = core::array::from_fn(|_| 0);
            // SAFETY: `m` holds `N` lanes, `w` room for `N`; where `cast` gives false it wrote none.
            if unsafe { chunks::cast::<u64, u32, N>(m.as_ptr(), w.as_mut_ptr()) } {
                return w;
            }
            core::array::from_fn(|i| m[i] as u32)
        }
        _ => core::array::from_fn(|i| ((m[i] != C::default()) as u32).wrapping_neg()),
    }
}

/// Each lane's operation `OP` (`crate::op`'s, `rerail-simd`'s chunk operation) of `a` and `b`, as vector
/// instructions. `OP` a const: a call's Rust is its own operation's alone, not every operation's for the compiler to
/// fold away at each of thousands of calls.
#[inline(always)]
pub fn bin<const OP: u8, T: El, const N: usize>(a: [T; N], b: [T; N]) -> Option<[T; N]> {
    // A product of 64-bit lanes has no instruction: `rerail-simd` makes it of 32-bit products, about nine
    // instructions a register of two lanes, against one scalar `mul` a lane.
    if OP == chunks::MUL && T::BITS == 64 {
        return None;
    }
    Some(as_(bin_v::<T::Int, OP, N>(as_(a), as_(b))))
}

/// Each lane's comparison `op` of `a` and `b`, as words all ones where true.
#[inline(always)]
pub fn cmp<const OP: u8, T: El, const N: usize>(a: [T; N], b: [T; N]) -> Option<[u32; N]> {
    use chunks::*;
    type C<T> = <T as El>::Int;
    let (a, b): ([C<T>; N], [C<T>; N]) = (as_(a), as_(b));
    // A `match` of the const: each instance's Rust its one arm (the others not instantiated).
    Some(match OP {
        cmp_op::EQ => words(bin_v::<C<T>, EQ, N>(a, b)),
        cmp_op::NE => un_v::<u32, NOT, N>(words(bin_v::<C<T>, EQ, N>(a, b))),
        cmp_op::LT => words(bin_v::<C<T>, LT, N>(a, b)),
        cmp_op::LE => words(bin_v::<C<T>, LE, N>(a, b)),
        cmp_op::GT => words(bin_v::<C<T>, LT, N>(b, a)),
        _ => words(bin_v::<C<T>, LE, N>(b, a)),
    })
}

/// `(m & a) | (!m & b)`: `rerail-simd`'s select, one `bsl` a register.
#[inline(always)]
fn select<C: Chunks, const N: usize>(m: [C; N], a: [C; N], b: [C; N]) -> [C; N] {
    use chunks::*;
    bin_v::<C, OR, N>(bin_v::<C, AND, N>(m, a), bin_v::<C, AND, N>(un_v::<C, NOT, N>(m), b))
}

/// Each lane's `a` where its word of `m` is all ones, else its `b`.
#[inline(always)]
pub fn sel<T: El, const N: usize>(m: [u32; N], a: [T; N], b: [T; N]) -> Option<[T; N]> {
    match T::BITS {
        32 => Some(as_(select::<u32, N>(m, as_(a), as_(b)))),
        64 => {
            // The words widened by their sign: all ones or none of 64 bits.
            let m: [i32; N] = as_(m);
            let mut k: [i64; N] = core::array::from_fn(|_| 0);
            // SAFETY: `m` holds `N` lanes, `k` room for `N`; where `cast` gives false it wrote none.
            let k: [u64; N] = if unsafe { chunks::cast::<i32, i64, N>(m.as_ptr(), k.as_mut_ptr()) } {
                as_(k)
            } else {
                core::array::from_fn(|i| m[i] as i64 as u64)
            };
            Some(as_(select::<u64, N>(k, as_(a), as_(b))))
        }
        _ => None,
    }
}

/// C's conversion of each lane from `T` to `W` where both are 32 or 64 bits: `rerail-simd`'s `cast`.
#[inline(always)]
pub fn cast<T: El, W: El, const N: usize>(a: [T; N]) -> Option<[W; N]> {
    // Of one width, the same bits: no copy (`rerail-simd`'s `cast` copies them, through pointers whose overlap LLVM
    // then tests at run time).
    if T::BITS == W::BITS && matches!(T::BITS, 32 | 64) {
        return Some(as_(a));
    }
    // An array of its own, as `bin_v`'s, not memory not yet written.
    let mut o: [W; N] = core::array::from_fn(|_| W::default());
    let p = a.as_ptr();
    let q = o.as_mut_ptr();
    // SAFETY: `a` holds `N` lanes, `o` room for `N`; where `cast` gives false it wrote none. Only the source's
    // signedness and the two widths matter to the conversion, so each side is the unsigned or signed integer of its width.
    let done = unsafe {
        match (T::BITS, T::SIGNED, W::BITS) {
            (32, false, 64) => chunks::cast::<u32, u64, N>(p.cast(), q.cast()),
            (32, true, 64) => chunks::cast::<i32, u64, N>(p.cast(), q.cast()),
            (64, _, 32) => chunks::cast::<u64, u32, N>(p.cast(), q.cast()),
            _ => false,
        }
    };
    done.then_some(o)
}
