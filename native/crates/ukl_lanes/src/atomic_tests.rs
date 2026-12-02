//! The lanes' atomics are atomic, and no lane writes what the program does not.
//!
//! - Each running lane's atomic is its element's atomic operation (`El::rmw`) at its address, and nothing else: of
//!   every operation, at every shape of address. A plain load or store of the lanes in its place is a data race the
//!   compiler may hoist out of a loop, sink, merge, tear or reorder; whether it does depends on the code around it, so
//!   the operations an atomic makes are what is tested, by an element that records them.
//! - A lane that does not run writes nothing: its element on a read-only page, any write faults (a load, a choice
//!   and a store of all the lanes writes it).
//! - Every operation, at every shape of address, is each running lane's atomic when threads contend: no update
//!   lost, each old value one that was there.

extern crate std;

use super::*;
use core::hint::black_box;
use core::sync::atomic::AtomicU32;
#[cfg(not(target_os = "wasi"))]
use core::sync::atomic::Ordering::*;
use std::prelude::rust_2024::*;
use std::{cell::RefCell, vec};
#[cfg(not(target_os = "wasi"))]
use std::{format, thread};

const N: usize = 8;
const ALL: [Rmw; 11] = [Rmw::Add, Rmw::Sub, Rmw::And, Rmw::Or, Rmw::Xor, Rmw::Xchg, Rmw::Min, Rmw::Max, Rmw::Cas, Rmw::Load, Rmw::Store];

/// The body once for each shape of address of elements `ix` of 4 bytes from `base`: each lane's address, an address
/// of lane indexes (owned or not), and where `ix` is consecutive or of one stride, of those shapes of index.
macro_rules! each_address {
    ($base:expr, $ix:expr, |$a:ident| $body:block) => {{
        let (base, ix): (usize, [u32; N]) = ($base, $ix);
        {
            let $a = V::<usize, L, N>(core::array::from_fn(|j| base + ix[j] as usize * 4));
            $body
        }
        {
            let $a = addr::<L, 4, false, N>(base, V::<u32, L, N>(ix));
            $body
        }
        {
            let $a = addr::<L, 4, true, N>(base, V::<u32, L, N>(ix));
            $body
        }
        if ix.windows(2).all(|w| w[1] == w[0] + 1) {
            {
                let $a = addr::<Seq, 4, false, N>(base, seq(ix[0]));
                $body
            }
            {
                let $a = addr::<Seq, 4, true, N>(base, seq(ix[0]));
                $body
            }
        }
        let s = ix[1].wrapping_sub(ix[0]);
        if ix.windows(2).all(|w| w[1].wrapping_sub(w[0]) == s) {
            let $a = addr::<Lin, 4, false, N>(base, lin(ix[0], s));
            $body
        }
    }};
}

/// An operation's result at an element holding `old`: its new value.
#[cfg(not(target_os = "wasi"))]
fn apply(op: Rmw, old: u32, v: u32, w: u32) -> u32 {
    match op {
        Rmw::Add => old.wrapping_add(v),
        Rmw::Sub => old.wrapping_sub(v),
        Rmw::And => old & v,
        Rmw::Or => old | v,
        Rmw::Xor => old ^ v,
        Rmw::Xchg | Rmw::Store => v,
        Rmw::Min => old.min(v),
        Rmw::Max => old.max(v),
        Rmw::Cas => {
            if old == v {
                w
            } else {
                old
            }
        }
        Rmw::Load => old,
    }
}

#[cfg(unix)]
mod page {
    use core::ffi::c_void;
    unsafe extern "C" {
        fn mmap(addr: *mut c_void, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut c_void;
        fn mprotect(addr: *mut c_void, len: usize, prot: i32) -> i32;
        fn munmap(addr: *mut c_void, len: usize) -> i32;
        fn getpagesize() -> i32;
    }
    const READ: i32 = 1;
    const WRITE: i32 = 2;
    const PRIVATE: i32 = 2;
    #[cfg(target_os = "macos")]
    const ANON: i32 = 0x1000;
    #[cfg(not(target_os = "macos"))]
    const ANON: i32 = 0x20;

    /// A writable page, then a read-only one: a write past `edge` faults.
    pub struct Guard {
        at: *mut u8,
        page: usize,
    }
    impl Guard {
        pub fn new() -> Guard {
            // SAFETY: a new private mapping of two pages, the second made read-only.
            unsafe {
                let page = getpagesize() as usize;
                let at = mmap(core::ptr::null_mut(), 2 * page, READ | WRITE, PRIVATE | ANON, -1, 0);
                assert!(at as isize != -1, "mmap");
                assert_eq!(mprotect(at.cast::<u8>().add(page).cast(), page, READ), 0, "mprotect");
                Guard { at: at.cast(), page }
            }
        }
        /// The read-only page's first byte.
        pub fn edge(&self) -> usize {
            self.at as usize + self.page
        }
        /// The writable page's last `n` words, zeroed.
        pub fn clear(&self, n: usize) {
            for i in 0..n {
                // SAFETY: the writable page's.
                unsafe { ((self.edge() - 4 * (i + 1)) as *mut u32).write_volatile(0) };
            }
        }
        pub fn word(&self, at: usize) -> u32 {
            // SAFETY: a word of the mapping.
            unsafe { (at as *const u32).read_volatile() }
        }
    }
    impl Drop for Guard {
        fn drop(&mut self) {
            // SAFETY: the mapping `new` made.
            unsafe { munmap(self.at.cast(), 2 * self.page) };
        }
    }
}

/// No lane that does not run writes: lanes 0 to 3 run, their elements the writable page's last four; lanes 4 to 7 do
/// not, their elements the read-only page's first four (where a write faults). Of every operation, at every shape of
/// address, and of a plain store; and a lane's own element's load (`OWN`) may read the lanes that do not run.
#[cfg(unix)]
#[test]
fn no_lane_that_does_not_run_writes() {
    let g = page::Guard::new();
    let base = g.edge() - 16;
    // Masks the compiler does not know, as a kernel's: a known lane that does not run could fold its write away.
    let k = cond::<L, N>(black_box([true, true, true, true, false, false, false, false]));
    let x = V::<u32, L, N>([5, 6, 7, 8, 9, 10, 11, 12]);
    let w = V::<u32, L, N>([50, 60, 70, 80, 90, 100, 110, 120]);
    let at = |j: usize| base + 4 * j;
    for op in ALL {
        each_address!(base, core::array::from_fn(|j| j as u32), |a| {
            g.clear(4);
            // SAFETY: the running lanes' elements, of the writable page, accessed only here.
            let old = unsafe { atomic::<u32, L, _, L, L, N>(k, op, a, x, w) }.lanes();
            for (j, &old) in old.iter().enumerate().take(4) {
                // Its old value (a store's, the value it stores).
                assert_eq!(old, if op == Rmw::Store { x.lanes()[j] } else { 0 }, "{op:?}: lane {j}'s old value");
                assert_eq!(g.word(at(j)), apply(op, 0, x.lanes()[j], w.lanes()[j]), "{op:?}: lane {j}'s element");
            }
        });
        // Lanes that alternate, the ones that do not run on the read-only page.
        let ix: [u32; N] = core::array::from_fn(|j| if j % 2 == 0 { (j / 2) as u32 } else { 4 + j as u32 });
        let k2 = cond::<L, N>(black_box(core::array::from_fn(|j| j % 2 == 0)));
        each_address!(base, ix, |a| {
            g.clear(4);
            // SAFETY: as above.
            unsafe { atomic::<u32, L, _, L, L, N>(k2, op, a, x, w) };
            for j in (0..N).step_by(2) {
                assert_eq!(g.word(at(j / 2)), apply(op, 0, x.lanes()[j], w.lanes()[j]), "{op:?}: lane {j}'s element");
            }
        });
        // One address, on the read-only page, and no lane running.
        // SAFETY: no lane runs.
        unsafe { atomic::<u32, L, _, L, L, N>(cond::<L, N>([false; N]), op, u(g.edge()), x, w) };
    }
    each_address!(base, core::array::from_fn(|j| j as u32), |a| {
        g.clear(4);
        // SAFETY: the running lanes' elements, of the writable page; the others readable.
        unsafe {
            store(k, a, x);
            assert_eq!(load::<u32, L, _, N>(k, a).lanes(), [5, 6, 7, 8, 0, 0, 0, 0]);
        }
    });
    // SAFETY: no lane runs.
    unsafe { store(cond::<L, N>([false; N]), u(g.edge()), x) };
}

/// A structure's copy and clear (`copy`, `zero`) write each running lane's bytes and none of a lane that does not run:
/// those lanes' destinations are on the read-only page.
#[cfg(unix)]
#[test]
fn copies_and_clears_write_no_lane_that_does_not_run() {
    let g = page::Guard::new();
    let base = g.edge() - 16;
    let k = cond::<L, N>(black_box([true, true, true, true, false, false, false, false]));
    let to = V::<usize, L, N>(core::array::from_fn(|j| if j < 4 { base + 4 * j } else { g.edge() + 4 * (j - 4) }));
    let src: [u32; N] = core::array::from_fn(|j| 100 + j as u32);
    let from = V::<usize, L, N>(core::array::from_fn(|j| src.as_ptr() as usize + 4 * j));
    g.clear(4);
    // SAFETY: the running lanes' destinations are the writable page's, their sources `src`'s.
    unsafe { copy::<4, L, L, L, N>(k, to, from) };
    for j in 0..4 {
        assert_eq!(g.word(base + 4 * j), 100 + j as u32, "lane {j}'s copy");
    }
    // SAFETY: as above.
    unsafe { zero::<4, L, L, N>(k, to) };
    for j in 0..4 {
        assert_eq!(g.word(base + 4 * j), 0, "lane {j}'s clear");
    }
    // One address on the read-only page, no lane running.
    // SAFETY: no lane runs.
    unsafe {
        copy::<4, L, U, U, N>(cond::<L, N>([false; N]), u(g.edge()), u(src.as_ptr() as usize));
        zero::<4, L, U, N>(cond::<L, N>([false; N]), u(g.edge()));
    }
}

/// Threads' operations on shared elements through `a`, each running lane's value `val(thread, round, lane)`: each
/// running lane's (element, value, old value).
#[cfg(not(target_os = "wasi"))]
fn contend<A: Shape>(a: V<usize, A, N>, cell: [usize; N], k: [bool; N], op: Rmw, val: impl Fn(usize, usize, usize) -> u32 + Sync) -> Vec<(usize, u32, u32)>
where
    V<usize, A, N>: Copy + Send + Sync,
{
    const THREADS: usize = 4;
    const ROUNDS: usize = 3001;
    let val = &val;
    thread::scope(|s| {
        let hs: Vec<_> = (0..THREADS)
            .map(|t| {
                s.spawn(move || {
                    let mut out = Vec::new();
                    for r in 0..ROUNDS {
                        let x: [u32; N] = core::array::from_fn(|j| val(t, r, j));
                        // SAFETY: the test's elements, accessed only atomically.
                        let old = unsafe { atomic::<u32, L, A, L, U, N>(cond::<L, N>(black_box(k)), op, a, V(x), u(0)) }.lanes();
                        out.extend((0..N).filter(|&j| k[j]).map(|j| (cell[j], x[j], old[j])));
                    }
                    out
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    })
}

/// Of each element, from `init` and the operations `rec` made on it, its final value `fin`: what each operation
/// says of an atomic one.
#[cfg(not(target_os = "wasi"))]
fn check(op: Rmw, init: u32, rec: &[(u32, u32)], fin: u32, what: &str) {
    let mut olds: Vec<u32> = rec.iter().map(|r| r.1).collect();
    olds.sort_unstable();
    let n = rec.len() as u32;
    match op {
        // Values of 1: the old values each count once.
        Rmw::Add => {
            assert_eq!(olds, (init..init + n).collect::<Vec<_>>(), "{what}: adds' old values");
            assert_eq!(fin, init + n, "{what}: the sum");
        }
        Rmw::Sub => {
            assert_eq!(olds, (init - n + 1..=init).collect::<Vec<_>>(), "{what}: subtracts' old values");
            assert_eq!(fin, init - n, "{what}: the difference");
        }
        Rmw::Xor => assert_eq!(fin, rec.iter().fold(init, |a, r| a ^ r.0), "{what}: the values' xor"),
        Rmw::Or | Rmw::And | Rmw::Min | Rmw::Max => {
            assert_eq!(fin, rec.iter().fold(init, |a, r| apply(op, a, r.0, 0)), "{what}: the values combined");
            assert!(rec.iter().all(|r| apply(op, r.1, fin, 0) == fin), "{what}: an old value past the final one");
        }
        // Each value once: the old values and the final one are the first and the values.
        Rmw::Xchg => {
            let mut had: Vec<u32> = olds.into_iter().chain([fin]).collect();
            let mut put: Vec<u32> = rec.iter().map(|r| r.0).chain([init]).collect();
            had.sort_unstable();
            put.sort_unstable();
            assert_eq!(had, put, "{what}: a value lost or seen twice");
        }
        _ => unreachable!(),
    }
}

/// Every operation that changes an element, at every shape of address (and at one address, whose lanes are one
/// atomic), with threads contending and some lanes not running, is each running lane's atomic: exact.
#[cfg(not(target_os = "wasi"))] // threads; wasip1 has none
#[test]
fn every_operation_is_atomic_when_threads_contend() {
    let k = [true, true, false, true, true, true, false, true];
    for op in [Rmw::Add, Rmw::Sub, Rmw::And, Rmw::Or, Rmw::Xor, Rmw::Xchg, Rmw::Min, Rmw::Max] {
        let init = match op {
            Rmw::Sub => 1 << 30,
            Rmw::And | Rmw::Min => u32::MAX,
            _ => 0,
        };
        let val = move |t: usize, r: usize, j: usize| match op {
            Rmw::Add | Rmw::Sub => 1,
            Rmw::Or | Rmw::Xor => 1 << ((t * N + j + r) % 32),
            Rmw::And => !(1 << ((t * N + j + r) % 32)),
            Rmw::Xchg => ((t << 24) | (r << 4) | j) as u32 + 1,
            _ => ((t * 7919 + r * 104729 + j * 31) % 1000003) as u32 + 1,
        };
        let cells: Vec<AtomicU32> = (0..N).map(|_| AtomicU32::new(init)).collect();
        let base = cells.as_ptr() as usize;
        let run = |a_name: &str, rec: Vec<(usize, u32, u32)>| {
            for (c, cell) in cells.iter().enumerate() {
                let mine: Vec<(u32, u32)> = rec.iter().filter(|r| r.0 == c).map(|r| (r.1, r.2)).collect();
                check(op, init, &mine, cell.swap(init, Relaxed), &format!("{op:?} at {a_name}, element {c}"));
            }
        };
        // Elements shared by lanes, and consecutive ones (shared by the threads).
        for ix in [[0u32, 1, 0, 1, 2, 3, 2, 3], core::array::from_fn(|j| j as u32), core::array::from_fn(|j| 2 * j as u32 % 8)] {
            let cell: [usize; N] = core::array::from_fn(|j| ix[j] as usize);
            each_address!(base, ix, |a| {
                run(core::any::type_name_of_val(&a), contend(a, cell, k, op, val));
            });
        }
        run("one address", contend(u(base + 4), [1; N], k, op, val));
    }
}

/// A compare-exchange's increment, retried by each lane until it holds, counts every lane's: at every shape of
/// address, lanes sharing elements and threads contending.
#[cfg(not(target_os = "wasi"))] // threads; wasip1 has none
#[test]
fn compare_exchange_increments_count_every_lane() {
    const THREADS: usize = 4;
    const ROUNDS: usize = 2000;
    let ix: [u32; N] = [0, 1, 0, 1, 2, 3, 2, 3];
    let cells: Vec<AtomicU32> = (0..N).map(|_| AtomicU32::new(0)).collect();
    let base = cells.as_ptr() as usize;
    each_address!(base, ix, |a| {
        thread::scope(|s| {
            for _ in 0..THREADS {
                s.spawn(move || {
                    for _ in 0..ROUNDS {
                        let mut todo = [true; N];
                        while todo.iter().any(|&t| t) {
                            // SAFETY: the test's elements, accessed only atomically.
                            unsafe {
                                let old = atomic::<u32, L, _, U, U, N>(cond::<L, N>(todo), Rmw::Load, a, u(0), u(0));
                                let new = old + u(1u32);
                                let got = atomic::<u32, L, _, L, L, N>(cond::<L, N>(todo), Rmw::Cas, a, old, new).lanes();
                                for j in 0..N {
                                    todo[j] &= got[j] != old.lanes()[j];
                                }
                            }
                        }
                    }
                });
            }
        });
        for (c, cell) in cells.iter().take(4).enumerate() {
            assert_eq!(cell.swap(0, Relaxed), (THREADS * ROUNDS * 2) as u32, "{}: element {c}'s count", core::any::type_name_of_val(&a));
        }
    });
}

/// A `u32` whose atomic operations are recorded, this thread's, in order: (address, operation).
#[derive(Clone, Copy, Default, PartialEq, PartialOrd, Debug)]
#[repr(transparent)]
struct Seen(u32);

std::thread_local! {
    static OPS: RefCell<Vec<(usize, Rmw)>> = const { RefCell::new(Vec::new()) };
}

macro_rules! seen_ops {
    ($($f:ident)*) => {$(
        fn $f(self, o: Self) -> Self {
            Seen(El::$f(self.0, o.0))
        }
    )*};
}
impl El for Seen {
    const BITS: u32 = 32;
    const SIGNED: bool = false;
    // Its operations are its `u32`'s.
    type Int = u32;
    seen_ops! { add sub mul div rem shl shr and or xor lmin lmax mul_hi }
    fn neg(self) -> Self {
        Seen(El::neg(self.0))
    }
    fn not(self) -> Self {
        Seen(El::not(self.0))
    }
    fn ones(self) -> Self {
        Seen(El::ones(self.0))
    }
    fn clz(self) -> Self {
        Seen(El::clz(self.0))
    }
    fn to_i128(self) -> i128 {
        self.0 as i128
    }
    fn from_i128(x: i128) -> Self {
        Seen(x as u32)
    }
    fn to_bits(self) -> u64 {
        self.0 as u64
    }
    fn from_bits(x: u64) -> Self {
        Seen(x as u32)
    }
    unsafe fn rmw(p: *mut Self, op: Rmw, v: Self, w: Self) -> Self {
        OPS.with(|o| o.borrow_mut().push((p as usize, op)));
        // SAFETY: the caller's.
        Seen(unsafe { u32::rmw(p.cast(), op, v.0, w.0) })
    }
}

/// Each running lane's atomic is its element's atomic operation at its address, in lane order, and a lane that does
/// not run makes none on the program's memory: of every operation, at every shape of address, with every lane running, some, and none. At
/// one address, an operation the lanes combine (an add, subtract, `and`, `or`, least or largest) is one operation.
#[test]
fn each_running_lanes_atomic_is_its_elements_atomic_at_its_address() {
    let cells: Vec<AtomicU32> = (0..2 * N).map(|_| AtomicU32::new(0)).collect();
    let base = cells.as_ptr() as usize;
    let x = V::<Seen, L, N>(core::array::from_fn(|j| Seen(j as u32 + 1)));
    let some = [true, false, true, true, false, true, false, true];
    for op in ALL {
        for run in [[true; N], some, [false; N]] {
            // The operations made on the program's memory (`cells`: a lane that does not run may make its own on an
            // element of its call's own), the mask unknown to the compiler (as a kernel's).
            let made = |f: &dyn Fn(C<L, N>)| {
                OPS.with(|o| o.borrow_mut().clear());
                f(cond::<L, N>(black_box(run)));
                let program = base..base + 4 * cells.len();
                OPS.with(|o| o.borrow().iter().copied().filter(|(at, _)| program.contains(at)).collect::<Vec<_>>())
            };
            for ix in [core::array::from_fn(|j| j as u32), [3, 0, 3, 9, 1, 2, 15, 4]] {
                each_address!(base, ix, |a| {
                    // SAFETY: `cells`' elements, accessed only atomically.
                    let got = made(&|k| unsafe {
                        atomic::<Seen, L, _, L, L, N>(k, op, a, x, x);
                    });
                    let want: Vec<(usize, Rmw)> = (0..N).filter(|&j| run[j]).map(|j| (base + 4 * ix[j] as usize, op)).collect();
                    assert_eq!(got, want, "{op:?} at {}, lanes {run:?}", core::any::type_name_of_val(&a));
                });
            }
            let one = base + 4;
            // SAFETY: as above.
            let got = made(&|k| unsafe {
                atomic::<Seen, L, U, L, L, N>(k, op, u(one), x, x);
            });
            let combined = matches!(op, Rmw::Add | Rmw::Sub | Rmw::And | Rmw::Or | Rmw::Min | Rmw::Max);
            let lanes = run.iter().filter(|&&r| r).count();
            let want = vec![(one, op); if lanes == 0 { 0 } else if combined { 1 } else { lanes }];
            assert_eq!(got, want, "{op:?} at one address, lanes {run:?}");
        }
    }
}
