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
    let k = cond::<L, 8>([true, false, true, false, true, false, true, false]);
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
    let k = cond::<L, 4>([true, false, true, true]);
    // SAFETY: each running lane's address is one of `w`'s words.
    unsafe {
        assert_eq!(load::<u32, L, L, 4>(k, at).lanes(), [10, 0, 30, 40]);
        store(k, at, V::<u32, L, 4>([1, 2, 3, 4]));
        assert_eq!(w, [1, 20, 3, 4]);
        let old = atomic(every::<4>(), Rmw::Add, u::<usize, 4>(base), u(5u32), u(0u32)).lanes();
        assert_eq!(old, [1, 6, 11, 16]);
        assert_eq!(w[0], 21);
        // One value at one address, some lanes running: as if each ran in turn, the others' old values unread.
        let old = atomic(k, Rmw::Sub, u::<usize, 4>(base), u(2u32), u(0u32)).lanes();
        assert_eq!((old[0], old[2], old[3], w[0]), (21, 19, 17, 15));
        let old = atomic(k, Rmw::Max, u::<usize, 4>(base), u(18u32), u(0u32)).lanes();
        assert_eq!((old[0], old[2], old[3], w[0]), (15, 18, 18, 18));
        let old = atomic(cond::<L, 4>([false; 4]), Rmw::Add, u::<usize, 4>(base), u(9u32), u(0u32)).lanes();
        assert_eq!((old, w[0]), ([0; 4], 18));
        // Each lane's value at one address: their sum or largest, once.
        let old = atomic(k, Rmw::Add, u::<usize, 4>(base), V::<u32, L, 4>([1, 100, 2, 3]), u(0u32)).lanes();
        assert_eq!((old[0], old[2], old[3], w[0]), (18, 19, 21, 24));
        let old = atomic(k, Rmw::Max, u::<usize, 4>(base), V::<u32, L, 4>([30, 100, 20, 40]), u(0u32)).lanes();
        assert_eq!((old[0], old[2], old[3], w[0]), (24, 30, 30, 40));
    }
    let b = ballot(every::<4>(), V::<u32, L, 4>([0, 1, 0, 2]).nz()).0;
    assert_eq!(b, 0b1010);
    assert_eq!(reduce(k, Rmw::Add, V::<u32, L, 4>([1, 2, 3, 4])).0, 8);
    assert_eq!(shuffle(V::<u32, L, 4>([7, 8, 9, 10]), u(2u32)).lanes(), [9, 9, 9, 9]);
}

// ---- The generated library (`lib_ukl`): each function at one value and at lanes, against the C's meaning. ----

use crate::lib_ukl as lib;

/// The C's `ukl_select64`: the position of set bit `k` of `w`, or 64.
fn select64(w: u64, k: u32) -> u32 {
    (0..64).filter(|b| w >> b & 1 != 0).nth(k as usize).unwrap_or(64)
}

/// The C's `ukl_bitset_next`.
fn bitset_next(words: &[u32], nbits: u32, from: u32) -> u32 {
    (from..nbits).find(|&i| words[(i >> 5) as usize] >> (i & 31) & 1 != 0).unwrap_or(u32::MAX)
}

#[test]
fn the_librarys_select_and_rank_are_the_cs_at_one_value_and_at_lanes() {
    let w = [0u64, 1, 0x8000_0000_0000_0000, 0xf0f0_f0f0_0f0f_0f0f, u64::MAX, 0x10_0000_0001, 6, 0xdead_beef_cafe_f00d];
    let k = [0u32, 0, 0, 13, 63, 1, 2, 20];
    // SAFETY: neither reads memory.
    unsafe {
        let l = lib::ukl_select64(every::<8>(), V::<u64, L, 8>(w), V::<u32, L, 8>(k)).lanes();
        let r = lib::ukl_rank64(every::<8>(), V::<u64, L, 8>(w), V::<u32, L, 8>(k)).lanes();
        for i in 0..8 {
            assert_eq!(l[i], select64(w[i], k[i]), "select64 lane {i}");
            assert_eq!(r[i], (w[i] & ((1u64 << k[i]) - 1)).count_ones(), "rank64 lane {i}");
            // One value for every lane: the scalar function, held once.
            let one: u32 = lib::ukl_select64(every::<8>(), u::<u64, 8>(w[i]), u::<u32, 8>(k[i])).0;
            assert_eq!(one, select64(w[i], k[i]));
            // A word for every lane, a bit each.
            let ul = lib::ukl_select64(every::<8>(), u::<u64, 8>(w[i]), V::<u32, L, 8>(k)).lanes();
            for j in 0..8 {
                assert_eq!(ul[j], select64(w[i], k[j]));
            }
        }
        let t = lib::ukl_ctz32(every::<4>(), V::<u32, L, 4>([1, 8, 0x8000_0000, 12])).lanes();
        assert_eq!(t, [0, 3, 31, 2]);
        let h = lib::ukl_umulhi64(every::<2>(), V::<u64, L, 2>([u64::MAX, 1 << 40]), u::<u64, 2>(1 << 30)).lanes();
        assert_eq!(h, [((u64::MAX as u128 * (1 << 30)) >> 64) as u64, 1 << 6]);
    }
}

#[test]
fn the_librarys_generic_overloads_take_each_type() {
    // `ukl_min` of each C overload's type: one generic function.
    // SAFETY: none reads memory.
    unsafe {
        assert_eq!(lib::ukl_min::<u32, _, _, _, 4>(every(), V::<u32, L, 4>([1, 9, 3, 7]), u(5)).lanes(), [1, 5, 3, 5]);
        assert_eq!(lib::ukl_min::<i32, _, _, _, 4>(every(), V::<i32, L, 4>([-1, 9, -3, 7]), u(0)).lanes(), [-1, 0, -3, 0]);
        assert_eq!(lib::ukl_max::<u64, _, _, _, 2>(every(), V::<u64, L, 2>([1 << 40, 2]), u(3)).lanes(), [1 << 40, 3]);
    }
}

#[test]
fn the_librarys_bitset_search_reads_each_lanes_words() {
    let words = [0u32, 0x10, 0, 0, 0x8000_0001, 0, 0, 0];
    let p = words.as_ptr() as usize;
    let nbits = 8 * 32 - 3;
    let from = [0u32, 5, 37, 38, 100, 128, 129, 300];
    // SAFETY: each lane's words are `words`, read below `nbits`.
    unsafe {
        let n = lib::ukl_bitset_next(every::<8>(), u::<usize, 8>(p), u::<u32, 8>(nbits), V::<u32, L, 8>(from)).lanes();
        for i in 0..8 {
            assert_eq!(n[i], bitset_next(&words, nbits, from[i]), "from {}", from[i]);
        }
        for &f in &from {
            let one: u32 = lib::ukl_bitset_next(every::<8>(), u::<usize, 8>(p), u::<u32, 8>(nbits), u::<u32, 8>(f)).0;
            assert_eq!(one, bitset_next(&words, nbits, f));
        }
    }
}

// ---- Shapes of known lanes: consecutive lanes, a stride, an address of an index. ----

/// Each shape of known lanes holds the lanes it says; `+`, `-` and `*` of one value keep it (`Seq * U` a `Lin`), and
/// any other operation gives its lanes.
#[test]
fn shapes_of_known_lanes_are_their_lanes_and_keep_them_by_one_value() {
    let s = seq::<u32, 4>(10);
    assert_eq!(s.lanes(), [10, 11, 12, 13]);
    let t: V<u32, Seq, 4> = s + u(5u32) - u(1u32);
    assert_eq!(t.lanes(), [14, 15, 16, 17]);
    let n: V<u32, Lin, 4> = s * u(3u32);
    assert_eq!(n.lanes(), [30, 33, 36, 39]);
    let n2: V<u32, Lin, 4> = u(2u32) * n + u(1u32);
    assert_eq!(n2.lanes(), [61, 67, 73, 79]);
    // With lanes, or another shape of known lanes, or any other operation: lanes.
    let l: V<u32, L, 4> = s + s;
    assert_eq!(l.lanes(), [20, 22, 24, 26]);
    let l: V<u32, L, 4> = s & u(1u32);
    assert_eq!(l.lanes(), [0, 1, 0, 1]);
    let d: V<u32, L, 4> = u(20u32) - s;
    assert_eq!(d.lanes(), [10, 9, 8, 7]);
    assert_eq!(s.lt(u(12u32)).mask(), [true, true, false, false]);
    assert_eq!(s.cast::<u64>().lanes(), [10, 11, 12, 13]);
    // Consecutive lanes that wrap are not one run.
    assert_eq!(Seq::first::<4>(u32::MAX - 1), None);
    assert_eq!(seq::<u32, 4>(u32::MAX - 1).lanes(), [u32::MAX - 1, u32::MAX, 0, 1]);
    let a = addr::<Seq, 4, false, 4>(1000, seq(2));
    assert_eq!(a.lanes(), [1008, 1012, 1016, 1020]);
    let a2: V<usize, At<Seq, 4, false>, 4> = a + u(8usize);
    assert_eq!(a2.lanes(), [1016, 1020, 1024, 1028]);
    let a3 = addr::<L, 136, false, 4>(0, V::<u32, L, 4>([3, 0, 1, 7]));
    assert_eq!(a3.lanes(), [408, 0, 136, 952]);
}

/// Loads and stores at an address of consecutive elements are one of them all where every lane runs; with `OWN`, a
/// lane that does not run reads its own (a store writes only the lanes that run); others are each lane's.
#[test]
fn consecutive_and_own_addresses_read_and_write_as_each_lane() {
    let mut w = [1u32, 2, 3, 4, 5, 6, 7, 8];
    let base = w.as_mut_ptr() as usize;
    let some = cond::<L, 4>([true, false, true, false]);
    // SAFETY: every address is one of `w`'s words.
    unsafe {
        let a = addr::<Seq, 4, false, 4>(base, seq(2));
        assert_eq!(load::<u32, U, _, 4>(every(), a).lanes(), [3, 4, 5, 6]);
        assert_eq!(load::<u32, L, _, 4>(some, a).lanes(), [3, 0, 5, 0]);
        let own = addr::<Seq, 4, true, 4>(base, seq(2));
        assert_eq!(load::<u32, L, _, 4>(some, own).lanes(), [3, 0, 5, 0]);
        // An element of another size: each lane's.
        let bytes = addr::<Seq, 1, false, 4>(base, seq(0));
        assert_eq!(load::<u8, U, _, 4>(every(), bytes).lanes(), [1, 0, 0, 0]);
        store(some, own, V::<u32, L, 4>([30, 40, 50, 60]));
        assert_eq!(w, [1, 2, 30, 4, 50, 6, 7, 8]);
        store(every(), a, V::<u32, L, 4>([9, 9, 9, 9]));
        assert_eq!(w, [1, 2, 9, 9, 9, 9, 7, 8]);
        store(some, addr::<L, 4, false, 4>(base, V::<u32, L, 4>([7, 5, 0, 1])), u(70u32));
        assert_eq!(w, [70, 2, 9, 9, 9, 9, 7, 70]);
        assert_eq!(load::<u32, U, _, 4>(every(), addr::<L, 4, true, 4>(base, V::<u32, L, 4>([7, 6, 0, 1]))).lanes(), [70, 7, 70, 2]);
    }
}

/// A frame variable's address is one place where what it holds is one value, else each lane's own; a structure's copy
/// and clear write each running lane's bytes, one value's once.
#[test]
fn frame_variables_copies_and_clears_are_each_lanes() {
    let mut fr = [[0u64; 2]; 4];
    let base = fr.as_mut_ptr() as usize;
    assert_eq!(faddr::<U, 4>(base, 16).lanes(), [base; 4]);
    assert_eq!(faddr::<L, 4>(base, 16).lanes(), [base, base + 16, base + 32, base + 48]);
    let src = [[1u64, 2], [3, 4], [5, 6], [7, 8]];
    let from = V::<usize, L, 4>(core::array::from_fn(|i| src.as_ptr() as usize + 16 * i));
    let some = cond::<L, 4>([true, false, true, true]);
    // SAFETY: every address is one of `fr`'s or `src`'s lanes, 16 bytes each.
    unsafe {
        copy::<16, L, L, L, 4>(some, faddr::<L, 4>(base, 16), from);
        assert_eq!(fr, [[1, 2], [0, 0], [5, 6], [7, 8]]);
        // One value to one place: lane 0's.
        copy::<16, L, U, U, 4>(some, faddr::<U, 4>(base, 16), u(src.as_ptr() as usize + 16));
        assert_eq!(fr[0], [3, 4]);
        zero::<8, L, L, 4>(some, faddr::<L, 4>(base, 16));
        assert_eq!(fr, [[0, 4], [0, 0], [0, 6], [0, 8]]);
    }
    let g = Bytes([1u8, 2, 3]);
    assert_eq!((&g as *const Bytes<3> as usize) % 16, 0, "constant memory at 16 bytes");
}

/// A call few lanes make: the running lanes where they are each lane's and at most `most` run, none where the lanes
/// are one value; each lane's value as one value; a result of one value every lane's.
#[test]
fn few_lanes_calls_are_each_running_lanes_alone() {
    assert_eq!(few(cond::<L, 4>([false, true, false, true]), 2), Some(0b1010));
    assert_eq!(few(cond::<L, 4>([true, true, false, true]), 2), None);
    assert_eq!(few(cond::<L, 4>([false; 4]), 2), Some(0));
    assert_eq!(few(every::<4>(), 8), None, "one value's lanes: the call of the lanes");
    assert_eq!(V::<u32, L, 4>([5, 6, 7, 8]).lane(2).lanes(), [7; 4]);
    assert_eq!(cond::<L, 4>([false, true, false, false]).lane(1).mask(), [true; 4]);
    let (mut r, mut first) = ([0u32; 4], true);
    put(&mut r, &mut first, 1, 9);
    assert_eq!(r, [9; 4]);
    put(&mut r, &mut first, 3, 4);
    assert_eq!(r, [9, 9, 9, 4]);
}

/// A load at an address of an index that every running lane shares is one load of that row; the others read zeros.
#[test]
fn a_row_every_running_lane_shares_is_read_once() {
    let w = [[1u32, 2], [3, 4], [5, 6]];
    let base = w.as_ptr() as usize;
    let some = cond::<L, 4>([true, false, true, true]);
    // SAFETY: every running lane's address is one of `w`'s words.
    unsafe {
        let a = addr::<L, 8, false, 4>(base, V::<u32, L, 4>([2, 0, 2, 2])) + u::<usize, 4>(4);
        assert_eq!(load::<u32, L, _, 4>(some, a).lanes(), [6, 0, 6, 6]);
        let a = addr::<L, 8, false, 4>(base, V::<u32, L, 4>([2, 0, 1, 2]));
        assert_eq!(load::<u32, L, _, 4>(some, a).lanes(), [5, 0, 3, 5]);
    }
}

/// Each operation's vector form ([`vector`]) is its scalar form's at every lane: each element of 32 and 64 bits,
/// and of 8 and 16, signed and not, at values of every sign, shifts past the element's bits, and wrapping products and sums.
#[test]
fn vector_forms_are_the_scalar_ones() {
    type Ops<T> = [(Op2, fn(T, T) -> T); 10];
    type Cmps<T> = [(Cmp, fn(&T, &T) -> bool); 6];
    fn check<T: El + core::fmt::Debug>(vals: [T; 8], ws: [T; 8]) {
        let ops: Ops<T> = [
            (Op2::Add, T::add),
            (Op2::Sub, T::sub),
            (Op2::Mul, T::mul),
            (Op2::And, T::and),
            (Op2::Or, T::or),
            (Op2::Xor, T::xor),
            (Op2::Shl, T::shl),
            (Op2::Shr, T::shr),
            (Op2::Min, T::lmin),
            (Op2::Max, T::lmax),
        ];
        for (op, f) in ops {
            let want: [T; 8] = core::array::from_fn(|i| f(vals[i], ws[i]));
            if let Some(got) = vector::bin(op, vals, ws) {
                assert_eq!(got, want, "{op:?} of {}", core::any::type_name::<T>());
            }
        }
        let cmps: Cmps<T> = [(Cmp::Eq, T::eq), (Cmp::Ne, T::ne), (Cmp::Lt, T::lt), (Cmp::Le, T::le), (Cmp::Gt, T::gt), (Cmp::Ge, T::ge)];
        for (op, f) in cmps {
            let want: [u32; 8] = core::array::from_fn(|i| (f(&vals[i], &ws[i]) as u32).wrapping_neg());
            assert_eq!(vector::cmp(op, vals, ws).unwrap_or(want), want, "{op:?} of {}", core::any::type_name::<T>());
        }
        let m: [u32; 8] = core::array::from_fn(|i| if i % 3 == 0 { u32::MAX } else { 0 });
        let want: [T; 8] = core::array::from_fn(|i| if m[i] != 0 { vals[i] } else { ws[i] });
        assert_eq!(vector::sel(m, vals, ws).unwrap_or(want), want, "select of {}", core::any::type_name::<T>());
        fn cast_to<T: El + core::fmt::Debug, W: El + core::fmt::Debug>(vals: [T; 8]) {
            let want: [W; 8] = core::array::from_fn(|i| W::from_i128(vals[i].to_i128()));
            assert_eq!(vector::cast::<T, W, 8>(vals).unwrap_or(want), want, "{} as {}", core::any::type_name::<T>(), core::any::type_name::<W>());
        }
        cast_to::<T, u32>(vals);
        cast_to::<T, i32>(vals);
        cast_to::<T, u64>(vals);
        cast_to::<T, i64>(vals);
        cast_to::<T, usize>(vals);
    }
    let a: [i64; 8] = [0, 1, -1, 7, i64::MIN, i64::MAX, -123_456_789_012, 0x1234_5678_9abc];
    let b: [i64; 8] = [3, 31, 32, 33, 63, 64, -5, 1 << 40];
    check::<u32>(a.map(|x| x as u32), b.map(|x| x as u32));
    check::<i32>(a.map(|x| x as i32), b.map(|x| x as i32));
    check::<u64>(a.map(|x| x as u64), b.map(|x| x as u64));
    check::<i64>(a, b);
    check::<usize>(a.map(|x| x as usize), b.map(|x| x as usize));
    check::<u8>(a.map(|x| x as u8), b.map(|x| x as u8));
    check::<i8>(a.map(|x| x as i8), b.map(|x| x as i8));
    check::<u16>(a.map(|x| x as u16), b.map(|x| x as u16));
    check::<i16>(a.map(|x| x as i16), b.map(|x| x as i16));
    // Each operation through the shapes, of lanes and one value, as written.
    let x = V::<i32, L, 8>(a.map(|x| x as i32));
    assert_eq!((x >> u(3i32)).lanes(), a.map(|x| (x as i32) >> 3));
    assert_eq!((-x).lanes(), a.map(|x| (x as i32).wrapping_neg()));
    assert_eq!((!x).lanes(), a.map(|x| !(x as i32)));
    assert_eq!(x.lt(u(0i32)).mask(), a.map(|x| (x as i32) < 0));
    assert_eq!(x.nz().mask(), a.map(|x| x as i32 != 0));
}
