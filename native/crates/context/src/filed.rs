//! A run's records that its planning reads, filed in its chunks' order (decision 0742; Q88's kept plans, Q314's joins
//! memo and choices are filed so already).
//!
//! A record the run's rows write (a layout fact they broke, an order a plan probed) and a plan reads is a function of
//! the run's inputs only if what a chunk reads of it is: chunks evaluate at once (decision 0254), so a record written
//! as each one runs is, to the chunk planning beside it, whatever the threads' timing left there. Here a chunk reads
//! the record as the run had filed it when the chunk began (`ChunkFiled::at`), with its own writes; its writes are the
//! run's when the chunk is filed (`ChunkFiled::file`), in the chunks' order. Outside a chunk, reads and writes are the
//! run's record's.
//!
//! Within a chunk, each stratum reads and writes records of its own (decision 0742 §2): the chunk's as it began, with
//! the writes of the strata it reads from, filed in their order (`Snapshot::with`), and its own.

use std::any::{Any, TypeId};
use std::sync::Arc;

/// A record filed in the chunks' order: `absorb` adds a later chunk's writes to the record before them.
pub trait Filed: Clone + Default + Send + Sync + 'static {
    fn absorb(&mut self, later: &Self);
}

type Records = rustc_hash::FxHashMap<TypeId, Arc<dyn Record>>;

/// The run's records as filed (a run's own value, `local`): written in place; a chunk's begin reads a copy.
#[derive(Default)]
struct Run(parking_lot::Mutex<rustc_hash::FxHashMap<TypeId, Box<dyn Record>>>);

/// A record of some type `T: Filed`.
trait Record: Any + Send + Sync {
    fn boxed(&self) -> Box<dyn Record>;
    fn empty(&self) -> Box<dyn Record>;
    fn absorb_record(&mut self, later: &dyn Record);
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T: Filed> Record for T {
    fn boxed(&self) -> Box<dyn Record> {
        Box::new(self.clone())
    }
    fn empty(&self) -> Box<dyn Record> {
        Box::new(T::default())
    }
    fn absorb_record(&mut self, later: &dyn Record) {
        self.absorb(later.as_any().downcast_ref::<T>().expect("a record's type is its key"));
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// The run's records as filed now: what a chunk to begin reads (`ChunkFiled::new`). A copy of each, made once per
/// chunk filed.
#[derive(Clone, Default)]
pub struct Snapshot(Arc<Records>);

pub fn snapshot() -> Snapshot {
    Snapshot(Arc::new(crate::local::<Run>().0.lock().iter().map(|(k, r)| (*k, Arc::from(r.boxed()))).collect()))
}

impl Snapshot {
    /// These records with `layers`' writes filed over them, in order (decision 0742 §2: a stratum's, from its
    /// chunk's as it began and the writes of the strata it reads from). The records no layer wrote are shared.
    pub fn with(&self, layers: &[&ChunkFiled]) -> Snapshot {
        let mut records: Option<Records> = None;
        for layer in layers {
            let own = layer.own.lock();
            for (k, o) in own.iter() {
                let records = records.get_or_insert_with(|| Records::clone(&self.0));
                let mut r = records.get(k).map_or_else(|| o.empty(), |r| r.boxed());
                r.absorb_record(&**o);
                records.insert(*k, Arc::from(r));
            }
        }
        records.map_or_else(|| self.clone(), |r| Snapshot(Arc::new(r)))
    }
}

/// A chunk's records: the run's as filed when it began, and its own writes.
pub struct ChunkFiled {
    at: Snapshot,
    own: parking_lot::Mutex<rustc_hash::FxHashMap<TypeId, Box<dyn Record>>>,
}

impl ChunkFiled {
    pub fn new(at: Snapshot) -> Arc<Self> {
        Arc::new(ChunkFiled { at, own: Default::default() })
    }

    /// The records it began from.
    pub fn at(&self) -> &Snapshot {
        &self.at
    }

    /// Files the chunk's writes into the run's records (in the chunks' order: the caller's).
    pub fn file(&self) {
        let own = std::mem::take(&mut *self.own.lock());
        if own.is_empty() {
            return;
        }
        let run = crate::local::<Run>();
        let mut run = run.0.lock();
        for (k, o) in own {
            run.entry(k).or_insert_with(|| o.empty()).absorb_record(&*o);
        }
    }
}

/// Bound while a chunk's planning and evaluation run (and in every job they take): its records.
#[derive(Clone, Default)]
pub struct InChunk(pub Option<Arc<ChunkFiled>>);

/// Binds `chunk`'s records for the guard's extent.
pub fn bind(chunk: &Arc<ChunkFiled>) -> crate::Bound {
    crate::bind(InChunk(Some(Arc::clone(chunk))))
}

/// `f` of record `T` as this thread reads it: the run's as filed (in a chunk, as when it began), and the chunk's own
/// writes (`None` outside a chunk, or where it wrote none). `f` reads no other record (it runs under the record's lock).
pub fn read<T: Filed, R>(f: impl FnOnce(Option<&T>, Option<&T>) -> R) -> R {
    crate::with_bound(|c: &InChunk| match &c.0 {
        Some(c) => {
            let base = c.at.0.get(&TypeId::of::<T>()).and_then(|t| t.as_any().downcast_ref::<T>());
            let own = c.own.lock();
            f(base, own.get(&TypeId::of::<T>()).and_then(|o| o.as_any().downcast_ref::<T>()))
        }
        None => {
            let run = crate::local::<Run>();
            let run = run.0.lock();
            f(run.get(&TypeId::of::<T>()).and_then(|t| t.as_any().downcast_ref::<T>()), None)
        }
    })
}

/// Writes record `T` with `f`: in a chunk, its own (filed with it); outside one, the run's. `f` reads no other record.
pub fn write<T: Filed, R>(f: impl FnOnce(&mut T) -> R) -> R {
    let into = |m: &mut rustc_hash::FxHashMap<TypeId, Box<dyn Record>>| {
        let o = m.entry(TypeId::of::<T>()).or_insert_with(|| Box::new(T::default()));
        f(o.as_any_mut().downcast_mut::<T>().expect("a record's type is its key"))
    };
    crate::with_bound(|c: &InChunk| match &c.0 {
        Some(c) => into(&mut c.own.lock()),
        None => into(&mut crate::local::<Run>().0.lock()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A record of the values written, in the order they were filed.
    #[derive(Clone, Default, Debug, PartialEq)]
    struct Seen(Vec<u32>);
    impl Filed for Seen {
        fn absorb(&mut self, later: &Self) {
            self.0.extend(&later.0);
        }
    }

    fn read_seen() -> Vec<u32> {
        read(|base: Option<&Seen>, own: Option<&Seen>| base.into_iter().chain(own).flat_map(|s| s.0.iter().copied()).collect())
    }

    /// Decision 0742 §2: a stratum's records are its chunk's as it began with the writes of the strata it reads from
    /// filed over them in their order; a record no layer wrote is the one it began from.
    #[test]
    fn a_snapshot_with_layers_files_them_in_order_over_it() {
        let _run = crate::test_run();
        write(|s: &mut Seen| s.0.push(1));
        let at = snapshot();
        let (a, b) = (ChunkFiled::new(at.clone()), ChunkFiled::new(at.clone()));
        {
            let _a = bind(&a);
            write(|s: &mut Seen| s.0.push(2));
        }
        {
            let _b = bind(&b);
            write(|s: &mut Seen| s.0.push(3));
        }
        let composed = ChunkFiled::new(at.with(&[&b, &a]));
        let _c = bind(&composed);
        assert_eq!(read_seen(), vec![1, 3, 2], "the chunk's as it began, then each layer in the order given");
        let none = ChunkFiled::new(at.with(&[]));
        assert!(Arc::ptr_eq(&none.at.0, &at.0), "no layer wrote: the snapshot it began from, shared");
    }
}
