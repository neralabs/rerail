//! A join class's chain (join class crates, step b): its source and steps as types, `Then<Step, Rest>` to `Done`,
//! one loop monomorphized for the chain (`drive`, `run_chain!`), each step's rows counted and its time charged to its
//! place on the run's clock. No part reaches the next through `dyn`.

use rerail_join_chunk::Chunk;

/// The rest of a class's chain after a part, a chunk at a time: a type (`Then`'s nesting, `run_chain!`'s), so each
/// part's code is compiled for its class with the parts after it known, a class's whole chain one loop.
pub trait Rest<const S: usize> {
    /// A chunk's live rows, through the rest of the chain.
    fn take(&mut self, c: &mut Chunk<S>);
    /// The source done: each part's end (what it holds back) through the parts after it, in the chain's order.
    fn ends(&mut self);
}

/// The chain's end past its last part (`Emit`'s next): takes nothing.
pub struct Done;

impl<const S: usize> Rest<S> for Done {
    #[inline(always)]
    fn take(&mut self, _c: &mut Chunk<S>) {}
    #[inline(always)]
    fn ends(&mut self) {}
}

/// Step `T` (setup `s`, at place `at` of the chain: its counts' index, its clock's `at + 1`) before the rest of the
/// chain `next`: the rows it takes counted, its own time charged to its place on `clock`.
pub struct Then<'s, 'a, 'k, T: Step<S>, N: Rest<S>, K: Clock, const S: usize> {
    pub s: &'s T::Setup<'a>,
    pub next: N,
    pub at: usize,
    pub counts: &'k [core::cell::Cell<u64>; STEPS_MOST],
    pub clock: &'k K,
}

impl<T: Step<S>, N: Rest<S>, K: Clock, const S: usize> Rest<S> for Then<'_, '_, '_, T, N, K, S> {
    #[inline(always)]
    fn take(&mut self, c: &mut Chunk<S>) {
        let n = &self.counts[self.at];
        n.set(n.get() + c.live_count() as u64);
        let was = self.clock.to(self.at + 1);
        T::run(self.s, c, &mut self.next);
        self.clock.to(was);
    }
    #[inline(always)]
    fn ends(&mut self) {
        let was = self.clock.to(self.at + 1);
        T::end(self.s, &mut self.next);
        self.clock.to(was);
        self.next.ends();
    }
}

/// What makes a class's chunks: its first step.
pub trait Source<const S: usize> {
    type Setup<'a>;
    /// Each chunk it makes, given to `next`.
    fn each<N: Rest<S>>(s: &Self::Setup<'_>, c: &mut Chunk<S>, next: &mut N);
}

/// A step over a chunk: what it makes from the chunk's live rows given to `next` (the chunk itself, for a test).
pub trait Step<const S: usize> {
    type Setup<'a>;
    fn run<N: Rest<S>>(s: &Self::Setup<'_>, c: &mut Chunk<S>, next: &mut N);
    /// Its source done: what it holds back given to `next` (a probe's chunk of matches not yet full).
    #[inline(always)]
    fn end<N: Rest<S>>(_s: &Self::Setup<'_>, _next: &mut N) {}
}

/// A class: a source and its steps, run over each chunk in turn.
pub struct Join<T>(core::marker::PhantomData<T>);

/// Where a class's time goes, step by step (a site's step clock: setfix's `StepClock`): `to` enters place `at` (the
/// source 0, part `k` after it `k`, the sink last) and gives back the place it left. `()` keeps none, and its calls
/// are no code.
pub trait Clock {
    fn to(&self, at: usize) -> usize;
}

impl Clock for () {
    #[inline(always)]
    fn to(&self, _at: usize) -> usize {
        0
    }
}

macro_rules! join {
    ($src:ident $(, $step:ident)*) => {
        #[allow(non_snake_case)]
        impl<$src, $($step),*> Join<($src, $($step,)*)> {
            /// The class's work over `S` slots: every chunk of its source through its steps, in one loop.
            pub fn run<const S: usize>($src: &<$src as Source<S>>::Setup<'_>, $($step: &<$step as Step<S>>::Setup<'_>),*)
            where
                $src: Source<S>,
                $($step: Step<S>,)*
            {
                let counts: [core::cell::Cell<u64>; STEPS_MOST] = Default::default();
                Self::run_counted::<S>(&counts, $src, $($step),*)
            }

            /// `run`, the live rows each step takes added to `counts` (its first step's at 0): the rows out of the part
            /// before it, as the program's stage counts them.
            pub fn run_counted<const S: usize>(counts: &[core::cell::Cell<u64>; STEPS_MOST], $src: &<$src as Source<S>>::Setup<'_>, $($step: &<$step as Step<S>>::Setup<'_>),*)
            where
                $src: Source<S>,
                $($step: Step<S>,)*
            {
                Self::run_clocked::<S, ()>(counts, &(), $src, $($step),*)
            }

            /// `run_counted`, each part's own time charged to its place on `clock` (`Clock`): the time in a part
            /// less the time in the parts it hands its rows to.
            pub fn run_clocked<const S: usize, Clk: Clock>(counts: &[core::cell::Cell<u64>; STEPS_MOST], clock: &Clk, $src: &<$src as Source<S>>::Setup<'_>, $($step: &<$step as Step<S>>::Setup<'_>),*)
            where
                $src: Source<S>,
                $($step: Step<S>,)*
            {
                let chain = join!(@then counts, clock, 0usize; $($step),*);
                drive::<$src, _, Clk, S>(counts, clock, $src, chain);
            }
        }
    };
    (@then $n:ident, $k:ident, $at:expr; ) => { Done };
    (@then $n:ident, $k:ident, $at:expr; $first:ident $(, $rest:ident)*) => {
        Then::<$first, _, Clk, S> { s: $first, at: $at, counts: $n, clock: $k, next: join!(@then $n, $k, $at + 1; $($rest),*) }
    };
}

/// A class's chain run (`Join::run_clocked`'s work, over `S` slots): every chunk of source `Src` (its setup `src`)
/// through `chain` (`Then`'s nesting of its steps), then each step's end through the steps after it. The source's time
/// is charged to place 0 of `clock`. Compiled for each class: its steps' code with the steps after them known.
#[inline(always)]
pub fn drive<Src: Source<S>, N: Rest<S>, K: Clock, const S: usize>(_counts: &[core::cell::Cell<u64>; STEPS_MOST], clock: &K, src: &Src::Setup<'_>, mut chain: N) {
    let mut c = spare_chunk::<S>();
    let was = clock.to(0);
    Src::each(src, &mut c, &mut chain);
    chain.ends();
    clock.to(was);
    keep_chunk(c);
}

std::thread_local! {
    /// A drive's chunk kept for the thread's next (`spare_chunk`), its size's: a chunk of `SLOTS` slots is 128 KB, past
    /// the allocator's thread cache, and a class run a binding at a time (`Drive::Each`) took and freed one a binding,
    /// half of annotation_reachable's class runs' time.
    static SPARE: Spare = const { Spare(core::cell::Cell::new(None)) };
}

/// The thread's spare chunk (`SPARE`), freed as the thread ends.
struct Spare(core::cell::Cell<Option<(core::ptr::NonNull<u8>, core::alloc::Layout)>>);

impl Drop for Spare {
    fn drop(&mut self) {
        if let Some(old) = self.0.take() {
            free_spare(old);
        }
    }
}

/// The thread's spare chunk where it has one of `Chunk<S>`'s size (a drive within a drive's part finds none taken), else
/// a new one. Its rows are as `Chunk::boxed`'s: none read before written.
fn spare_chunk<const S: usize>() -> Box<Chunk<S>> {
    let want = core::alloc::Layout::new::<Chunk<S>>();
    match SPARE.with(|s| s.0.take()) {
        // SAFETY: a chunk `keep_chunk` let go of, of this layout: the box's own allocation, every field plain integers.
        Some((p, l)) if l == want => unsafe { Box::from_raw(p.as_ptr().cast::<Chunk<S>>()) },
        Some(other) => {
            free_spare(other);
            Chunk::<S>::boxed()
        }
        None => Chunk::<S>::boxed(),
    }
}

/// Keeps `c` as the thread's spare (`spare_chunk`), freeing the one it held.
fn keep_chunk<const S: usize>(c: Box<Chunk<S>>) {
    let p = core::ptr::NonNull::new(Box::into_raw(c).cast::<u8>()).expect("a box's pointer");
    if let Some(old) = SPARE.with(|s| s.0.replace(Some((p, core::alloc::Layout::new::<Chunk<S>>())))) {
        free_spare(old);
    }
}

fn free_spare((p, l): (core::ptr::NonNull<u8>, core::alloc::Layout)) {
    // SAFETY: a chunk's box's allocation, of layout `l` (`keep_chunk`), no longer referenced.
    unsafe { std::alloc::dealloc(p.as_ptr(), l) }
}

/// A class's chain over `SLOTS` slots: `counts` and `clock`, then each part's type and setup, the source's first and
/// the emit's last; one loop, monomorphized for the chain (`drive` over its `Then` type).
#[macro_export]
macro_rules! run_chain {
    ($counts:expr, $clock:expr; ($st:ty, $s:expr) $(, ($t:ty, $v:expr))*) => {{
        let (counts, clock) = ($counts, $clock);
        let chain = $crate::run_chain!(@then counts, clock, 0usize; $(($t, $v)),*);
        $crate::drive::<$st, _, _, SLOTS>(counts, clock, $s, chain);
    }};
    (@then $n:ident, $k:ident, $at:expr; ) => { $crate::Done };
    (@then $n:ident, $k:ident, $at:expr; ($t:ty, $v:expr) $(, ($rt:ty, $rv:expr))*) => {
        $crate::Then::<$t, _, _, SLOTS> { s: $v, at: $at, counts: $n, clock: $k, next: $crate::run_chain!(@then $n, $k, $at + 1; $(($rt, $rv)),*) }
    };
}

/// The most steps a class has (`Join::run_counted`'s counts): a rule's chain of 25 steps and more is a class's too.
pub const STEPS_MOST: usize = 32;

join!(A, B);
join!(A, B, C);
join!(A, B, C, D);
join!(A, B, C, D, E);
join!(A, B, C, D, E, F);
join!(A, B, C, D, E, F, G);
join!(A, B, C, D, E, F, G, H);
join!(A, B, C, D, E, F, G, H, I);
join!(A, B, C, D, E, F, G, H, I, J);
join!(A, B, C, D, E, F, G, H, I, J, K);
join!(A, B, C, D, E, F, G, H, I, J, K, L);
join!(A, B, C, D, E, F, G, H, I, J, K, L, M);
join!(A, B, C, D, E, F, G, H, I, J, K, L, M, N);
join!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O);
join!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P);
