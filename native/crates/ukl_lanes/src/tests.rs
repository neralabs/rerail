//! The vocabulary's shapes agree: a function written once over its arguments' shapes gives, at every lane, what the
//! scalar C gives, whichever shapes it is called with; and the operators' result shapes are their joins.

use super::*;

/// `ukl_min`'s Rust as the generator writes a library function: generic over the element, the shapes and the lanes.
#[inline(always)]
fn min_of<T: El, A: Shape, B: Shape, const N: usize>(a: V<T, A, N>, b: V<T, B, N>) -> V<T, J<A, B>, N> {
    select(a.lt(b), a, b).at()
}

/// A loop whose rounds each lane runs its own count of: the bits of `x` cleared one at a time, counted.
#[inline(always)]
fn bits_by_rounds<K: Shape, X: Shape, const N: usize>(k: C<K, N>, x: V<u32, X, N>) -> V<u32, X, N> {
    let mut x = x;
    let mut n: V<u32, X, N> = V(X::one(0));
    let mut on: C<X, N> = C(X::cone(true));
    loop {
        // The lanes still in the loop: those whose condition holds.
        on = on.set(on, x.nz());
        if !(k.to::<X>() & on).any() {
            break;
        }
        n = n.set(on, n + u(1u32));
        x = x.set(on, x & (x - u(1u32)));
    }
    n
}

#[test]
fn a_function_of_shapes_is_the_scalar_one_at_every_lane() {
    let a = [5u32, 9, 0, u32::MAX, 7, 7, 1, 2];
    let b = [6u32, 3, 0, 1, 8, 7, 0, 4];
    let ll = min_of::<u32, L, L, 8>(V(a), V(b)).lanes();
    let ul = min_of::<u32, U, L, 8>(u(4u32), V(b)).lanes();
    let uu = min_of::<u32, U, U, 8>(u(4u32), u(3u32));
    for i in 0..8 {
        assert_eq!(ll[i], a[i].min(b[i]));
        assert_eq!(ul[i], 4u32.min(b[i]));
    }
    // One value for every lane, held once: a `u32`, not lanes.
    let one: u32 = uu.0;
    assert_eq!(one, 3);
}

#[test]
fn a_loop_runs_each_lanes_own_rounds() {
    let x = [0u32, 1, 3, 0xff, 0x8000_0001, 6, 7, u32::MAX];
    let n = bits_by_rounds(every::<8>(), V::<u32, L, 8>(x)).lanes();
    for i in 0..8 {
        assert_eq!(n[i], x[i].count_ones());
    }
    let one: u32 = bits_by_rounds(every::<8>(), u::<u32, 8>(0xf0f0)).0;
    assert_eq!(one, 8);
    // Called under running lanes: those give their own counts (a lane that does not run may compute anything;
    // nothing reads it).
    let k = C::<L, 8>([true, false, true, false, true, false, true, false]);
    let n = bits_by_rounds(k, V::<u32, L, 8>(x)).lanes();
    for i in (0..8).step_by(2) {
        assert_eq!(n[i], x[i].count_ones());
    }
}

#[test]
fn operators_wrap_shift_modulo_and_divide_by_zero_to_zero() {
    let a = V::<u32, L, 4>([u32::MAX, 8, 9, 1]);
    assert_eq!((a + u(1u32)).lanes(), [0, 9, 10, 2]);
    assert_eq!((a << u(33u32)).lanes(), [u32::MAX << 1, 16, 18, 2]);
    assert_eq!((a / V::<u32, L, 4>([0, 2, 0, 1])).lanes(), [0, 4, 0, 1]);
    assert_eq!((-u::<i32, 4>(i32::MIN)).0, i32::MIN);
    assert_eq!(V::<u64, L, 2>([1 << 40, 3]).cast::<u32>().lanes(), [0, 3]);
    assert_eq!(V::<i32, L, 2>([-1, 3]).cast::<u64>().lanes(), [u64::MAX, 3]);
}

#[test]
fn memory_is_read_and_written_by_the_running_lanes_alone() {
    let mut w = [10u32, 20, 30, 40];
    let base = w.as_mut_ptr() as usize;
    let at = V::<usize, L, 4>([base, base + 4, base + 8, base + 12]);
    let k = C::<L, 4>([true, false, true, true]);
    // SAFETY: each running lane's address is one of `w`'s words.
    unsafe {
        assert_eq!(load::<u32, L, L, 4>(k, at).lanes(), [10, 0, 30, 40]);
        store(k, at, V::<u32, L, 4>([1, 2, 3, 4]));
        assert_eq!(w, [1, 20, 3, 4]);
        let old = atomic(every::<4>(), Rmw::Add, u::<usize, 4>(base), u(5u32), u(0u32)).lanes();
        assert_eq!(old, [1, 6, 11, 16]);
        assert_eq!(w[0], 21);
    }
    let b = ballot(every::<4>(), V::<u32, L, 4>([0, 1, 0, 2]).nz()).0;
    assert_eq!(b, 0b1010);
    assert_eq!(reduce(k, Rmw::Add, V::<u32, L, 4>([1, 2, 3, 4])).0, 8);
    assert_eq!(shuffle(V::<u32, L, 4>([7, 8, 9, 10]), u(2u32)).lanes(), [9, 9, 9, 9]);
}
