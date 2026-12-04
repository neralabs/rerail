//! The run's held relations as plain records, and the run's planning facts read off them (the Class Executor plan,
//! S4d6a): what a component's plan reads of its inputs, read with no executor's code. A record is filed where its
//! relation is made or bound (setfix's derived and input maps, as they change: `Held::sync`), and read through
//! `RunFacts`, a `PlanAt` over the records. Its rows are the relation's own, shared where they lie (a `Rows` clone
//! shares its parts); its other facts are values taken when it was filed, which do not change while it is held.

use std::collections::HashMap;
use std::hash::{BuildHasher, Hash};
use std::sync::{Arc, Mutex, RwLock};

use rerail_logic_core::code_rule_dsl::facts::rows::Rows;
use rerail_logic_core::code_rule_dsl::facts::vtab;

use super::{ColumnSketch, InputAt, KeptOrder, Part, PlanAt, ReadFacts, Switches, ViewAt};
use crate::orders::{Lying, Seen};
use crate::rule::DeviceFn;
use crate::spec::{InputKey, Source};

/// A relation the run holds, as its planning reads it.
pub struct HeldRel {
    /// The name the run holds it by (`None`: a load no name was given), its width, and whether it is a base input.
    pub name: Option<String>,
    pub k: usize,
    pub base: bool,
    /// Its rows where they lie (none for a view), how many, and how many of them are dead.
    pub rows: Rows,
    pub n: usize,
    pub len: usize,
    pub ndead: usize,
    /// How its rows lie, as its writers recorded them: each range of rows in an order, in row order.
    pub lying: Vec<(u32, u32, Vec<usize>)>,
    /// The orders it keeps of its rows (handles to orders in its block's directory).
    pub kept: Vec<KeptOrder>,
    /// Each column's sketch, where it was measured (empty: none).
    pub sketches: Vec<ColumnSketch>,
    /// Its view of an input's source, where it is one.
    pub view: Option<HeldView>,
}

/// A view of a source's rows (`HeldRel::view`): the source, the source column each of its columns reads, the columns
/// it holds to a constant, whether an id list chooses its rows, and the source's key column among its columns.
pub struct HeldView {
    pub src: Arc<dyn vtab::Source>,
    pub cols: Vec<usize>,
    pub eqs: Vec<(usize, i64)>,
    pub ids: bool,
    pub keyed: Option<usize>,
}

/// The records of a connection's held relations: its native relations by table, its inputs by key. Each record with
/// the identity of the relation it was filed from, so a map's change files only the relations it changed.
#[derive(Default)]
pub struct Held {
    derived: RwLock<HashMap<String, (usize, Arc<HeldRel>)>>,
    inputs: Mutex<HashMap<InputKey, (usize, Arc<HeldRel>)>>,
}

impl Held {
    /// The connection's records.
    pub fn of(data: &vtab::ConnData) -> Arc<Held> {
        data.get::<Held>()
    }

    /// Native relation `table`'s record.
    pub fn derived(&self, table: &str) -> Option<Arc<HeldRel>> {
        self.derived.read().unwrap_or_else(|e| e.into_inner()).get(table).map(|(_, r)| Arc::clone(r))
    }

    /// Input `key`'s record.
    pub fn input(&self, key: &InputKey) -> Option<Arc<HeldRel>> {
        self.inputs.lock().unwrap_or_else(|e| e.into_inner()).get(key).map(|(_, r)| Arc::clone(r))
    }

    /// The native relations' records made the map `now` (by table): a relation filed again where it is another
    /// than the one filed (`Arc` identity), dropped where the map holds none by its table.
    pub fn sync_derived<T, S: BuildHasher>(&self, now: &HashMap<String, Arc<T>, S>, record: impl Fn(&T) -> HeldRel) {
        sync(&mut self.derived.write().unwrap_or_else(|e| e.into_inner()), now, record);
    }

    /// The inputs' records made the map `now` (by key), as `sync_derived`.
    pub fn sync_inputs<T, S: BuildHasher>(&self, now: &HashMap<InputKey, Arc<T>, S>, record: impl Fn(&T) -> HeldRel) {
        sync(&mut self.inputs.lock().unwrap_or_else(|e| e.into_inner()), now, record);
    }

    /// Native relation `table` filed again as `rel`: changed in place (its kept orders dropped, setfix's `unindex`).
    pub fn refile<T>(&self, table: &str, rel: &Arc<T>, record: impl Fn(&T) -> HeldRel) {
        self.derived.write().unwrap_or_else(|e| e.into_inner()).insert(table.to_owned(), (Arc::as_ptr(rel) as *const () as usize, Arc::new(record(rel))));
    }
}

fn sync<K: Eq + Hash + Clone, T, S: BuildHasher>(held: &mut HashMap<K, (usize, Arc<HeldRel>)>, now: &HashMap<K, Arc<T>, S>, record: impl Fn(&T) -> HeldRel) {
    held.retain(|k, (at, _)| now.get(k).is_some_and(|r| Arc::as_ptr(r) as *const () as usize == *at));
    for (k, r) in now {
        if !held.contains_key(k) {
            held.insert(k.clone(), (Arc::as_ptr(r) as *const () as usize, Arc::new(record(r))));
        }
    }
}

/// The run's facts a plan reads that are no relation's: its symbols, the device's functions and the run's switches.
pub trait RunCtx {
    fn atom(&mut self, x: &str) -> i64;
    fn text(&self, c: i64) -> String;
    fn is_text(&self, c: i64, x: &str) -> bool;
    fn device_fn(&self, name: &str) -> Option<DeviceFn>;
    fn device_text(&self, name: &str) -> bool;
    fn switches(&self) -> Switches;
}

/// The run's planning facts over its records (`Held`): each input a plan reads, bound as its compile reads it
/// (`PlanAt::bind`), and the rest from `ctx`.
pub struct RunFacts<'c, C: ?Sized> {
    held: Arc<Held>,
    rels: Vec<(Source, Arc<HeldRel>)>,
    ctx: &'c mut C,
}

impl<'c, C: RunCtx + ?Sized> RunFacts<'c, C> {
    pub fn new(held: Arc<Held>, ctx: &'c mut C) -> Self {
        RunFacts { held, rels: Vec::new(), ctx }
    }

    /// Source `s`'s record, bound.
    pub fn record(&self, s: &Source) -> Option<&HeldRel> {
        self.rels.iter().find(|(x, _)| x == s).map(|(_, r)| &**r)
    }

    /// Its record, where it holds rows of its own (no view).
    fn held(&self, s: &Source) -> Option<&HeldRel> {
        self.record(s).filter(|r| r.view.is_none())
    }
}

impl<C: RunCtx + ?Sized> PlanAt for RunFacts<'_, C> {
    fn relation(&self, s: &Source) -> Option<Vec<Part<'_>>> {
        Some(self.held(s)?.rows.parts().map(|p| Part { rel: p.rel(), skip: p.skip(), len: p.len() }).collect())
    }
    /// A native relation by its table, an input by its key, as filed. A version of a native relation is not filed
    /// (setfix makes it at its open, S4d6a2).
    fn bind(&mut self, s: &Source) -> Result<(), String> {
        if self.rels.iter().any(|(x, _)| x == s) {
            return Ok(());
        }
        let rec = match s {
            Source::Native(t) => self.held.derived(t),
            Source::Input(key) => self.held.input(key),
            Source::Version(..) => return Err(format!("{s:?}: a version, which the run files no record of")),
            Source::Delta(_) | Source::Full(_) => return Err(format!("{s:?}: a component relation, read by the component")),
        };
        let rec = rec.ok_or_else(|| format!("no record of {s:?} in the run"))?;
        self.rels.push((s.clone(), rec));
        Ok(())
    }
    fn view(&self, s: &Source) -> Option<ViewAt> {
        let r = self.record(s)?;
        let v = r.view.as_ref()?;
        Some(ViewAt { src: Arc::clone(&v.src), cols: v.cols.clone(), eqs: v.eqs.clone(), ids: v.ids, dead: r.ndead > 0, keyed: v.keyed })
    }
    fn lying(&self, s: &Source) -> Option<Lying> {
        let r = self.record(s)?;
        Some(Lying { runs: r.lying.clone(), len: r.len as u32 })
    }
    fn dead(&self, s: &Source) -> bool {
        self.held(s).is_some_and(|r| r.ndead > 0)
    }
    fn sketch(&self, s: &Source, c: usize) -> Option<ColumnSketch> {
        self.held(s)?.sketches.get(c).copied()
    }
    fn atom(&mut self, x: &str) -> i64 {
        self.ctx.atom(x)
    }
    fn text(&self, c: i64) -> String {
        self.ctx.text(c)
    }
    fn is_text(&self, c: i64, x: &str) -> bool {
        self.ctx.is_text(c, x)
    }
    /// A relation of one row or none; else the record of a key measured where its rows lie (`Rows::key_one_of`, every
    /// part's), or, its rows in one part, a key its maker checked, or a one-column key's node-keyed index of as many
    /// values as rows (read where its rows lie as one block, never through links a reader made).
    fn one_row(&self, s: &Source, cols: &[usize]) -> bool {
        let Some(r) = self.held(s) else { return false };
        if cols.is_empty() {
            return false;
        }
        if r.len <= 1 {
            return true;
        }
        let Ok(c16) = cols.iter().map(|&c| u16::try_from(c)).collect::<Result<Vec<u16>, _>>() else { return false };
        if let Some(one) = r.rows.key_one_of(&c16, r.ndead as u32) {
            return one;
        }
        let mut parts = r.rows.parts();
        let (Some(p), None) = (parts.next(), parts.next()) else { return false };
        if p.key_held(&c16, r.n as u32) {
            return true;
        }
        cols.len() == 1 && node_rows(r, cols[0]).is_some_and(|(values, rows)| values == rows && rows as usize == r.n)
    }
    fn input(&self, s: &Source) -> Option<InputAt> {
        let r = self.record(s)?;
        Some(InputAt { name: r.name.clone(), k: r.k, base: r.base })
    }
    fn read_facts(&self, s: &Source, cols: &[usize]) -> Option<ReadFacts> {
        let r = self.held(s)?;
        let distinct = cols.iter().map(|&c| r.sketches.get(c).map_or(r.len as f64, |k| k.ndv as f64)).sum();
        Some(ReadFacts { distinct, produced: !r.base })
    }
    fn kept(&self, s: &Source) -> Vec<KeptOrder> {
        self.held(s).map_or_else(Vec::new, |r| r.kept.clone())
    }
    fn recorded(&self, name: &str, k: usize, cols: &[usize]) -> Option<Seen> {
        crate::orders::seen(name, k, cols)
    }
    fn device_fn(&self, name: &str) -> Option<DeviceFn> {
        self.ctx.device_fn(name)
    }
    fn device_text(&self, name: &str) -> bool {
        self.ctx.device_text(name)
    }
    fn switches(&self) -> Switches {
        self.ctx.switches()
    }
}

/// Column `col`'s node-keyed index (`NODE_ROWS`) in the block that holds every row of `r` as one relation, none dead:
/// its values and rows.
fn node_rows(r: &HeldRel, col: usize) -> Option<(u32, u32)> {
    if r.view.is_some() || r.k == 0 || r.ndead != 0 || col >= r.k {
        return None;
    }
    let ib = r.rows.in_one_block_unlinked().filter(|b| b.rows as usize == r.n)?;
    let i = ib.relation().find_node_index(rerail_blocks::relation::NODE_ROWS, col as u16, ib.rows)?;
    let h = ib.relation().node_index(i).head;
    Some((h.values, h.rows))
}
