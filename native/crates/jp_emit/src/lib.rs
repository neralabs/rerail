//! A join class's emit part (join class crates, step b):
//! its rows' slots to its site's sink.

use rerail_join_chunk::Chunk;
use rerail_jp_chain::{Rest, Step};
use rerail_join_site::*;

/// A class's rows: its live rows' slots `slots`, in order, taken by its site's sink (`Sink::take`).
pub struct Emit<D: Site = Program>(core::marker::PhantomData<D>);
pub struct EmitSetup<'o, D: Site = Program> {
    pub slots: Vec<usize>,
    pub out: &'o D::Sink<'o>,
}

impl<const S: usize, D: Site> Step<S> for Emit<D> {
    type Setup<'a> = EmitSetup<'a, D>;
    #[inline(never)]
    fn run<N: Rest<S>>(s: &EmitSetup<'_, D>, c: &mut Chunk<S>, _next: &mut N) {
        s.out.take(&s.slots, c);
    }
}
