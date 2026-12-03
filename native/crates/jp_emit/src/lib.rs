//! A join class's emit part (join class crates, step b):
//! its rows' slots to its site's sink.

use rerail_join_chunk::Chunk;
use rerail_jp_chain::{Rest, Step};
use rerail_join_site::*;

/// An emit's form: the sink its rows go to (`Out<'o>`, `Sink::take`), a site's `Emit<InOrder>` or `Emit<Collect>`.
/// A class's chain is compiled for each form its runs take, picked once a run, outside its parts.
pub trait EmitForm: 'static {
    type Out<'o>: Sink;
}

/// The program's form: its rows into an `Out`.
pub struct ToOut;

impl EmitForm for ToOut {
    type Out<'o> = Out;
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
