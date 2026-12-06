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
//! the writes of the strata it reads from, filed in their order (`Snapshot::with`), and its own. A reader is handed
//! these as layers, in their order (`read`): composed into one record for each stratum, the run's record as filed was
//! copied once per stratum and per layer over it (6.1 s of the 50-file data layer's 64 s of threads).

use std::any::{Any, TypeId};
use std::sync::Arc;

/// A record filed in the chunks' order: `absorb` adds a later chunk's writes to the record before them.
pub trait Filed: Clone + Default + Send + Sync + 'static {
    fn absorb(&mut self, later: &Self);
    /// Whether a stratum reads the writes of the strata it reads from (`Snapshot::with`'s layers). A record no
    /// stratum reads so (one read as the run filed it, `read_run`, or as its own stratum wrote it) is not layered:
    /// its writes reach the run when their chunk is filed, and no snapshot copies them. A chunk's layers are filed
    /// one by one, each a copy of the record map: the order planner's records, written in most strata, made that
    /// copy cost the all corpus 6 G cycles in shared reference counts.
    const LAYERED: bool = true;
}

/// Each record as a snapshot reads it: its layers, in their order (the run's as filed, then each later layer's writes).
type Records = rustc_hash::FxHashMap<TypeId, Vec<Arc<dyn Record>>>;

/// The run's records as filed (a run's own value, `local`): written in place; a chunk's begin reads a copy.
#[derive(Default)]
struct Run(parking_lot::Mutex<rustc_hash::FxHashMap<TypeId, Box<dyn Record>>>);

/// A record of some type `T: Filed`.
trait Record: Any + Send + Sync {
    fn boxed(&self) -> Box<dyn Record>;
    fn empty(&self) -> Box<dyn Record>;
    fn absorb_record(&mut self, later: &dyn Record);
    fn layered(&self) -> bool;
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
    fn layered(&self) -> bool {
        T::LAYERED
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
    Snapshot(Arc::new(crate::local::<Run>().0.lock().iter().map(|(k, r)| (*k, vec![Arc::from(r.boxed())])).collect()))
}

impl Snapshot {
    /// These records with `layers`' writes filed over them, in order (decision 0742 §2: a stratum's, from its
    /// chunk's as it began and the writes of the strata it reads from): each layer's writes a layer of its own, over
    /// the records shared. With none written, the snapshot itself, shared. A record's first layer is always the run's
    /// as filed (empty where the run had none: `read_run` reads it).
    pub fn with(&self, layers: &[&ChunkFiled]) -> Snapshot {
        let mut records: Option<Records> = None;
        for layer in layers {
            let own = layer.own.lock();
            for (k, o) in own.iter().filter(|(_, o)| o.layered()) {
                records.get_or_insert_with(|| Records::clone(&self.0)).entry(*k).or_insert_with(|| vec![Arc::from(o.empty())]).push(Arc::from(o.boxed()));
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

/// `f` of record `T` as this thread reads it, as layers in their order: the run's as filed (in a chunk, as when it
/// began; in a stratum, with the writes of the strata it reads from, each a layer), then the chunk's own writes. A
/// record no layer holds is none. `f` reads no other record (it runs under the record's lock).
pub fn read<T: Filed, R>(f: impl FnOnce(&[&T]) -> R) -> R {
    fn of<T: Filed>(r: &dyn Record) -> &T {
        r.as_any().downcast_ref::<T>().expect("a record's type is its key")
    }
    crate::with_bound(|c: &InChunk| match &c.0 {
        Some(c) => {
            let own = c.own.lock();
            let layers: Vec<&T> = c.at.0.get(&TypeId::of::<T>()).into_iter().flatten().map(|r| of::<T>(&**r)).chain(own.get(&TypeId::of::<T>()).map(|o| of::<T>(&**o))).collect();
            f(&layers)
        }
        None => {
            let run = crate::local::<Run>();
            let run = run.0.lock();
            let layers: Vec<&T> = run.get(&TypeId::of::<T>()).map(|r| of::<T>(&**r)).into_iter().collect();
            f(&layers)
        }
    })
}

/// `f` of record `T` as the run had filed it when this thread's chunk began: the chunks' before it, without the writes
/// of its own strata (a snapshot's first layer, `Snapshot::with`); outside a chunk, the run's. One record, no layer
/// walked: for a reader that asks often (the order planner's recorded reads, at every read's open).
pub fn read_run<T: Filed, R>(f: impl FnOnce(Option<&T>) -> R) -> R {
    crate::with_bound(|c: &InChunk| match &c.0 {
        Some(c) => f(c.at.0.get(&TypeId::of::<T>()).and_then(|l| l.first()).and_then(|r| r.as_any().downcast_ref::<T>())),
        None => {
            let run = crate::local::<Run>();
            let run = run.0.lock();
            f(run.get(&TypeId::of::<T>()).and_then(|r| r.as_any().downcast_ref::<T>()))
        }
    })
}

/// `f` of record `T` as this thread reads it, in two parts: the layers it began from, in their order (`read`'s, the
/// chunk's own writes left out), and the chunk's own writes (`None` outside a chunk, or where it wrote none). For a
/// reader that must not see what its own chunk wrote (the order planner's recorded reads: a chunk's plan is the
/// chunks' before it), or sees it alone. `f` reads no other record (it runs under the record's lock).
pub fn read_parts<T: Filed, R>(f: impl FnOnce(&[&T], Option<&T>) -> R) -> R {
    fn of<T: Filed>(r: &dyn Record) -> &T {
        r.as_any().downcast_ref::<T>().expect("a record's type is its key")
    }
    crate::with_bound(|c: &InChunk| match &c.0 {
        Some(c) => {
            let own = c.own.lock();
            let layers: Vec<&T> = c.at.0.get(&TypeId::of::<T>()).into_iter().flatten().map(|r| of::<T>(&**r)).collect();
            f(&layers, own.get(&TypeId::of::<T>()).map(|o| of::<T>(&**o)))
        }
        None => {
            let run = crate::local::<Run>();
            let run = run.0.lock();
            let layers: Vec<&T> = run.get(&TypeId::of::<T>()).map(|r| of::<T>(&**r)).into_iter().collect();
            f(&layers, None)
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

    /// A record no stratum reads as layers.
    #[derive(Clone, Default, Debug, PartialEq)]
    struct RunOnly(Vec<u32>);
    impl Filed for RunOnly {
        fn absorb(&mut self, later: &Self) {
            self.0.extend(&later.0);
        }
        const LAYERED: bool = false;
    }

    /// `Filed::LAYERED` false: a stratum's writes make no layer over the snapshot (it is shared, not copied), and
    /// reach the run's record when filed.
    #[test]
    fn an_unlayered_record_makes_no_layer_and_is_filed_to_the_run() {
        let _run = crate::test_run();
        let at = snapshot();
        let stratum = ChunkFiled::new(at.clone());
        {
            let _s = bind(&stratum);
            write(|r: &mut RunOnly| r.0.push(4));
        }
        let over = at.with(&[&stratum]);
        assert!(Arc::ptr_eq(&over.0, &at.0), "no layer: the snapshot shared");
        stratum.file();
        assert_eq!(read(|l: &[&RunOnly]| l.iter().flat_map(|r| r.0.clone()).collect::<Vec<_>>()), vec![4], "filed to the run");
    }

    fn read_seen() -> Vec<u32> {
        read(|layers: &[&Seen]| layers.iter().flat_map(|s| s.0.iter().copied()).collect())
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

    /// `read_run`: the run's record as filed when the chunk began, never a stratum's layer over it, whether the run
    /// had the record or not.
    #[test]
    fn read_run_is_the_runs_record_as_the_chunk_began_without_its_strata() {
        let _run = crate::test_run();
        let empty = snapshot();
        let stratum = ChunkFiled::new(empty.clone());
        {
            let _s = bind(&stratum);
            write(|s: &mut Seen| s.0.push(7));
        }
        let over = ChunkFiled::new(empty.with(&[&stratum]));
        {
            let _o = bind(&over);
            assert_eq!(read_run(|s: Option<&Seen>| s.map(|s| s.0.clone())), Some(vec![]), "the run had none: its empty layer, not the stratum's");
            assert_eq!(read_seen(), vec![7], "the layers read whole: the stratum's write");
        }
        write(|s: &mut Seen| s.0.push(1));
        let filed = ChunkFiled::new(snapshot().with(&[&stratum]));
        let _f = bind(&filed);
        assert_eq!(read_run(|s: Option<&Seen>| s.map(|s| s.0.clone())), Some(vec![1]), "the run's as filed");
    }
}
