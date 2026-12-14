//! A job carries its maker's run to the thread that runs it (decision 0442, Q300), on rayon's public API.
//!
//! A parallel loop splits its items by rayon's `join`, and a piece another pool thread steals runs there with nothing
//! of its caller's: no run, no bindings, no work account. Two runs' loops can share one pool (a corpus run's phase 0
//! beside its main program), so a stolen piece cannot read the run from its pool either.
//!
//! - **A loop** carries it by [`CarriedExt::carried`], an adaptor of rayon's plumbing (`rayon::iter::plumbing`, the
//!   API rayon gives adaptors of its own): the run is taken where the loop is made, and entered on whichever thread
//!   runs a piece of it. In a piece's folder before any of the chain's closures runs on it (a fold's identity
//!   included, made after it), and in each reduction of two pieces' results. Where an adaptor below asks for a
//!   producer instead (`zip`, `enumerate`), the piece's producer enters it as it folds or iterates its items.
//! - **A job** carries it by the machine's entry points (`cores_spawn`, `cores_spawn_fifo`, `cores_scope`'s
//!   [`CoresScope::spawn`], `cores_join`, `on_cores`), which wrap the closure they are given ([`Carry::wrap`]).
//!
//! `scripts/check/check_machine_pool.py` refuses a parallel loop in the engine's source whose statement has no
//! `.carried()`, and a rayon call that starts work outside the entry points.

use rayon::iter::plumbing::{Consumer, Folder, Producer, ProducerCallback, Reducer, UnindexedConsumer};
use rayon::iter::{IndexedParallelIterator, ParallelIterator};
use std::sync::Arc;

/// What a job takes from the thread that makes it: the run under way and its context (`job_run`), and the work
/// account open there. Nothing where the thread holds neither (`carry`).
#[derive(Clone, Default)]
pub struct Carry(Option<Arc<super::Carried>>);

impl Carry {
    /// What a job made on this thread now carries.
    pub fn here() -> Carry {
        Carry(super::carry().map(Arc::new))
    }

    /// Enters it on this thread until the guard drops: nothing where the thread holds that run already but its
    /// maker's word (`enter_carried`).
    pub fn enter(&self) -> Option<Box<dyn std::any::Any>> {
        self.0.as_ref().map(|c| super::enter_carried(c))
    }

    /// `f`, run in what this carries, on whichever thread runs it.
    pub fn wrap<R>(self, f: impl FnOnce() -> R) -> impl FnOnce() -> R {
        move || {
            let _in = self.enter();
            f()
        }
    }
}

/// `.carried()` on every parallel iterator: its pieces run in the run of the thread that made the loop.
pub trait CarriedExt: ParallelIterator {
    /// The loop, each piece of it in this thread's run, on whichever thread runs it (the module's note).
    fn carried(self) -> Carried<Self> {
        Carried { base: self, carry: Carry::here() }
    }
}

impl<I: ParallelIterator> CarriedExt for I {}

/// A parallel iterator whose pieces run in the run it was made in ([`CarriedExt::carried`]).
pub struct Carried<I> {
    base: I,
    carry: Carry,
}

impl<I: ParallelIterator> ParallelIterator for Carried<I> {
    type Item = I::Item;

    fn drive_unindexed<C: UnindexedConsumer<Self::Item>>(self, consumer: C) -> C::Result {
        self.base.drive_unindexed(CarriedConsumer { base: consumer, carry: self.carry })
    }

    fn opt_len(&self) -> Option<usize> {
        self.base.opt_len()
    }
}

impl<I: IndexedParallelIterator> IndexedParallelIterator for Carried<I> {
    fn drive<C: Consumer<Self::Item>>(self, consumer: C) -> C::Result {
        self.base.drive(CarriedConsumer { base: consumer, carry: self.carry })
    }

    fn len(&self) -> usize {
        self.base.len()
    }

    fn with_producer<CB: ProducerCallback<Self::Item>>(self, callback: CB) -> CB::Output {
        return self.base.with_producer(Callback { callback, carry: self.carry });

        struct Callback<CB> {
            callback: CB,
            carry: Carry,
        }

        impl<T, CB: ProducerCallback<T>> ProducerCallback<T> for Callback<CB> {
            type Output = CB::Output;

            fn callback<P: Producer<Item = T>>(self, base: P) -> CB::Output {
                self.callback.callback(CarriedProducer { base, carry: self.carry })
            }
        }
    }
}

/// A consumer whose folders and reductions run in the carried run.
struct CarriedConsumer<C> {
    base: C,
    carry: Carry,
}

impl<T, C: Consumer<T>> Consumer<T> for CarriedConsumer<C> {
    type Folder = CarriedFolder<C::Folder>;
    type Reducer = CarriedReducer<C::Reducer>;
    type Result = C::Result;

    fn split_at(self, index: usize) -> (Self, Self, Self::Reducer) {
        let (left, right, reducer) = self.base.split_at(index);
        let carry = self.carry;
        (CarriedConsumer { base: left, carry: carry.clone() }, CarriedConsumer { base: right, carry: carry.clone() }, CarriedReducer { base: reducer, carry })
    }

    fn into_folder(self) -> Self::Folder {
        // Entered first: the folder below is made in the run (a fold's identity), and runs every item in it.
        let guard = self.carry.enter();
        CarriedFolder { base: self.base.into_folder(), guard }
    }

    fn full(&self) -> bool {
        self.base.full()
    }
}

impl<T, C: UnindexedConsumer<T>> UnindexedConsumer<T> for CarriedConsumer<C> {
    fn split_off_left(&self) -> Self {
        CarriedConsumer { base: self.base.split_off_left(), carry: self.carry.clone() }
    }

    fn to_reducer(&self) -> Self::Reducer {
        CarriedReducer { base: self.base.to_reducer(), carry: self.carry.clone() }
    }
}

/// A piece's folder, the carried run entered for as long as it folds: dropped before it (fields drop in their order).
struct CarriedFolder<F> {
    base: F,
    guard: Option<Box<dyn std::any::Any>>,
}

impl<T, F: Folder<T>> Folder<T> for CarriedFolder<F> {
    type Result = F::Result;

    fn consume(self, item: T) -> Self {
        let CarriedFolder { base, guard } = self;
        CarriedFolder { base: base.consume(item), guard }
    }

    fn consume_iter<I: IntoIterator<Item = T>>(self, iter: I) -> Self {
        let CarriedFolder { base, guard } = self;
        CarriedFolder { base: base.consume_iter(iter), guard }
    }

    fn complete(self) -> F::Result {
        let CarriedFolder { base, guard } = self;
        let r = base.complete();
        drop(guard);
        r
    }

    fn full(&self) -> bool {
        self.base.full()
    }
}

/// The reduction of two pieces' results, in the carried run.
struct CarriedReducer<R> {
    base: R,
    carry: Carry,
}

impl<T, R: Reducer<T>> Reducer<T> for CarriedReducer<R> {
    fn reduce(self, left: T, right: T) -> T {
        let _in = self.carry.enter();
        self.base.reduce(left, right)
    }
}

/// A piece's producer, for an adaptor below that asks for one: the carried run entered as it folds its items, or
/// for as long as its iterator lives.
struct CarriedProducer<P> {
    base: P,
    carry: Carry,
}

impl<P: Producer> Producer for CarriedProducer<P> {
    type Item = P::Item;
    type IntoIter = CarriedIter<P::IntoIter>;

    fn into_iter(self) -> Self::IntoIter {
        let guard = self.carry.enter();
        CarriedIter { base: self.base.into_iter(), _guard: guard }
    }

    fn min_len(&self) -> usize {
        self.base.min_len()
    }

    fn max_len(&self) -> usize {
        self.base.max_len()
    }

    fn split_at(self, index: usize) -> (Self, Self) {
        let (left, right) = self.base.split_at(index);
        (CarriedProducer { base: left, carry: self.carry.clone() }, CarriedProducer { base: right, carry: self.carry })
    }

    fn fold_with<F: Folder<Self::Item>>(self, folder: F) -> F {
        let _in = self.carry.enter();
        self.base.fold_with(folder)
    }
}

/// A piece's items, iterated in the carried run: dropped before it (fields drop in their order).
struct CarriedIter<I> {
    base: I,
    _guard: Option<Box<dyn std::any::Any>>,
}

impl<I: Iterator> Iterator for CarriedIter<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        self.base.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.base.size_hint()
    }
}

impl<I: DoubleEndedIterator> DoubleEndedIterator for CarriedIter<I> {
    fn next_back(&mut self) -> Option<I::Item> {
        self.base.next_back()
    }
}

impl<I: ExactSizeIterator> ExactSizeIterator for CarriedIter<I> {}
