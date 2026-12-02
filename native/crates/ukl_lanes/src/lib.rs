//! UglyKL's values on the CPU, generic over their element type, their shape and their width.
//!
//! A kernel's value is `V<T, S, N>`: lanes of element type `T` (a kernel's machine types; an address is a `usize`),
//! `N` of them (the lanes a value of the kernel's Rust holds: a chunk, or a whole SIMD group), and shape `S`:
//!
//! - [`U`]: one value, the same in every lane, held once (a scalar register, a scalar branch, one load);
//! - [`L`]: a value each lane, held as `[T; N]`, whose operations are loops over the lanes that LLVM makes the target's
//!   vector instructions (`#[inline(always)]` throughout, so a call's shapes and constants fold into its caller).
//!
//! Rust's operators (`+ - * / % << >> & | ^`, unary `-` and `!`) are defined between any two shapes, the result's shape
//! their join ([`J`]: `U` only where both are), as are comparisons (`lt`, `le`, `gt`, `ge`, `eq`, `ne`), which give a
//! condition [`C<S, N>`]: a `bool` for `U`, a lane each for `L`. A function written once over `T`, its arguments'
//! shapes and `N` is then specialized by rustc at each call: the UglyKL library's Rust ([`lib`]) is that, generated
//! once from its headers, and every kernel's Rust calls it.
//!
//! The lanes a call runs are a condition too, `k: C<K, N>` (a `U` `true`: every lane), passed first to whatever reads
//! or writes memory: a lane that does not run reads and writes nothing. Integer arithmetic wraps, a shift's amount is
//! taken modulo the lane's bits and a division by zero gives 0, as the GPUs' (a lane that does not run may hold any
//! value, and must not trap).
#![no_std]
#![allow(clippy::missing_safety_doc, clippy::should_implement_trait)]

use core::ops::{Add, BitAnd, BitOr, BitXor, Div, Mul, Neg, Not, Rem, Shl, Shr, Sub};

/// An element: one of a kernel's machine types (an address is a `usize`).
pub trait El: Copy + Default + PartialEq + PartialOrd + 'static {
    /// The element's bits.
    const BITS: u32;
    fn add(self, o: Self) -> Self;
    fn sub(self, o: Self) -> Self;
    fn mul(self, o: Self) -> Self;
    fn div(self, o: Self) -> Self;
    fn rem(self, o: Self) -> Self;
    fn shl(self, o: Self) -> Self;
    fn shr(self, o: Self) -> Self;
    fn and(self, o: Self) -> Self;
    fn or(self, o: Self) -> Self;
    fn xor(self, o: Self) -> Self;
    fn neg(self) -> Self;
    fn not(self) -> Self;
    fn lmin(self, o: Self) -> Self;
    fn lmax(self, o: Self) -> Self;
    /// The high half of the product (`mul_hi`).
    fn mul_hi(self, o: Self) -> Self;
    fn ones(self) -> Self;
    fn clz(self) -> Self;
    /// `as` from and to the widest integer: C's conversions between integer types.
    fn to_i128(self) -> i128;
    fn from_i128(x: i128) -> Self;
    /// The bits of `self` as an element of the same width (`as_type`), else its low or zero-extended bits.
    fn to_bits(self) -> u64;
    fn from_bits(x: u64) -> Self;
    /// An atomic read-modify-write at `p` (`op` one of [`Rmw`]), relaxed, giving the old value.
    unsafe fn rmw(p: *mut Self, op: Rmw, v: Self, w: Self) -> Self;
}

/// The atomic operations ([`El::rmw`]): `w` is a compare-exchange's new value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rmw {
    Add,
    Sub,
    And,
    Or,
    Xor,
    Xchg,
    Min,
    Max,
    Cas,
    Load,
    Store,
}

macro_rules! int {
    ($($t:ty, $a:ty, $w:ty;)*) => {$(
        impl El for $t {
            const BITS: u32 = <$t>::BITS;
            #[inline(always)] fn add(self, o: Self) -> Self { self.wrapping_add(o) }
            #[inline(always)] fn sub(self, o: Self) -> Self { self.wrapping_sub(o) }
            #[inline(always)] fn mul(self, o: Self) -> Self { self.wrapping_mul(o) }
            #[inline(always)] fn div(self, o: Self) -> Self { if o == 0 { 0 } else { self.wrapping_div(o) } }
            #[inline(always)] fn rem(self, o: Self) -> Self { if o == 0 { 0 } else { self.wrapping_rem(o) } }
            #[inline(always)] fn shl(self, o: Self) -> Self { self.wrapping_shl(o as u32) }
            #[inline(always)] fn shr(self, o: Self) -> Self { self.wrapping_shr(o as u32) }
            #[inline(always)] fn and(self, o: Self) -> Self { self & o }
            #[inline(always)] fn or(self, o: Self) -> Self { self | o }
            #[inline(always)] fn xor(self, o: Self) -> Self { self ^ o }
            #[inline(always)] fn neg(self) -> Self { (0 as $t).wrapping_sub(self) }
            #[inline(always)] fn not(self) -> Self { !self }
            #[inline(always)] fn lmin(self, o: Self) -> Self { if o < self { o } else { self } }
            #[inline(always)] fn lmax(self, o: Self) -> Self { if o > self { o } else { self } }
            #[inline(always)] fn mul_hi(self, o: Self) -> Self { ((self as $w * o as $w) >> <$t>::BITS) as $t }
            #[inline(always)] fn ones(self) -> Self { <$t>::count_ones(self) as $t }
            #[inline(always)] fn clz(self) -> Self { <$t>::leading_zeros(self) as $t }
            #[inline(always)] fn to_i128(self) -> i128 { self as i128 }
            #[inline(always)] fn from_i128(x: i128) -> Self { x as $t }
            #[inline(always)] fn to_bits(self) -> u64 { self as u64 }
            #[inline(always)] fn from_bits(x: u64) -> Self { x as $t }
            #[inline(always)]
            unsafe fn rmw(p: *mut Self, op: Rmw, v: Self, w: Self) -> Self {
                use core::sync::atomic::Ordering::Relaxed;
                // SAFETY: the caller's: `p` an aligned element's address no other access races but atomically.
                let a = unsafe { &*(p as *const $a) };
                match op {
                    Rmw::Add => a.fetch_add(v, Relaxed),
                    Rmw::Sub => a.fetch_sub(v, Relaxed),
                    Rmw::And => a.fetch_and(v, Relaxed),
                    Rmw::Or => a.fetch_or(v, Relaxed),
                    Rmw::Xor => a.fetch_xor(v, Relaxed),
                    Rmw::Xchg => a.swap(v, Relaxed),
                    Rmw::Min => a.fetch_min(v, Relaxed),
                    Rmw::Max => a.fetch_max(v, Relaxed),
                    Rmw::Cas => match a.compare_exchange(v, w, Relaxed, Relaxed) { Ok(x) | Err(x) => x },
                    Rmw::Load => a.load(Relaxed),
                    Rmw::Store => { a.store(v, Relaxed); v }
                }
            }
        }
    )*};
}
int! {
    u8, core::sync::atomic::AtomicU8, u16;
    u16, core::sync::atomic::AtomicU16, u32;
    u32, core::sync::atomic::AtomicU32, u64;
    u64, core::sync::atomic::AtomicU64, u128;
    usize, core::sync::atomic::AtomicUsize, u128;
    i8, core::sync::atomic::AtomicI8, i16;
    i16, core::sync::atomic::AtomicI16, i32;
    i32, core::sync::atomic::AtomicI32, i64;
    i64, core::sync::atomic::AtomicI64, i128;
}

// A value made of one value in every lane is `core::array::from_fn`'s, never `[x; N]`: LLVM makes an array repeated
// from a value it does not know a call of `memset_pattern16` (macOS's) and a load of its bytes back, not a register's
// copies.

/// A shape: how a value's lanes are held.
pub trait Shape: Copy + Default + 'static {
    /// A value of `N` lanes of `T`.
    type R<T: El, const N: usize>: Copy;
    /// A condition of `N` lanes.
    type C<const N: usize>: Copy;
    /// The shape of an operation's result on this shape and `O`.
    type Join<O: Shape>: Shape;
    /// Whether lanes are held apart.
    const LANES: bool;
    fn lanes<T: El, const N: usize>(x: Self::R<T, N>) -> [T; N];
    /// Lanes as this shape: `U` takes lane 0 (only where every lane is the same).
    fn of<T: El, const N: usize>(x: [T; N]) -> Self::R<T, N>;
    fn one<T: El, const N: usize>(x: T) -> Self::R<T, N>;
    fn map1<T: El, W: El, const N: usize>(a: Self::R<T, N>, f: impl Fn(T) -> W) -> Self::R<W, N>;
    fn map2<T: El, X: El, W: El, const N: usize>(a: Self::R<T, N>, b: Self::R<X, N>, f: impl Fn(T, X) -> W) -> Self::R<W, N>;
    fn cmp<T: El, X: El, const N: usize>(a: Self::R<T, N>, b: Self::R<X, N>, f: impl Fn(T, X) -> bool) -> Self::C<N>;
    fn sel<T: El, const N: usize>(c: Self::C<N>, a: Self::R<T, N>, b: Self::R<T, N>) -> Self::R<T, N>;
    fn mask<const N: usize>(c: Self::C<N>) -> [bool; N];
    fn cof<const N: usize>(m: [bool; N]) -> Self::C<N>;
    fn cone<const N: usize>(b: bool) -> Self::C<N>;
    fn cmap1<const N: usize>(a: Self::C<N>, f: impl Fn(bool) -> bool) -> Self::C<N>;
    fn cmap2<const N: usize>(a: Self::C<N>, b: Self::C<N>, f: impl Fn(bool, bool) -> bool) -> Self::C<N>;
    fn any<const N: usize>(c: Self::C<N>) -> bool;
    fn all<const N: usize>(c: Self::C<N>) -> bool;

    /// The shape its values take as lanes or one value ([`U`] or [`L`]): its own, or `L` for a shape whose lanes it
    /// knows more of ([`Seq`], [`Lin`], [`At`]). Every operation but `+`, `-` and `*` gives a plain shape.
    type Plain: Shape;
    /// The shapes of `self + o`, `self - o` and `self * o`: a shape of known lanes kept where the other side is one
    /// value (`Seq + U` is `Seq`, `Seq * U` is `Lin`, `At + U` is `At`), else the plain shapes' join.
    type AddWith<O: Shape>: Shape;
    type SubWith<O: Shape>: Shape;
    type MulWith<O: Shape>: Shape;
    /// The shapes of `s + self`, `s - self` and `s * self`, for `S` not `U`: `AddWith`'s second dispatch.
    type AddOf<S: Shape>: Shape;
    type SubOf<S: Shape>: Shape;
    type MulOf<S: Shape>: Shape;
    /// The shape of `self * u`, `u` one value.
    type MulU: Shape;
    fn add_u<T: El, const N: usize>(x: Self::R<T, N>, u: T) -> Self::R<T, N>;
    fn sub_u<T: El, const N: usize>(x: Self::R<T, N>, u: T) -> Self::R<T, N>;
    fn mul_u<T: El, const N: usize>(x: Self::R<T, N>, u: T) -> <Self::MulU as Shape>::R<T, N>;
    fn add_to<T: El, O: Shape, const N: usize>(a: Self::R<T, N>, b: O::R<T, N>) -> <Self::AddWith<O> as Shape>::R<T, N>;
    fn sub_to<T: El, O: Shape, const N: usize>(a: Self::R<T, N>, b: O::R<T, N>) -> <Self::SubWith<O> as Shape>::R<T, N>;
    fn mul_to<T: El, O: Shape, const N: usize>(a: Self::R<T, N>, b: O::R<T, N>) -> <Self::MulWith<O> as Shape>::R<T, N>;
    fn add_of<T: El, S: Shape, const N: usize>(a: S::R<T, N>, b: Self::R<T, N>) -> <Self::AddOf<S> as Shape>::R<T, N>;
    fn sub_of<T: El, S: Shape, const N: usize>(a: S::R<T, N>, b: Self::R<T, N>) -> <Self::SubOf<S> as Shape>::R<T, N>;
    fn mul_of<T: El, S: Shape, const N: usize>(a: S::R<T, N>, b: Self::R<T, N>) -> <Self::MulOf<S> as Shape>::R<T, N>;
    /// Where its lanes are `N` consecutive elements of `size` bytes (an [`At`] of consecutive lanes at that scale):
    /// the first's address.
    #[inline(always)]
    fn run<const N: usize>(_x: Self::R<usize, N>, _size: usize) -> Option<usize> {
        None
    }
    /// Where its lanes are consecutive with no wrap (a [`Seq`]'s): the first.
    #[inline(always)]
    fn first<const N: usize>(_x: Self::R<u32, N>) -> Option<u32> {
        None
    }
    /// Whether each lane's address may be read and written whether or not the lane runs (an [`At`]'s `OWN`: the
    /// address of each thread's own element, which every thread reads).
    const OWN: bool = false;
}

/// Each lane's `a op b`, `a` and `b` of shapes `A` and `B`.
#[inline(always)]
fn zip<T: El, A: Shape, B: Shape, const N: usize>(a: A::R<T, N>, b: B::R<T, N>, f: impl Fn(T, T) -> T) -> [T; N] {
    let (a, b) = (A::lanes::<T, N>(a), B::lanes::<T, N>(b));
    core::array::from_fn(|i| f(a[i], b[i]))
}

/// One value for every lane.
#[derive(Clone, Copy, Default, Debug)]
pub struct U;
/// A value each lane.
#[derive(Clone, Copy, Default, Debug)]
pub struct L;

impl Shape for U {
    type R<T: El, const N: usize> = T;
    type C<const N: usize> = bool;
    type Join<O: Shape> = O::Plain;
    const LANES: bool = false;
    type Plain = U;
    type AddWith<O: Shape> = O;
    type SubWith<O: Shape> = O::Plain;
    type MulWith<O: Shape> = O::MulU;
    type AddOf<S: Shape> = S;
    type SubOf<S: Shape> = S;
    type MulOf<S: Shape> = S::MulU;
    type MulU = U;
    #[inline(always)]
    fn add_u<T: El, const N: usize>(x: T, u: T) -> T {
        x.add(u)
    }
    #[inline(always)]
    fn sub_u<T: El, const N: usize>(x: T, u: T) -> T {
        x.sub(u)
    }
    #[inline(always)]
    fn mul_u<T: El, const N: usize>(x: T, u: T) -> T {
        x.mul(u)
    }
    #[inline(always)]
    fn add_to<T: El, O: Shape, const N: usize>(a: T, b: O::R<T, N>) -> O::R<T, N> {
        O::add_u(b, a)
    }
    #[inline(always)]
    fn sub_to<T: El, O: Shape, const N: usize>(a: T, b: O::R<T, N>) -> <O::Plain as Shape>::R<T, N> {
        <O::Plain as Shape>::of(zip::<T, U, O, N>(a, b, T::sub))
    }
    #[inline(always)]
    fn mul_to<T: El, O: Shape, const N: usize>(a: T, b: O::R<T, N>) -> <O::MulU as Shape>::R<T, N> {
        O::mul_u(b, a)
    }
    #[inline(always)]
    fn add_of<T: El, S: Shape, const N: usize>(a: S::R<T, N>, b: T) -> S::R<T, N> {
        S::add_u(a, b)
    }
    #[inline(always)]
    fn sub_of<T: El, S: Shape, const N: usize>(a: S::R<T, N>, b: T) -> S::R<T, N> {
        S::sub_u(a, b)
    }
    #[inline(always)]
    fn mul_of<T: El, S: Shape, const N: usize>(a: S::R<T, N>, b: T) -> <S::MulU as Shape>::R<T, N> {
        S::mul_u(a, b)
    }
    #[inline(always)]
    fn lanes<T: El, const N: usize>(x: T) -> [T; N] {
        core::array::from_fn(|_| x)
    }
    #[inline(always)]
    fn of<T: El, const N: usize>(x: [T; N]) -> T {
        x[0]
    }
    #[inline(always)]
    fn one<T: El, const N: usize>(x: T) -> T {
        x
    }
    #[inline(always)]
    fn map1<T: El, W: El, const N: usize>(a: T, f: impl Fn(T) -> W) -> W {
        f(a)
    }
    #[inline(always)]
    fn map2<T: El, X: El, W: El, const N: usize>(a: T, b: X, f: impl Fn(T, X) -> W) -> W {
        f(a, b)
    }
    #[inline(always)]
    fn cmp<T: El, X: El, const N: usize>(a: T, b: X, f: impl Fn(T, X) -> bool) -> bool {
        f(a, b)
    }
    #[inline(always)]
    fn sel<T: El, const N: usize>(c: bool, a: T, b: T) -> T {
        if c { a } else { b }
    }
    #[inline(always)]
    fn mask<const N: usize>(c: bool) -> [bool; N] {
        core::array::from_fn(|_| c)
    }
    #[inline(always)]
    fn cof<const N: usize>(m: [bool; N]) -> bool {
        m[0]
    }
    #[inline(always)]
    fn cone<const N: usize>(b: bool) -> bool {
        b
    }
    #[inline(always)]
    fn cmap1<const N: usize>(a: bool, f: impl Fn(bool) -> bool) -> bool {
        f(a)
    }
    #[inline(always)]
    fn cmap2<const N: usize>(a: bool, b: bool, f: impl Fn(bool, bool) -> bool) -> bool {
        f(a, b)
    }
    #[inline(always)]
    fn any<const N: usize>(c: bool) -> bool {
        c
    }
    #[inline(always)]
    fn all<const N: usize>(c: bool) -> bool {
        c
    }
}

impl Shape for L {
    type R<T: El, const N: usize> = [T; N];
    type C<const N: usize> = [bool; N];
    type Join<O: Shape> = L;
    const LANES: bool = true;
    type Plain = L;
    type AddWith<O: Shape> = L;
    type SubWith<O: Shape> = L;
    type MulWith<O: Shape> = L;
    type AddOf<S: Shape> = L;
    type SubOf<S: Shape> = L;
    type MulOf<S: Shape> = L;
    type MulU = L;
    #[inline(always)]
    fn add_u<T: El, const N: usize>(x: [T; N], u: T) -> [T; N] {
        core::array::from_fn(|i| x[i].add(u))
    }
    #[inline(always)]
    fn sub_u<T: El, const N: usize>(x: [T; N], u: T) -> [T; N] {
        core::array::from_fn(|i| x[i].sub(u))
    }
    #[inline(always)]
    fn mul_u<T: El, const N: usize>(x: [T; N], u: T) -> [T; N] {
        core::array::from_fn(|i| x[i].mul(u))
    }
    #[inline(always)]
    fn add_to<T: El, O: Shape, const N: usize>(a: [T; N], b: O::R<T, N>) -> [T; N] {
        zip::<T, L, O, N>(a, b, T::add)
    }
    #[inline(always)]
    fn sub_to<T: El, O: Shape, const N: usize>(a: [T; N], b: O::R<T, N>) -> [T; N] {
        zip::<T, L, O, N>(a, b, T::sub)
    }
    #[inline(always)]
    fn mul_to<T: El, O: Shape, const N: usize>(a: [T; N], b: O::R<T, N>) -> [T; N] {
        zip::<T, L, O, N>(a, b, T::mul)
    }
    #[inline(always)]
    fn add_of<T: El, S: Shape, const N: usize>(a: S::R<T, N>, b: [T; N]) -> [T; N] {
        zip::<T, S, L, N>(a, b, T::add)
    }
    #[inline(always)]
    fn sub_of<T: El, S: Shape, const N: usize>(a: S::R<T, N>, b: [T; N]) -> [T; N] {
        zip::<T, S, L, N>(a, b, T::sub)
    }
    #[inline(always)]
    fn mul_of<T: El, S: Shape, const N: usize>(a: S::R<T, N>, b: [T; N]) -> [T; N] {
        zip::<T, S, L, N>(a, b, T::mul)
    }
    #[inline(always)]
    fn lanes<T: El, const N: usize>(x: [T; N]) -> [T; N] {
        x
    }
    #[inline(always)]
    fn of<T: El, const N: usize>(x: [T; N]) -> [T; N] {
        x
    }
    #[inline(always)]
    fn one<T: El, const N: usize>(x: T) -> [T; N] {
        core::array::from_fn(|_| x)
    }
    #[inline(always)]
    fn map1<T: El, W: El, const N: usize>(a: [T; N], f: impl Fn(T) -> W) -> [W; N] {
        core::array::from_fn(|i| f(a[i]))
    }
    #[inline(always)]
    fn map2<T: El, X: El, W: El, const N: usize>(a: [T; N], b: [X; N], f: impl Fn(T, X) -> W) -> [W; N] {
        core::array::from_fn(|i| f(a[i], b[i]))
    }
    #[inline(always)]
    fn cmp<T: El, X: El, const N: usize>(a: [T; N], b: [X; N], f: impl Fn(T, X) -> bool) -> [bool; N] {
        core::array::from_fn(|i| f(a[i], b[i]))
    }
    #[inline(always)]
    fn sel<T: El, const N: usize>(c: [bool; N], a: [T; N], b: [T; N]) -> [T; N] {
        // As bits, by a mask of each lane's condition: a choice the compiler keeps as one vector operation of all
        // the lanes (`if`, of lanes unrolled, it may split into pieces, some a lane at a time).
        core::array::from_fn(|i| {
            let k = (c[i] as u64).wrapping_neg();
            T::from_bits((a[i].to_bits() & k) | (b[i].to_bits() & !k))
        })
    }
    #[inline(always)]
    fn mask<const N: usize>(c: [bool; N]) -> [bool; N] {
        c
    }
    #[inline(always)]
    fn cof<const N: usize>(m: [bool; N]) -> [bool; N] {
        m
    }
    #[inline(always)]
    fn cone<const N: usize>(b: bool) -> [bool; N] {
        core::array::from_fn(|_| b)
    }
    #[inline(always)]
    fn cmap1<const N: usize>(a: [bool; N], f: impl Fn(bool) -> bool) -> [bool; N] {
        core::array::from_fn(|i| f(a[i]))
    }
    #[inline(always)]
    fn cmap2<const N: usize>(a: [bool; N], b: [bool; N], f: impl Fn(bool, bool) -> bool) -> [bool; N] {
        core::array::from_fn(|i| f(a[i], b[i]))
    }
    #[inline(always)]
    fn any<const N: usize>(c: [bool; N]) -> bool {
        c.iter().fold(false, |a, &b| a | b)
    }
    #[inline(always)]
    fn all<const N: usize>(c: [bool; N]) -> bool {
        c.iter().fold(true, |a, &b| a & b)
    }
}

/// A shape's lanes' operations that keep no more than their lanes: those of a shape of known lanes, through `L`.
macro_rules! via_lanes {
    () => {
        type C<const N: usize> = [bool; N];
        type Join<O: Shape> = L;
        const LANES: bool = true;
        type Plain = L;
        #[inline(always)]
        fn map1<T: El, W: El, const N: usize>(a: Self::R<T, N>, f: impl Fn(T) -> W) -> Self::R<W, N> {
            Self::of::<W, N>(L::map1(Self::lanes::<T, N>(a), f))
        }
        #[inline(always)]
        fn map2<T: El, X: El, W: El, const N: usize>(a: Self::R<T, N>, b: Self::R<X, N>, f: impl Fn(T, X) -> W) -> Self::R<W, N> {
            Self::of::<W, N>(L::map2(Self::lanes::<T, N>(a), Self::lanes::<X, N>(b), f))
        }
        #[inline(always)]
        fn cmp<T: El, X: El, const N: usize>(a: Self::R<T, N>, b: Self::R<X, N>, f: impl Fn(T, X) -> bool) -> [bool; N] {
            L::cmp(Self::lanes::<T, N>(a), Self::lanes::<X, N>(b), f)
        }
        #[inline(always)]
        fn sel<T: El, const N: usize>(c: [bool; N], a: Self::R<T, N>, b: Self::R<T, N>) -> Self::R<T, N> {
            Self::of::<T, N>(L::sel(c, Self::lanes::<T, N>(a), Self::lanes::<T, N>(b)))
        }
        #[inline(always)]
        fn mask<const N: usize>(c: [bool; N]) -> [bool; N] {
            c
        }
        #[inline(always)]
        fn cof<const N: usize>(m: [bool; N]) -> [bool; N] {
            m
        }
        #[inline(always)]
        fn cone<const N: usize>(b: bool) -> [bool; N] {
            L::cone(b)
        }
        #[inline(always)]
        fn cmap1<const N: usize>(a: [bool; N], f: impl Fn(bool) -> bool) -> [bool; N] {
            L::cmap1(a, f)
        }
        #[inline(always)]
        fn cmap2<const N: usize>(a: [bool; N], b: [bool; N], f: impl Fn(bool, bool) -> bool) -> [bool; N] {
            L::cmap2(a, b, f)
        }
        #[inline(always)]
        fn any<const N: usize>(c: [bool; N]) -> bool {
            L::any(c)
        }
        #[inline(always)]
        fn all<const N: usize>(c: [bool; N]) -> bool {
            L::all(c)
        }
        // With another shape of known lanes on the other side: the lanes.
        type AddOf<S: Shape> = L;
        type SubOf<S: Shape> = L;
        type MulOf<S: Shape> = L;
        #[inline(always)]
        fn add_of<T: El, S: Shape, const N: usize>(a: S::R<T, N>, b: Self::R<T, N>) -> [T; N] {
            zip::<T, S, Self, N>(a, b, T::add)
        }
        #[inline(always)]
        fn sub_of<T: El, S: Shape, const N: usize>(a: S::R<T, N>, b: Self::R<T, N>) -> [T; N] {
            zip::<T, S, Self, N>(a, b, T::sub)
        }
        #[inline(always)]
        fn mul_of<T: El, S: Shape, const N: usize>(a: S::R<T, N>, b: Self::R<T, N>) -> [T; N] {
            zip::<T, S, Self, N>(a, b, T::mul)
        }
        // Its own on the left: the right side's second dispatch (one value keeps it).
        type AddWith<O: Shape> = O::AddOf<Self>;
        type SubWith<O: Shape> = O::SubOf<Self>;
        type MulWith<O: Shape> = O::MulOf<Self>;
        #[inline(always)]
        fn add_to<T: El, O: Shape, const N: usize>(a: Self::R<T, N>, b: O::R<T, N>) -> <O::AddOf<Self> as Shape>::R<T, N> {
            O::add_of::<T, Self, N>(a, b)
        }
        #[inline(always)]
        fn sub_to<T: El, O: Shape, const N: usize>(a: Self::R<T, N>, b: O::R<T, N>) -> <O::SubOf<Self> as Shape>::R<T, N> {
            O::sub_of::<T, Self, N>(a, b)
        }
        #[inline(always)]
        fn mul_to<T: El, O: Shape, const N: usize>(a: Self::R<T, N>, b: O::R<T, N>) -> <O::MulOf<Self> as Shape>::R<T, N> {
            O::mul_of::<T, Self, N>(a, b)
        }
    };
}

/// Consecutive lanes, `x + j` in lane `j` (wrapping): a thread's id, a loop over the lanes' elements. Held as `x`.
///
/// Like every shape of known lanes, its values are made by a kernel's call (a parameter's), kept by `+` or `-` of one
/// value (and `*` of one value makes a [`Lin`]), and lanes after any other operation; its `of` is only of lanes of
/// its shape.
#[derive(Clone, Copy, Default, Debug)]
pub struct Seq;

impl Shape for Seq {
    type R<T: El, const N: usize> = T;
    via_lanes!();
    type MulU = Lin;
    #[inline(always)]
    fn lanes<T: El, const N: usize>(x: T) -> [T; N] {
        core::array::from_fn(|j| x.add(T::from_i128(j as i128)))
    }
    #[inline(always)]
    fn of<T: El, const N: usize>(x: [T; N]) -> T {
        x[0]
    }
    #[inline(always)]
    fn one<T: El, const N: usize>(x: T) -> T {
        x
    }
    #[inline(always)]
    fn add_u<T: El, const N: usize>(x: T, u: T) -> T {
        x.add(u)
    }
    #[inline(always)]
    fn sub_u<T: El, const N: usize>(x: T, u: T) -> T {
        x.sub(u)
    }
    #[inline(always)]
    fn mul_u<T: El, const N: usize>(x: T, u: T) -> (T, T) {
        (x.mul(u), u)
    }
    #[inline(always)]
    fn first<const N: usize>(x: u32) -> Option<u32> {
        (x <= u32::MAX - (N as u32 - 1)).then_some(x)
    }
}

/// Lanes `x + j * s` (wrapping): consecutive lanes times one value, a row of a table of a width. Held as `(x, s)`.
#[derive(Clone, Copy, Default, Debug)]
pub struct Lin;

impl Shape for Lin {
    type R<T: El, const N: usize> = (T, T);
    via_lanes!();
    type MulU = Lin;
    #[inline(always)]
    fn lanes<T: El, const N: usize>(x: (T, T)) -> [T; N] {
        core::array::from_fn(|j| x.0.add(T::from_i128(j as i128).mul(x.1)))
    }
    #[inline(always)]
    fn of<T: El, const N: usize>(x: [T; N]) -> (T, T) {
        (x[0], if N > 1 { x[1].sub(x[0]) } else { T::default() })
    }
    #[inline(always)]
    fn one<T: El, const N: usize>(x: T) -> (T, T) {
        (x, T::default())
    }
    #[inline(always)]
    fn add_u<T: El, const N: usize>(x: (T, T), u: T) -> (T, T) {
        (x.0.add(u), x.1)
    }
    #[inline(always)]
    fn sub_u<T: El, const N: usize>(x: (T, T), u: T) -> (T, T) {
        (x.0.sub(u), x.1)
    }
    #[inline(always)]
    fn mul_u<T: El, const N: usize>(x: (T, T), u: T) -> (T, T) {
        (x.0.mul(u), x.1.mul(u))
    }
}

/// Each lane's address `base + index * SC`: one base and a 32-bit index of each lane of shape `I` ([`L`], [`Seq`] or
/// [`Lin`]). Held as `(base, index)`. An index of consecutive lanes of an element's size is one load or store of
/// them all; with `OWN` (each thread's own element, which every thread reads), a lane that does not run may read its
/// own: a load of all the lanes and a choice, and a store of some a load, a choice and a store of all.
#[derive(Clone, Copy, Default, Debug)]
pub struct At<I: Shape, const SC: usize, const OWN: bool>(core::marker::PhantomData<I>);

impl<I: Shape, const SC: usize, const OWN: bool> Shape for At<I, SC, OWN> {
    type R<T: El, const N: usize> = (T, I::R<u32, N>);
    via_lanes!();
    type MulU = L;
    const OWN: bool = OWN;
    #[inline(always)]
    fn lanes<T: El, const N: usize>(x: (T, I::R<u32, N>)) -> [T; N] {
        let ix = I::lanes(x.1);
        core::array::from_fn(|j| x.0.add(T::from_i128(ix[j] as i128 * SC as i128)))
    }
    #[inline(always)]
    fn of<T: El, const N: usize>(x: [T; N]) -> (T, I::R<u32, N>) {
        (x[0], I::of(core::array::from_fn(|j| ((x[j].to_i128() - x[0].to_i128()) / SC.max(1) as i128) as u32)))
    }
    #[inline(always)]
    fn one<T: El, const N: usize>(x: T) -> (T, I::R<u32, N>) {
        (x, I::one(0))
    }
    #[inline(always)]
    fn add_u<T: El, const N: usize>(x: (T, I::R<u32, N>), u: T) -> (T, I::R<u32, N>) {
        (x.0.add(u), x.1)
    }
    #[inline(always)]
    fn sub_u<T: El, const N: usize>(x: (T, I::R<u32, N>), u: T) -> (T, I::R<u32, N>) {
        (x.0.sub(u), x.1)
    }
    #[inline(always)]
    fn mul_u<T: El, const N: usize>(x: (T, I::R<u32, N>), u: T) -> [T; N] {
        L::mul_u::<T, N>(Self::lanes::<T, N>(x), u)
    }
    #[inline(always)]
    fn run<const N: usize>(x: (usize, I::R<u32, N>), size: usize) -> Option<usize> {
        if size != SC {
            return None;
        }
        I::first::<N>(x.1).map(|f| x.0.wrapping_add(f as usize * SC))
    }
}

/// Consecutive lanes from `x`.
#[inline(always)]
pub fn seq<T: El, const N: usize>(x: T) -> V<T, Seq, N> {
    V(x)
}

/// Lanes `x + j * s`.
#[inline(always)]
pub fn lin<T: El, const N: usize>(x: T, s: T) -> V<T, Lin, N> {
    V((x, s))
}

/// Each lane's address `base + index * S`.
#[inline(always)]
pub fn addr<I: Shape, const SC: usize, const OWN: bool, const N: usize>(base: usize, index: V<u32, I, N>) -> V<usize, At<I, SC, OWN>, N> {
    V((base, index.0))
}

/// A shape's plain shape ([`Shape::Plain`]).
pub type Pl<S> = <S as Shape>::Plain;

/// The shape of an operation's result on shapes `A` and `B`: `U` where both are, else `L`.
pub type J<A, B> = <A as Shape>::Join<B>;

/// A value: `N` lanes of `T`, held as shape `S`.
#[repr(transparent)]
pub struct V<T: El, S: Shape, const N: usize>(pub S::R<T, N>);

impl<T: El, S: Shape, const N: usize> Clone for V<T, S, N> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: El, S: Shape, const N: usize> Copy for V<T, S, N> {}

/// A condition: `N` lanes, each true or false, held as shape `S`.
#[repr(transparent)]
pub struct C<S: Shape, const N: usize>(pub S::C<N>);

impl<S: Shape, const N: usize> Clone for C<S, N> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<S: Shape, const N: usize> Copy for C<S, N> {}

/// `x`, the same in every lane.
#[inline(always)]
pub fn u<T: El, const N: usize>(x: T) -> V<T, U, N> {
    V(x)
}

/// A constant: `x` as `T` (C's conversion), the same in every lane.
#[inline(always)]
pub fn c<T: El, const N: usize>(x: i128) -> V<T, U, N> {
    V(T::from_i128(x))
}

/// Every lane: the running lanes of a call of every lane.
#[inline(always)]
pub fn every<const N: usize>() -> C<U, N> {
    C(true)
}

/// A value of shape `A` held as `B` (a join of `A` and something: `U` to `L` repeats the value).
#[inline(always)]
pub fn up<A: Shape, B: Shape, T: El, const N: usize>(x: A::R<T, N>) -> B::R<T, N> {
    B::of(A::lanes(x))
}

impl<T: El, S: Shape, const N: usize> V<T, S, N> {
    /// The value as shape `B` (`U` to `L` repeats it).
    #[inline(always)]
    pub fn to<B: Shape>(self) -> V<T, J<S, B>, N> {
        V(up::<S, J<S, B>, T, N>(self.0))
    }
    /// Each lane's value.
    #[inline(always)]
    pub fn lanes(self) -> [T; N] {
        S::lanes(self.0)
    }
    /// C's conversion to `W` (an integer's truncation or extension).
    #[inline(always)]
    pub fn cast<W: El>(self) -> V<W, Pl<S>, N> {
        V(Pl::<S>::map1(up::<S, Pl<S>, T, N>(self.0), |x| W::from_i128(x.to_i128())))
    }
    /// The bits of `self` as `W` (`as_type`).
    #[inline(always)]
    pub fn bits<W: El>(self) -> V<W, Pl<S>, N> {
        V(Pl::<S>::map1(up::<S, Pl<S>, T, N>(self.0), |x| W::from_bits(x.to_bits())))
    }
    /// Whether each lane is not zero.
    #[inline(always)]
    pub fn nz(self) -> C<Pl<S>, N> {
        let x = up::<S, Pl<S>, T, N>(self.0);
        C(Pl::<S>::cmp(x, x, |x, _| x != T::default()))
    }
    #[inline(always)]
    pub fn min<B: Shape>(self, o: V<T, B, N>) -> V<T, J<S, B>, N> {
        V(J::<S, B>::map2(up::<S, J<S, B>, T, N>(self.0), up::<B, J<S, B>, T, N>(o.0), T::lmin))
    }
    #[inline(always)]
    pub fn max<B: Shape>(self, o: V<T, B, N>) -> V<T, J<S, B>, N> {
        V(J::<S, B>::map2(up::<S, J<S, B>, T, N>(self.0), up::<B, J<S, B>, T, N>(o.0), T::lmax))
    }
    #[inline(always)]
    pub fn mul_hi<B: Shape>(self, o: V<T, B, N>) -> V<T, J<S, B>, N> {
        V(J::<S, B>::map2(up::<S, J<S, B>, T, N>(self.0), up::<B, J<S, B>, T, N>(o.0), T::mul_hi))
    }
    #[inline(always)]
    pub fn count_ones(self) -> V<T, Pl<S>, N> {
        V(Pl::<S>::map1(up::<S, Pl<S>, T, N>(self.0), T::ones))
    }
    #[inline(always)]
    pub fn leading_zeros(self) -> V<T, Pl<S>, N> {
        V(Pl::<S>::map1(up::<S, Pl<S>, T, N>(self.0), T::clz))
    }
}

macro_rules! binop {
    ($($tr:ident $f:ident;)*) => {$(
        impl<T: El, A: Shape, B: Shape, const N: usize> $tr<V<T, B, N>> for V<T, A, N> {
            type Output = V<T, J<A, B>, N>;
            #[inline(always)]
            fn $f(self, o: V<T, B, N>) -> Self::Output {
                V(J::<A, B>::map2(up::<A, J<A, B>, T, N>(self.0), up::<B, J<A, B>, T, N>(o.0), T::$f))
            }
        }
    )*};
}
binop! {
    Div div; Rem rem; Shl shl; Shr shr;
}
// `+`, `-` and `*` keep a shape of known lanes where the other side is one value (`Shape::AddWith`).
macro_rules! arith {
    ($($tr:ident $f:ident $with:ident $to:ident;)*) => {$(
        impl<T: El, A: Shape, B: Shape, const N: usize> $tr<V<T, B, N>> for V<T, A, N> {
            type Output = V<T, <A as Shape>::$with<B>, N>;
            #[inline(always)]
            fn $f(self, o: V<T, B, N>) -> Self::Output {
                V(A::$to::<T, B, N>(self.0, o.0))
            }
        }
    )*};
}
arith! {
    Add add AddWith add_to; Sub sub SubWith sub_to; Mul mul MulWith mul_to;
}
macro_rules! bitop {
    ($($tr:ident $f:ident $m:ident;)*) => {$(
        impl<T: El, A: Shape, B: Shape, const N: usize> $tr<V<T, B, N>> for V<T, A, N> {
            type Output = V<T, J<A, B>, N>;
            #[inline(always)]
            fn $f(self, o: V<T, B, N>) -> Self::Output {
                V(J::<A, B>::map2(up::<A, J<A, B>, T, N>(self.0), up::<B, J<A, B>, T, N>(o.0), T::$m))
            }
        }
        impl<A: Shape, B: Shape, const N: usize> $tr<C<B, N>> for C<A, N> {
            type Output = C<J<A, B>, N>;
            #[inline(always)]
            fn $f(self, o: C<B, N>) -> Self::Output {
                C(J::<A, B>::cmap2(J::<A, B>::cof(A::mask(self.0)), J::<A, B>::cof(B::mask(o.0)), |x, y| $tr::$f(x, y)))
            }
        }
    )*};
}
bitop! {
    BitAnd bitand and; BitOr bitor or; BitXor bitxor xor;
}
impl<T: El, S: Shape, const N: usize> Neg for V<T, S, N> {
    type Output = V<T, Pl<S>, N>;
    #[inline(always)]
    fn neg(self) -> Self::Output {
        V(Pl::<S>::map1(up::<S, Pl<S>, T, N>(self.0), T::neg))
    }
}
impl<T: El, S: Shape, const N: usize> Not for V<T, S, N> {
    type Output = V<T, Pl<S>, N>;
    #[inline(always)]
    fn not(self) -> Self::Output {
        V(Pl::<S>::map1(up::<S, Pl<S>, T, N>(self.0), T::not))
    }
}
impl<S: Shape, const N: usize> Not for C<S, N> {
    type Output = Self;
    #[inline(always)]
    fn not(self) -> Self {
        C(S::cmap1(self.0, |x| !x))
    }
}

macro_rules! cmpop {
    ($($f:ident $op:tt;)*) => {
        impl<T: El, A: Shape, const N: usize> V<T, A, N> {$(
            /// Each lane's comparison.
            #[inline(always)]
            pub fn $f<B: Shape>(self, o: V<T, B, N>) -> C<J<A, B>, N> {
                C(J::<A, B>::cmp(up::<A, J<A, B>, T, N>(self.0), up::<B, J<A, B>, T, N>(o.0), |x, y| x $op y))
            }
        )*}
    };
}
cmpop! { lt <; le <=; gt >; ge >=; eq ==; ne !=; }

impl<S: Shape, const N: usize> C<S, N> {
    /// Whether a lane is true.
    #[inline(always)]
    pub fn any(self) -> bool {
        S::any(self.0)
    }
    /// Whether every lane is.
    #[inline(always)]
    pub fn all(self) -> bool {
        S::all(self.0)
    }
    /// Each lane's truth as 1 or 0 (C's `bool` as an integer).
    #[inline(always)]
    pub fn int<T: El>(self) -> V<T, S, N> {
        let (one, zero) = (S::one::<T, N>(T::from_i128(1)), S::one::<T, N>(T::default()));
        V(S::sel(self.0, one, zero))
    }
    /// The condition as shape `B`.
    #[inline(always)]
    pub fn to<B: Shape>(self) -> C<J<S, B>, N> {
        C(J::<S, B>::cof(S::mask(self.0)))
    }
    /// Each lane's truth.
    #[inline(always)]
    pub fn mask(self) -> [bool; N] {
        S::mask(self.0)
    }
}

/// `c ? a : b`, lane by lane.
#[inline(always)]
pub fn select<T: El, Q: Shape, A: Shape, B: Shape, const N: usize>(c: C<Q, N>, a: V<T, A, N>, b: V<T, B, N>) -> V<T, J<Q, J<A, B>>, N> {
    type Z<Q, A, B> = J<Q, J<A, B>>;
    let c = <Z<Q, A, B>>::cof(Q::mask(c.0));
    V(<Z<Q, A, B>>::sel(c, up::<A, Z<Q, A, B>, T, N>(a.0), up::<B, Z<Q, A, B>, T, N>(b.0)))
}

/// `c ? a : b` of conditions, lane by lane.
#[inline(always)]
pub fn select_c<Q: Shape, A: Shape, B: Shape, const N: usize>(c: C<Q, N>, a: C<A, N>, b: C<B, N>) -> C<J<Q, J<A, B>>, N> {
    type Z<Q, A, B> = J<Q, J<A, B>>;
    let (c, a, b) = (Q::mask(c.0), A::mask(a.0), B::mask(b.0));
    C(<Z<Q, A, B>>::cof(core::array::from_fn(|i| (c[i] & a[i]) | (!c[i] & b[i]))))
}

impl<T: El, S: Shape, const N: usize> V<T, S, N> {
    /// `self` with `x` in each lane where `k` is true: an assignment under a condition. `X` and `K` are no wider
    /// than `S` (a variable's shape is the join of what is assigned to it, and of the conditions it is assigned under).
    #[inline(always)]
    pub fn set<K: Shape, X: Shape>(self, k: C<K, N>, x: V<T, X, N>) -> Self {
        V(S::sel(S::cof(K::mask(k.0)), S::of(X::lanes(x.0)), self.0))
    }
    /// The value held as shape `B`, no narrower than its own (where `B` is `U`, so is the value's): a value
    /// assigned to a variable of the shape the generator declared.
    #[inline(always)]
    pub fn at<B: Shape>(self) -> V<T, B, N> {
        V(B::of(S::lanes(self.0)))
    }
}

impl<S: Shape, const N: usize> C<S, N> {
    /// [`V::set`] of a condition.
    #[inline(always)]
    pub fn set<K: Shape, X: Shape>(self, k: C<K, N>, x: C<X, N>) -> Self {
        let (k, x, t) = (K::mask(k.0), X::mask(x.0), S::mask(self.0));
        C(S::cof(core::array::from_fn(|i| if k[i] { x[i] } else { t[i] })))
    }
    /// [`V::at`] of a condition.
    #[inline(always)]
    pub fn at<B: Shape>(self) -> C<B, N> {
        C(B::cof(S::mask(self.0)))
    }
}

/// The element at `a` in each lane of `k` (and the type's zero elsewhere): one load where `a` is one address.
///
/// # Safety
///
/// Each running lane's address is a readable `T`.
#[inline(always)]
pub unsafe fn load<T: El, K: Shape, A: Shape, const N: usize>(k: C<K, N>, a: V<usize, A, N>) -> V<T, Pl<A>, N> {
    if !A::LANES {
        if !k.any() {
            return V(Pl::<A>::one(T::default()));
        }
        let p = A::lanes(a.0)[0];
        // SAFETY: the caller's.
        return V(Pl::<A>::one(unsafe { (p as *const T).read_unaligned() }));
    }
    let m = K::mask(k.0);
    // Consecutive elements: one load of them all, where every lane runs or each may read its own.
    if let Some(at) = A::run::<N>(a.0, core::mem::size_of::<T>())
        && (k.all() || A::OWN)
    {
        // SAFETY: the caller's, for each running lane; with `OWN`, each lane's.
        let v = unsafe { (at as *const [T; N]).read_unaligned() };
        return V(Pl::<A>::of(if k.all() { v } else { L::sel(m, v, core::array::from_fn(|_| T::default())) }));
    }
    let p = A::lanes(a.0);
    if A::OWN {
        // SAFETY: each lane's (`OWN`).
        let v: [T; N] = core::array::from_fn(|i| unsafe { (p[i] as *const T).read_unaligned() });
        return V(Pl::<A>::of(L::sel(m, v, core::array::from_fn(|_| T::default()))));
    }
    // A lane that does not run reads zeros of its own (`ZEROS`): each lane's address chosen, then read, with no branch
    // (a load is not moved past its lane's test, which may keep it from faulting).
    let z = ZEROS.as_ptr() as usize;
    // SAFETY: the caller's, for each running lane; `ZEROS` for the others.
    V(Pl::<A>::of(core::array::from_fn(|i| {
        let k = (m[i] as usize).wrapping_neg();
        // SAFETY: as above.
        unsafe { (((p[i] & k) | (z & !k)) as *const T).read_unaligned() }
    })))
}

/// What a lane that does not run reads ([`load`]): zeros, as wide as any element.
static ZEROS: [u64; 2] = [0; 2];

/// `x` written at `a` by each lane of `k`, in the lanes' order: one store where every part is one value.
///
/// # Safety
///
/// Each running lane's address is a writable `T`.
#[inline(always)]
pub unsafe fn store<T: El, K: Shape, A: Shape, X: Shape, const N: usize>(k: C<K, N>, a: V<usize, A, N>, x: V<T, X, N>) {
    if !A::LANES && !X::LANES {
        if k.any() {
            // SAFETY: the caller's.
            unsafe { (A::lanes(a.0)[0] as *mut T).write_unaligned(X::lanes(x.0)[0]) };
        }
        return;
    }
    let (m, v) = (K::mask(k.0), X::lanes(x.0));
    // Consecutive elements: one store of them all where every lane runs; with `OWN`, of what is there where a lane
    // does not.
    if let Some(at) = A::run::<N>(a.0, core::mem::size_of::<T>()) {
        if k.all() {
            // SAFETY: the caller's.
            unsafe { (at as *mut [T; N]).write_unaligned(v) };
            return;
        }
        if A::OWN {
            // SAFETY: each lane's (`OWN`): no other thread writes a lane's element.
            unsafe {
                let old = (at as *const [T; N]).read_unaligned();
                (at as *mut [T; N]).write_unaligned(L::sel(m, v, old));
            }
            return;
        }
    }
    let p = A::lanes(a.0);
    for i in 0..N {
        if m[i] {
            // SAFETY: the caller's.
            unsafe { (p[i] as *mut T).write_unaligned(v[i]) };
        }
    }
}

/// An atomic operation by each lane of `k` in turn (`w`: a compare-exchange's new value), each lane's old value.
///
/// At one address, an add, subtract, `and`, `or`, least or largest is one atomic for the running lanes, as if each ran
/// in turn from the lowest: of their values combined (a subtract's summed), each lane's old value the first combined
/// with the values of the running lanes below it.
///
/// # Safety
///
/// Each running lane's address is an aligned `T` accessed only atomically.
#[inline(always)]
pub unsafe fn atomic<T: El, K: Shape, A: Shape, X: Shape, W: Shape, const N: usize>(k: C<K, N>, op: Rmw, a: V<usize, A, N>, x: V<T, X, N>, w: V<T, W, N>) -> V<T, L, N> {
    // A load or a store of consecutive elements: the lanes' one vector load or store ([`load`], [`store`]), each
    // element's access as single-copy atomic as its own (an aligned element of a vector access, on the CPUs a kernel
    // runs on), as a relaxed atomic's.
    if matches!(op, Rmw::Load | Rmw::Store) && A::run::<N>(a.0, core::mem::size_of::<T>()).is_some() {
        if op == Rmw::Load {
            // SAFETY: the caller's.
            return V(L::of(unsafe { load::<T, K, A, N>(k, a) }.lanes()));
        }
        // SAFETY: the caller's.
        unsafe { store(k, a, x) };
        return V(X::lanes(x.0));
    }
    let (m, p, v, w) = (K::mask(k.0), A::lanes(a.0), X::lanes(x.0), W::lanes(w.0));
    let mut o: [T; N] = core::array::from_fn(|_| T::default());
    if !A::LANES && matches!(op, Rmw::Add | Rmw::Sub | Rmw::And | Rmw::Or | Rmw::Min | Rmw::Max) {
        let with = |a: T, b: T| match op {
            Rmw::Add | Rmw::Sub => a.add(b),
            Rmw::And => a.and(b),
            Rmw::Or => a.or(b),
            Rmw::Min => a.lmin(b),
            _ => a.lmax(b),
        };
        // Each running lane's sum (or other combination) of the running lanes' values below it, and of them all.
        let mut below: [Option<T>; N] = [None; N];
        let mut all: Option<T> = None;
        for i in 0..N {
            below[i] = all;
            if m[i] {
                all = Some(match all { Some(t) => with(t, v[i]), None => v[i] });
            }
        }
        let Some(all) = all else { return V(o) };
        // SAFETY: the caller's, for the running lanes' one address.
        let first = unsafe { T::rmw(p[0] as *mut T, op, all, w[0]) };
        for i in 0..N {
            o[i] = match (below[i], op) {
                (None, _) => first,
                (Some(b), Rmw::Sub) => first.sub(b),
                (Some(b), _) => with(first, b),
            };
        }
        return V(o);
    }
    for i in 0..N {
        if m[i] {
            // SAFETY: the caller's.
            o[i] = unsafe { T::rmw(p[i] as *mut T, op, v[i], w[i]) };
        }
    }
    V(o)
}

// ---- A SIMD group's operations: a value of `N` lanes that is the whole group (the generator calls them only so). ----

/// The lanes of `k` where `c` holds, as bits (lane `i` bit `i`).
#[inline(always)]
pub fn ballot<K: Shape, Q: Shape, const N: usize>(k: C<K, N>, c: C<Q, N>) -> V<u64, U, N> {
    let (m, c) = (K::mask(k.0), Q::mask(c.0));
    V((0..N).fold(0u64, |b, i| b | (((m[i] & c[i]) as u64) << i)))
}

/// Lane `from`'s value (taken modulo the group), in each lane.
#[inline(always)]
pub fn shuffle<T: El, X: Shape, F: Shape, const N: usize>(x: V<T, X, N>, from: V<u32, F, N>) -> V<T, J<X, F>, N> {
    let (v, f) = (X::lanes(x.0), F::lanes(from.0));
    V(J::<X, F>::of(core::array::from_fn(|i| v[f[i] as usize % N])))
}

/// The sum (`Rmw::Add`), least (`Min`) or largest (`Max`) of the running lanes' values, in every lane.
#[inline(always)]
pub fn reduce<T: El, K: Shape, X: Shape, const N: usize>(k: C<K, N>, op: Rmw, x: V<T, X, N>) -> V<T, U, N> {
    let (m, v) = (K::mask(k.0), X::lanes(x.0));
    let mut r: Option<T> = None;
    for i in 0..N {
        if m[i] {
            r = Some(match (r, op) {
                (None, _) => v[i],
                (Some(a), Rmw::Min) => a.lmin(v[i]),
                (Some(a), Rmw::Max) => a.lmax(v[i]),
                (Some(a), _) => a.add(v[i]),
            });
        }
    }
    V(r.unwrap_or_default())
}

// ---- A kernel's Rust's lanes: its registers as 32-bit words, lane `j` word `j` (64-bit lanes: the low halves', then the
// high halves'), each narrower integer extended to 32 bits as its type is (a signed one's sign). ----

/// Lanes held as 32-bit words.
#[inline(always)]
pub fn of32<T: El, const N: usize>(w: [u32; N]) -> V<T, L, N> {
    V(core::array::from_fn(|i| T::from_i128(w[i] as i128)))
}

/// Lanes held as their 64 bits' halves, the low then the high.
#[inline(always)]
pub fn of64<T: El, const N: usize>(w: [[u32; N]; 2]) -> V<T, L, N> {
    V(core::array::from_fn(|i| T::from_bits(w[0][i] as u64 | (w[1][i] as u64) << 32)))
}

/// A condition held as words, all ones where true.
#[inline(always)]
pub fn of_mask<const N: usize>(w: [u32; N]) -> C<L, N> {
    C(core::array::from_fn(|i| w[i] != 0))
}

/// [`of32`]'s inverse.
#[inline(always)]
pub fn words32<T: El, const N: usize>(x: V<T, L, N>) -> [u32; N] {
    core::array::from_fn(|i| x.0[i].to_i128() as u32)
}

/// [`of64`]'s inverse.
#[inline(always)]
pub fn words64<T: El, const N: usize>(x: V<T, L, N>) -> [[u32; N]; 2] {
    [core::array::from_fn(|i| x.0[i].to_bits() as u32), core::array::from_fn(|i| (x.0[i].to_bits() >> 32) as u32)]
}

/// [`of_mask`]'s inverse.
#[inline(always)]
pub fn mask_words<const N: usize>(c: C<L, N>) -> [u32; N] {
    core::array::from_fn(|i| if c.0[i] { u32::MAX } else { 0 })
}

/// The UglyKL library's functions, generic over their elements, their arguments' shapes and the lanes (generated).
pub mod lib_ukl;
#[cfg(target_arch = "aarch64")]
pub mod neon;

#[cfg(test)]
mod tests;
