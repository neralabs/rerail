//! A join class's emit part (join class crates, step b):
//! its rows' slots to its site's sink.

use rerail_join_chunk::Chunk;
use rerail_jp_chain::{Rest, Step};
use rerail_join_site::*;

/// An emit's form: the sink its rows go to (`Out<'o>`, `Sink::take`), a site's `Emit<InOrder>` or `Emit<Collect>`.
/// A class's chain is compiled for each form its runs take, picked once a run, outside its parts.
pub trait EmitForm: sealed::Sealed + 'static {
    type Out<'o>: Sink;
}

/// The emit forms' seal: this crate's alone, each into a sink of `join_site`'s (plain data its maker reads after the
/// run); no maker's sink is called from a class.
mod sealed {
    pub trait Sealed {}
    impl Sealed for super::ToOut {}
    impl Sealed for super::Collecting {}
    impl Sealed for super::ToHead {}
}

/// Its rows into an `Out` (the head's rows, column by column), which its maker takes after the run.
pub struct ToOut;

impl EmitForm for ToOut {
    type Out<'o> = Out;
}

/// Its rows written into the head's lot, kept distinct as they come (`HeadOut`): `Emit<Planned>`, `Emit<Led<M>>`,
/// `Emit<WriterSorted>`, each run recorded by its maker.
pub struct ToHead;

impl EmitForm for ToHead {
    type Out<'o> = HeadOut<'o>;
}

/// Its rows collected (`Collect`): a lab replay's, a check's.
pub struct Collecting;

impl EmitForm for Collecting {
    type Out<'o> = Collect;
}

/// A class's rows: its live rows' slots `slots`, in order, taken by its form's sink (`EmitForm::Out`).
pub struct Emit<F: EmitForm = ToOut>(core::marker::PhantomData<F>);
pub struct EmitSetup<'o, F: EmitForm = ToOut> {
    pub slots: Vec<usize>,
    pub out: &'o F::Out<'o>,
}

impl<const S: usize, F: EmitForm> Step<S> for Emit<F> {
    type Setup<'a> = EmitSetup<'a, F>;
    fn run<N: Rest<S>>(s: &EmitSetup<'_, F>, c: &mut Chunk<S>, _next: &mut N) {
        s.out.take(&s.slots, c);
    }
}
