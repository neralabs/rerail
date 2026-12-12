//! The planning facts through the run (the Class Executor plan, S4d1): what the planner reads of the run to plan a
//! component (its steps, chain, order plan and layouts), setfix not called. The planner's run implements `PlanAt`;
//! a relation's facts are read off its block as it lies (`lies_on`, `by_value`, `hash_index`), and the
//! functions' catalogue off logic_core's tables (`catalogue`). A spec compiles over it (`Compiling`, S4d2) and its
//! steps are analysed over it (`analysed`, S4d3).

use std::sync::Arc;

use rerail_blocks::relation::Relation;
use rerail_logic_core::code_rule_dsl::facts::vtab;

use crate::orders::Seen;
use crate::rule::analyse::{self, Bag, Edit, PlanFacts, Ranged, ViewFacts};
use crate::rule::fuse;
use crate::rule::{DeviceFn, Key, Src, Step, Term};
use crate::spec::Source;

/// The columns and constants a source's batch read takes (`vtab::Source::read_own_batch`): a view of more is not read
/// as one batch (`ViewAt::own_batch`).
pub const READ: usize = 8;

/// A view the run binds (`PlanAt::view`): its source, the source's column each of its columns reads, its constants
/// (a source's column and its value), whether an id list (a version's, a pick's) chooses its rows, whether rows of
/// it are dead (deleted, kept in place), and the column of it whose value names a row (a view held in place, of a
/// column its source keys).
#[derive(Clone)]
pub struct ViewAt {
    pub src: Arc<dyn vtab::Source>,
    pub cols: Vec<usize>,
    pub eqs: Vec<(usize, i64)>,
    pub ids: bool,
    pub dead: bool,
    pub keyed: Option<usize>,
}

impl ViewAt {
    /// Neither its constants nor an id list filter it.
    pub fn whole(&self) -> bool {
        self.eqs.is_empty() && !self.ids
    }

    /// Whether its rows are read by their own ids: no id list, or constants chose them from a source that reads its
    /// own whenever asked.
    pub fn read_by_own(&self) -> bool {
        !self.ids || (!self.eqs.is_empty() && self.src.reads_own_whenever())
    }

    /// Read by its own ids, its columns and constants within a batch's read.
    pub fn own_batch(&self) -> bool {
        self.read_by_own() && self.cols.len() + self.eqs.len() <= READ
    }

    /// Whether its source reads rows by their own id in its column `c`.
    pub fn reads_own(&self, c: usize) -> bool {
        self.cols.get(c).is_some_and(|&col| self.src.read_own_batch(col, &[], &[], &mut [], &mut [], &mut vtab::ProbeCursor::default()))
    }

    /// Whether its source states its column `c` has at most one row a value.
    pub fn keys_rows(&self, c: usize) -> bool {
        self.cols.get(c).is_some_and(|&col| self.src.keys_rows(col))
    }

    /// Whether its source states `keys` (a step's, by its columns) name at most one row together, its constants with
    /// them: a view's constants key its probe too.
    pub fn names_one_row(&self, keys: &[(usize, Key)]) -> bool {
        let keyed: Vec<(usize, Option<i64>)> = keys.iter().filter_map(|&(c, k)| Some((*self.cols.get(c)?, match k {
            Key::Const(x) => Some(x),
            Key::Slot(_) => None,
        }))).chain(self.eqs.iter().map(|&(c, x)| (c, Some(x)))).collect();
        self.src.names_one_row(&keyed) != vtab::OneRow::No
    }
}

/// An input as the run holds it (`PlanAt::input`): the name it holds it by (`None`: a load no name was given), its
/// width, and whether it is a base input (its reads are planned by no record).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputAt {
    pub name: Option<String>,
    pub k: usize,
    pub base: bool,
}

/// A relation's own facts its read is priced from (`PlanAt::read_facts`, `orders::planned_read`): the key's columns'
/// distinct values (its statistics', else its rows), and whether a producer of the run wrote it.
#[derive(Clone, Debug, PartialEq)]
pub struct ReadFacts {
    pub distinct: f64,
    pub produced: bool,
}

/// An order a relation keeps of its rows (`PlanAt::kept`: setfix's chains, kept from the waves that made it): its
/// columns as a key gives them, how many of them lead with a hash of them (none: an order on its columns alone), its
/// runs, and the rows it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptOrder {
    pub cols: Vec<usize>,
    pub hashed: usize,
    pub runs: usize,
    pub rows: usize,
}

/// A column's measure of its values (`PlanAt::sketch`, its relation's sketch): its distinct values, and the sum of
/// each value's rows squared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColumnSketch {
    pub ndv: usize,
    pub sq: u64,
}

impl KeptOrder {
    /// Whether it groups the rows by column `c`'s values: led by `c`, or by a hash of `c` alone.
    pub fn groups_on(&self, c: usize) -> bool {
        if self.hashed > 0 { self.hashed == 1 && self.cols.first() == Some(&c) } else { self.cols.first() == Some(&c) }
    }

    /// Whether a probe by key set `keys` reads it: its first columns are the key's; a hash-led one's hashed columns
    /// all among them.
    pub fn answers(&self, keys: &[usize]) -> bool {
        !keys.is_empty() && keys.len() <= self.cols.len() && self.cols[..self.hashed].iter().all(|c| keys.contains(c)) && keys.iter().all(|c| self.cols[..keys.len()].contains(c))
    }

    /// How many of its columns lead with the key's (none where its hashed columns are not all among them).
    pub fn served(&self, keys: &[usize]) -> usize {
        let m = self.cols.iter().take_while(|c| keys.contains(c)).count();
        if m < self.hashed { 0 } else { m }
    }
}

/// The run's switches a plan reads (`PlanAt::switches`), where setfix reads them: whether row programs are fused
/// (`RERAIL_NO_ROW_PROGRAMS` unset), a view's tests fused into a chunk (`RERAIL_VIEW_TESTS`), a source's pairs tested
/// in batches (the keyed kinds), and a least or a most joined back at its extreme read there (`RERAIL_SHAPE_LATEST`).
/// And whether a one-column key read over an order is read by value where it can be (a node index built ahead).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Switches {
    pub row_programs: bool,
    pub view_tests: bool,
    pub keyed: bool,
    pub latest: bool,
    pub by_value: bool,
}

impl Switches {
    /// Reads the run's planning switches from the process environment (matching setfix's switches, with no setfix code).
    pub fn from_env() -> Self {
        use rerail_prof::code_rule_dsl::logic::profile::setting;
        Switches {
            row_programs: !setting(|| std::env::var_os("RERAIL_NO_ROW_PROGRAMS").is_some()),
            view_tests: setting(|| std::env::var("RERAIL_VIEW_TESTS").map_or(true, |v| v != "off")),
            keyed: setting(|| std::env::var("RERAIL_KEYED_BATCH").map_or(true, |v| v != "off")),
            latest: !setting(|| rerail_prof::code_rule_dsl::logic::profile::var("RERAIL_SHAPE_LATEST").is_ok_and(|v| v == "off")),
            by_value: setting(|| std::env::var("RERAIL_INDEX_AHEAD").map_or(true, |v| v != "off"))
                && setting(|| std::env::var("RERAIL_BY_VALUE").map_or(true, |v| v != "off")),
        }
    }
}

/// The run, as the planner reads it to plan a component.
pub trait PlanAt {
    /// A relation the component reads (an input, a held native relation, a version of one), as its rows lie: its
    /// parts in row order, each rows of a relation in a block, with its recorded runs and orders, its node indexes and
    /// its block hash indexes. `None` where the run holds none by that source (a view's rows are its source's); no
    /// parts where it holds it with no rows.
    fn relation(&self, s: &Source) -> Option<Vec<Part<'_>>>;
    /// Makes input `s` readable (`relation`, `view`) as a spec's compile reads it at its item (`Compiling::input`):
    /// the run binds it where it binds its inputs as they are read, so no item the compile leaves out is bound. Its
    /// default: held already, or no relation of it.
    fn bind(&mut self, s: &Source) -> Result<(), String> {
        if self.view(s).is_some() || self.relation(s).is_some() { Ok(()) } else { Err(format!("no relation of {s:?} in the run")) }
    }
    /// Ensures column `col`'s by-value node index (`NODE_ROWS`) is built in `s`'s block where eligible (one block,
    /// no dead rows, `switches().by_value`), so pre-ask planning sees the same by-value reads as setfix's open.
    fn ensure_by_value(&self, _s: &Source, _col: usize) {}
    /// Input `s`'s view, where it is one (its rows a source's, kept or tested by the view): a class reads none.
    fn view(&self, s: &Source) -> Option<ViewAt>;
    /// How input `s`'s rows lie, as the run records them: each range of rows in the order its writer recorded, in row
    /// order. A view's, its source's read through it; a relation's, its parts' (`lying_of`, the ranges in their
    /// blocks) or a record the run keeps beside them. `None` where the run holds no rows by `s`.
    fn lying(&self, s: &Source) -> Option<crate::orders::Lying>;
    /// Fast `lying` for generic execution planning: avoids `HeldView::laid_made` O(N) row scans and caches projected
    /// view runs once per `HeldView`.
    fn lying_fast(&self, s: &Source) -> Option<crate::orders::Lying> {
        self.lying(s)
    }
    /// Whether relation `s` holds dead rows (deleted, kept in place).
    fn dead(&self, s: &Source) -> bool;
    /// Column `c` of relation `s`, measured (its sketch): `None` where unmeasured, or `s` is a view.
    fn sketch(&self, s: &Source, c: usize) -> Option<ColumnSketch>;
    /// The symbol of text `x`, interned as the walk interns it.
    fn atom(&mut self, x: &str) -> i64;
    /// The text of symbol `c`.
    fn text(&self, c: i64) -> String;
    /// Whether constant `c` is the symbol of text `x`, no symbol made.
    fn is_text(&self, c: i64, x: &str) -> bool;
    /// Whether the run's record says each value of key `cols` names at most one live row of relation `s`'s rows as
    /// they are now: a key its maker checked, or one measured where it lies (`Part::key_one`), or a key of an index in
    /// its block measured where it lies; a relation of one row or none. None measured: `false`.
    fn one_row(&self, s: &Source, cols: &[usize]) -> bool;
    /// Input `s` as the run holds it, a view too: `None` where it holds none by `s`.
    fn input(&self, s: &Source) -> Option<InputAt>;
    /// Relation `s`'s own facts its read by key `cols` is priced from: `None` for a view.
    fn read_facts(&self, s: &Source, cols: &[usize]) -> Option<ReadFacts>;
    /// The orders relation `s` keeps of its rows (none for a view).
    fn kept(&self, s: &Source) -> Vec<KeptOrder>;
    /// The run's record of its earlier chunks' reads of relation `name` (`k` columns) by key set `cols`, as the
    /// planner's prices read it (`orders::read_form`): `None` where none read it so.
    fn recorded(&self, name: &str, k: usize, cols: &[usize]) -> Option<Seen>;
    /// The device's form of function `name` (the run's device capabilities), as a chain reads it.
    fn device_fn(&self, name: &str) -> Option<DeviceFn>;
    /// Whether the device makes function `name`'s text from a text (a text function of one text or more, or a regex's
    /// replacement): its text is kept by its constants (`catalogue::kept`).
    fn device_text(&self, name: &str) -> bool;
    /// The run's switches.
    fn switches(&self) -> Switches;
}

/// Rows of a relation the run holds (`PlanAt::relation`): `rel`'s rows `skip..skip + len`, read where they lie. A
/// held relation's rows may be several (its frozen segments and its tail, or ranges of them), each its own relation.
#[derive(Clone, Copy)]
pub struct Part<'r> {
    pub rel: &'r Relation,
    pub skip: u32,
    pub len: u32,
}

impl<'r> Part<'r> {
    /// All of `rel`'s rows.
    pub fn whole(rel: &'r Relation) -> Part<'r> {
        Part { rel, skip: 0, len: rel.rows.len() }
    }

    /// Its rows' end in its relation.
    fn end(&self) -> u32 {
        self.skip + self.len
    }
}

/// How a relation's rows lie in a recorded order led by a key set (`lies_on`): the order's columns that are the key's,
/// in the order the order holds them; its column after them, where every run of it has the same one; and the runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lying {
    pub key: Vec<usize>,
    pub next: Option<usize>,
    pub runs: usize,
}

/// How a relation's rows (`parts`) lie on key set `cols`: in each part's recorded ranges (`Relation::known`, those
/// within its rows, back to back over every row of it), each in an order led by `cols`' columns, in the same order in
/// each. `None` where it has no rows, or some row lies in no such recorded range. A read in place by the key reads
/// `runs` runs, every part's (one: `Search<KeyLed>`, more: `Runs<KeyLed>`).
pub fn lies_on(parts: &[Part], cols: &[usize]) -> Option<Lying> {
    lies_in(&lying_of(parts), cols)
}

/// How rows lying as `lying` records (`lying_of`, `PlanAt::lying`) lie on key set `cols`, as `lies_on`: its ranges
/// back to back over every row, each in an order led by `cols`' columns, in the same order in each. `None` where it
/// records no rows, or some row lies in no such range.
pub fn lies_in(lying: &crate::orders::Lying, cols: &[usize]) -> Option<Lying> {
    let known = &lying.runs;
    if cols.is_empty() || lying.len == 0 {
        return None;
    }
    let covers = known.first().is_some_and(|k| k.0 == 0) && known.last().is_some_and(|k| k.1 == lying.len) && known.windows(2).all(|w| w[0].1 == w[1].0);
    if !covers {
        return None;
    }
    let key: Vec<usize> = known[0].2.get(..cols.len())?.to_vec();
    if !cols.iter().all(|c| key.contains(c)) || known.iter().any(|k| k.2.get(..cols.len()) != Some(&key[..])) {
        return None;
    }
    let next = known[0].2.get(cols.len()).copied().filter(|&c| known.iter().all(|k| k.2.get(cols.len()) == Some(&c)));
    Some(Lying { key, next, runs: known.len() })
}

/// Whether every part (`parts`, with rows) holds a node-keyed index of its relation's rows on column `col`
/// (`NODE_ROWS`, decision 0694 step 1) over its rows (one over the relation's rows to the part's end): a by-value read
/// of a one-column key.
pub fn by_value(parts: &[Part], col: usize) -> bool {
    u16::try_from(col).is_ok_and(|c| {
        let mut held = parts.iter().filter(|p| p.len > 0).peekable();
        held.peek().is_some() && held.all(|p| p.rel.find_node_index(rerail_blocks::relation::NODE_ROWS, c, p.end()).is_some())
    })
}

/// Whether every part (`parts`, with rows) holds a block hash index of its relation's rows on `cols` (in that order)
/// over exactly its rows (`Relation::find_index_from`): a `Group` read.
pub fn hash_index(parts: &[Part], cols: &[usize]) -> bool {
    let cols: Option<Vec<u16>> = cols.iter().map(|&c| u16::try_from(c).ok()).collect();
    cols.is_some_and(|cols| {
        let mut held = parts.iter().filter(|p| p.len > 0).peekable();
        held.peek().is_some() && held.all(|p| p.rel.find_index_from(&cols, p.skip, p.len).is_some())
    })
}

/// Whether relation `s`'s rows are one block's own and hold a block hash index on `cols` (`hash_index`): the read
/// `read_at` makes first (`ReadForm::Block`, found). A fact of the run when the plan is made: another component's
/// first probe may build it at any time (`made_index`'s path 10).
pub fn block_hash_found<P: PlanAt + ?Sized>(at: &P, s: &Source, cols: &[usize]) -> bool {
    at.relation(s).is_some_and(|parts| one_block(&parts) && hash_index(&parts, cols))
}

/// Whether the rows held of a relation are one part, every row of its relation: a block's own.
fn one_block(parts: &[Part]) -> bool {
    let held: Vec<&Part> = parts.iter().filter(|p| p.len > 0).collect();
    matches!(held.as_slice(), [p] if p.skip == 0 && p.len == p.rel.rows.len())
}

/// How a reader's open reads a keyed read (`read_at`, the Class Executor plan S4d5a), as setfix's `made_index` makes
/// it, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadForm {
    /// A block hash index on the key, in the relation's block: found, or built at the open where the planner planned
    /// another form for a read its open makes none of.
    Block,
    /// A kept order answering the key (`PlanAt::kept`), its place among them.
    Kept(usize),
    /// A kept order grouping the rows by one selective column of a key of several, each candidate checked against the
    /// other columns: its place among them, and the column's place in the key.
    KeptLead(usize, usize),
    /// A view's row a key, by a column its source keys.
    KeyOne,
    /// A view's source's lookup.
    View,
    /// The rows in place, in an order they lie in that leads with the key (`ReadAt::key`).
    InPlace,
    /// An order of the key: planned (made ahead), or made at its first probe where its rows lie in several parts and
    /// no read was recorded.
    Order,
    /// Value bitmaps of its key's columns, planned.
    Bitmaps,
    /// A block hash index made at its first probe: no read recorded (today's shape, AD-018), or planned so.
    Hash,
}

impl ReadForm {
    /// Whether the open makes an order its key leads (in place, or made), which a range's column may follow
    /// (`analyse::ordered`), and a one-column key may be read by value over.
    pub fn ordered(self) -> bool {
        matches!(self, ReadForm::InPlace | ReadForm::Order)
    }
}

/// A keyed read as a reader's open makes it (`read_at`): its form; the key's columns as its order leads with them (an
/// order's; else as given); whether a one-column key is read by value over its order (a node index built, setfix's
/// `decide_by_value`); how it lists a key's rows; how its rows lie; whether the open asks the planner for its form
/// (a derived input's read that no earlier form takes, as setfix's `made_index` asks `read_form`); and the planner's
/// form where it does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadAt {
    pub form: ReadForm,
    pub key: Vec<usize>,
    pub by_value: bool,
    pub listing: crate::orders::Listing,
    pub lying: crate::orders::Lying,
    pub asked: bool,
    pub planned: Option<rerail_logic_core::code_rule_dsl::logic::access::Form>,
}

/// How rows `parts` lie (`orders::Lying`): each part's recorded runs within it, in row order over the parts.
pub fn lying_of(parts: &[Part]) -> crate::orders::Lying {
    let mut runs = Vec::new();
    let mut at = 0u32;
    for p in parts {
        let mut its: Vec<(u32, u32, Vec<usize>)> = p.rel.known().iter().map(|k| (k.lo.max(p.skip), k.hi.min(p.end()), k)).filter(|(lo, hi, _)| lo < hi)
            .map(|(lo, hi, k)| (lo - p.skip + at, hi - p.skip + at, k.cols[..k.ncols as usize].iter().map(|&c| usize::from(c)).collect())).collect();
        its.sort_unstable_by_key(|r| r.0);
        runs.extend(its);
        at += p.len;
    }
    crate::orders::Lying { runs, len: at }
}

/// Keyed read `cols` of source `s`, ranged on column `then` after its key where one is (`analyse::ordered`), as a
/// reader's open makes it (setfix's `made_index`, in its order), over the run's facts: a block hash index on the key
/// in its block; a kept order answering it; a view's row a key by a column its source keys, else its source's lookup;
/// a kept order grouping its rows by a key column of few rows a value (`lead`); its rows in place where they lie in an
/// order the key leads; a derived input's planned form (`orders::planned_read`: an order made ahead, or value
/// bitmaps); else a block hash index made at its first probe where its rows are in one part, an order made then where
/// in several (no read recorded: today's shape, AD-018). A one-column key read over an order is read by value where
/// the run does so and its node index is built. `None`: no key, or no relation of `s`.
pub fn read_at<P: PlanAt + ?Sized>(at: &P, s: &Source, cols: &[usize], then: Option<usize>) -> Option<ReadAt> {
    use crate::orders::{Listing, Lying as Lies};
    if cols.is_empty() {
        return None;
    }
    let read = |form, listing, lying| ReadAt { form, key: cols.to_vec(), by_value: false, listing, lying, asked: false, planned: None };
    if let Some(v) = at.view(s) {
        if v.keyed.is_some_and(|k| cols.contains(&k)) {
            return Some(read(ReadForm::KeyOne, Listing::One, Lies::default()));
        }
        // Filtered views materialize their ids lazily on first scan (`HeldView::ids`), `made_on_lookup` sources
        // (e.g. `Within`, `NearestChild`) stay unmaterialized on probes, and `TextTest` matches lazily without
        // scanning the corpus vocabulary: avoid forcing any of them for a keyed probe.
        let lying = if v.ids || v.src.made_on_lookup() || v.src.text_matcher().is_some() { Lies::default() } else { at.lying(s).unwrap_or_default() };
        return Some(read(ReadForm::View, Listing::Rows, lying));
    }
    let parts = at.relation(s)?;
    let input = at.input(s)?;
    let facts = at.read_facts(s, cols);
    let one_block = one_block(&parts);
    let lying = at.lying(s).unwrap_or_default();
    let rows = |form| read(form, Listing::Rows, lying.clone());
    // An order the key leads, made over the key's columns (`key`) then `then`: its runs where recorded ones cover
    // every row, else one.
    let ordered = |form, key: &[usize]| {
        let on: Vec<usize> = key.iter().copied().chain(then).collect();
        let runs = match lies_in(&lying, &on) {
            Some(l) if l.runs > 1 => l.runs,
            _ => usize::from(lying.len > 0),
        };
        // A one-column key's order read by value where its node index is built ahead, over every row of one block
        // with none dead (setfix's `decide_by_value`).
        let by_value = cols.len() == 1 && then.is_none() && one_block && at.switches().by_value && !at.dead(s) && by_value(&parts, cols[0]);
        let listing = if by_value { Listing::Rows } else { Listing::Led { cols: then.into_iter().collect(), runs, past: false } };
        ReadAt { key: key.to_vec(), by_value, ..read(form, listing, lying.clone()) }
    };
    if one_block && hash_index(&parts, cols) {
        return Some(rows(ReadForm::Block));
    }
    let kept = at.kept(s);
    let by_kept = |form, o: &KeptOrder| read(form, Listing::Led { cols: o.cols[o.served(cols)..].to_vec(), runs: o.runs, past: false }, lying.clone());
    let unread = input.name.as_deref().is_some_and(|name| crate::orders::unread(name, input.k, cols));
    if !unread && let Some((i, o)) = kept.iter().enumerate().find(|(_, o)| o.answers(cols)) {
        return Some(by_kept(ReadForm::Kept(i), o));
    }
    if let Some((i, j)) = lead(at, s, &kept, cols, lying.len as usize) {
        return Some(by_kept(ReadForm::KeptLead(i, j), &kept[i]));
    }
    if let Some(l) = lies_in(&lying, cols) {
        return Some(ordered(ReadForm::InPlace, &l.key));
    }
    // A derived input's read no earlier form takes: the planner's form, asked (its rows lie on no order the key
    // leads); none for an input with no name.
    use rerail_logic_core::code_rule_dsl::logic::access::Form;
    let planned = match (&input.name, &facts) {
        (Some(name), Some(r)) if !input.base => crate::orders::planned_read(name, input.k, cols, r.distinct, false, r.produced),
        _ => None,
    };
    let asked = |r: ReadAt| Some(ReadAt { asked: !input.base, planned, ..r });
    match planned {
        Some(Form::Bitmaps) => return asked(rows(ReadForm::Bitmaps)),
        Some(Form::Order) if crate::orders::orders_arm() == 0 => return asked(ordered(ReadForm::Order, cols)),
        _ => {}
    }
    if one_block && cols.len() <= rerail_blocks::relation::MAX_KEY {
        // Made at its first probe where no form or a block hash index was planned; else built at the open.
        return asked(rows(if planned.is_none_or(|f| f == Form::Block) { ReadForm::Hash } else { ReadForm::Block }));
    }
    asked(ordered(ReadForm::Order, cols))
}

/// The kept order a read of relation `s` by key `cols` may lead with (`lead`, over its kept orders and rows): its place
/// among them, and the column's in `cols`. Where an order answers the whole key, the read takes that one instead.
pub fn kept_lead<P: PlanAt + ?Sized>(at: &P, s: &Source, cols: &[usize]) -> Option<(usize, usize)> {
    lead(at, s, &at.kept(s), cols, at.lying(s).map_or(0, |l| l.len as usize))
}

/// For a key of several columns (`cols`) of relation `s` (`n` rows, orders `kept`), a kept order holding every row
/// grouped by one key column whose probe gives few candidates, to be checked against the other columns (setfix's
/// `chain_lead`): its values' mean rows (`n / ndv`) and the mean a probe meets where probes fall as the rows do
/// (`sq / n`) both at most `LEAD_MATCHES`, the least such. Its place among `kept`, and the column's in `cols`.
fn lead<P: PlanAt + ?Sized>(at: &P, s: &Source, kept: &[KeptOrder], cols: &[usize], n: usize) -> Option<(usize, usize)> {
    const LEAD_MATCHES: usize = 8;
    if cols.len() < 2 || n == 0 {
        return None;
    }
    cols.iter()
        .enumerate()
        .filter_map(|(j, &c)| {
            let i = kept.iter().position(|o| o.groups_on(c))?;
            let sk = at.sketch(s, c)?;
            let met = (sk.sq as usize).div_ceil(n);
            (kept[i].rows >= n && sk.ndv > 0).then(|| (n.div_ceil(sk.ndv).max(met), i, j))
        })
        .filter(|&(m, _, _)| m <= LEAD_MATCHES)
        .min()
        .map(|(_, i, j)| (i, j))
}

/// A spec's source, owned (as `PlanAt` names a relation).
pub fn owned_source(s: &crate::spec::ArchivedSource) -> Source {
    use crate::spec::{ArchivedSource as A, ArchivedVer, Ver};
    match s {
        A::Delta(r) => Source::Delta(*r as usize),
        A::Full(r) => Source::Full(*r as usize),
        A::Native(t) => Source::Native(t.as_str().to_owned()),
        A::Input(key) => Source::Input(key.owned()),
        A::Version(t, v) => Source::Version(t.as_str().to_owned(), match v {
            ArchivedVer::Old => Ver::Old,
            ArchivedVer::New => Ver::New,
            ArchivedVer::Minus => Ver::Minus,
            ArchivedVer::Plus => Ver::Plus,
        }),
    }
}

/// A spec's compile over the run (`rule::compile::SpecFacts` over `PlanAt`, the Class Executor plan S4d2): its
/// symbols the run's, a negated native relation held empty where the run holds it with no rows, the functions the
/// catalogue's, and each input bound as its relation (a view's as a view), read where its item is. Its keys go in
/// item order: an index's column order is no fact of the run (setfix's is its first asker's), and a class reads a
/// key as a set.
pub struct Compiling<'p, P: ?Sized> {
    pub at: &'p mut P,
    /// Each input's source by its number (the step it was bound at, `Src::In`): what the analyses read its facts by.
    pub srcs: Vec<Option<Source>>,
}

impl<'p, P: ?Sized> Compiling<'p, P> {
    pub fn new(at: &'p mut P) -> Compiling<'p, P> {
        Compiling { at, srcs: Vec::new() }
    }
}

impl<P: PlanAt + ?Sized> crate::rule::compile::SpecFacts for Compiling<'_, P> {
    /// An input the run holds no relation of, and that is no view.
    type Error = String;
    fn id(&mut self, x: &str) -> i64 {
        self.at.atom(x)
    }
    fn name(&self, c: i64) -> String {
        self.at.text(c)
    }
    fn set_id(&mut self, patterns: &[String]) -> i64 {
        let sep = rerail_logic_core::code_rule_dsl::logic::strings::SET_SEP.to_string();
        self.at.atom(&patterns.join(&sep))
    }
    fn held_empty(&self, table: &str) -> bool {
        self.at.relation(&Source::Native(table.to_owned())).is_some_and(|parts| parts.iter().all(|p| p.len == 0))
    }
    fn signature(&self, name: &str) -> Option<Vec<crate::rule::Of>> {
        catalogue::signature(name)
    }
    fn test_op(&self, op: &str) -> bool {
        catalogue::test_op(op)
    }
    fn node_read(&self, name: &str) -> bool {
        catalogue::node_read(name)
    }
    fn kept(&self, name: &str, args: &[crate::rule::Key]) -> Option<u32> {
        catalogue::kept(name, self.at.device_text(name), args)
    }
    fn input(&mut self, at: usize, src: &crate::spec::ArchivedSource, cols: &[usize]) -> Result<Vec<usize>, String> {
        let src = owned_source(src);
        self.at.bind(&src)?;
        if self.srcs.len() <= at {
            self.srcs.resize(at + 1, None);
        }
        self.srcs[at] = Some(src);
        Ok(cols.to_vec())
    }
}

/// A compiled spec's steps analysed over the run (`analysed`): its steps with the analyses' edits made, and what they
/// read by step.
#[derive(Clone, Debug)]
pub struct Analysed {
    pub steps: Vec<Step>,
    /// Each key set a component relation is probed by, with a document's ranged read's (`Ranged::doc`).
    pub multi: Vec<(usize, Vec<usize>)>,
    pub ranges: Vec<Option<Ranged>>,
    /// Each ranged read of a derived input that reads the order on its key then the range's column: its step and that
    /// column (`analyse::ordered`). Its keys stay in item order.
    pub ordered: Vec<(usize, usize)>,
    /// Each scalar's bag (`analyse::bags`).
    pub bags: Vec<(usize, Bag)>,
    pub probes: Vec<u8>,
    pub one: Vec<bool>,
    pub lookups: Vec<bool>,
}

/// The analyses' facts (`analyse::PlanFacts`) over the run: each input's by its source (`Compiling::srcs`).
struct Analysing<'a, P: ?Sized> {
    at: &'a P,
    srcs: &'a [Option<Source>],
    steps: &'a [Step],
}

impl<P: PlanAt + ?Sized> Analysing<'_, P> {
    fn src(&self, n: usize) -> Option<&Source> {
        self.srcs.get(n)?.as_ref()
    }

    fn view_at(&self, n: usize) -> Option<ViewAt> {
        self.at.view(self.src(n)?)
    }

    /// Step `i`'s input and key columns, where it reads an input by a key.
    fn read(&self, i: usize) -> Option<(&Source, Vec<usize>)> {
        let (Step::Atom { src: Src::In(n), keys, .. } | Step::Scalar { src: Src::In(n), keys, .. }) = self.steps.get(i)? else { return None };
        Some((self.src(*n)?, keys.iter().map(|&(c, _)| c).collect()))
    }
}

impl<P: PlanAt + ?Sized> PlanFacts for Analysing<'_, P> {
    fn is_dot(&self, c: i64) -> bool {
        self.at.is_text(c, ".")
    }
    fn is_empty(&self, c: i64) -> bool {
        self.at.is_text(c, "")
    }
    fn view(&self, n: usize) -> Option<ViewFacts> {
        self.view_at(n).map(|v| ViewFacts { whole: v.whole(), own_batch: v.own_batch() })
    }
    fn reads_own(&self, n: usize, c: usize) -> bool {
        self.view_at(n).is_some_and(|v| v.reads_own(c))
    }
    fn keys_rows(&self, n: usize, c: usize) -> bool {
        self.view_at(n).is_some_and(|v| v.keys_rows(c))
    }
    fn names_one_row(&self, n: usize, keys: &[(usize, Key)]) -> bool {
        self.view_at(n).is_some_and(|v| v.names_one_row(keys))
    }
    /// The run's record (`PlanAt::one_row`), of an atom's input by its key.
    fn measured_one(&self, i: usize) -> bool {
        matches!(self.steps.get(i), Some(Step::Atom { .. }))
            && self.read(i).is_some_and(|(src, cols)| !cols.is_empty() && self.at.view(src).is_none() && self.at.one_row(src, &cols))
    }
    /// The read is made an order its key leads (`read_at`'s form: in place, or an order made): no key, or such a
    /// read. A kept order, a hash, bitmaps or a view's read has no order of its own to take a column after the key.
    fn orders_then(&self, i: usize) -> bool {
        let Some((src, cols)) = self.read(i) else { return false };
        if self.at.view(src).is_some() {
            return false;
        }
        cols.is_empty() || read_at(self.at, src, &cols, None).is_some_and(|r| r.form.ordered())
    }
}

/// Edits `edits` made on `steps`: an elided step `Unused`, a scalar's bag kept beside it (`bags`), an ordered read kept
/// beside it (`ordered`), a split at the last ".".
fn edit(steps: &mut [Step], edits: Vec<Edit>, ordered: &mut Vec<(usize, usize)>, bags: &mut Vec<(usize, Bag)>) {
    for e in edits {
        match e {
            Edit::Unused(i, proof) => steps[i] = Step::Unused { proof },
            Edit::Bag(i, b) => {
                if let Step::Scalar { bag, .. } = &mut steps[i] {
                    *bag = true;
                    bags.push((i, b));
                }
            }
            Edit::Index(i, col) => ordered.push((i, col)),
            Edit::Last(i) => {
                if let Step::Split { last, .. } = &mut steps[i] {
                    *last = true;
                }
            }
        }
    }
}

/// A compiled spec's analyses over the run (the Class Executor plan, S4d3), as setfix's `analysed` runs them: splits at
/// the last "." (`last_splits`), the concatenations' inverses (`implied_inverses`), the sums and copies no one reads
/// (`sums`), the scalars' bags (`bags`), the ranges (`ranges`) and the ranged reads' orders (`ordered`), a range on a
/// key that names one row dropped, a document's ranged read's key set (`multi`), then by step the texts only probed
/// (`probes`), the keys that name one row (`at_most_one`) and the lookups (`lookups`). Each input's facts are read
/// through `at` by its source (`srcs`, `Compiling::srcs`).
pub fn analysed<P: PlanAt + ?Sized>(steps: &[Step], out: &[Term], multi: &[(usize, Vec<usize>)], srcs: &[Option<Source>], at: &P) -> Analysed {
    let mut steps = steps.to_vec();
    let (mut ordered, mut bags) = (Vec::new(), Vec::new());
    let edits = analyse::last_splits(&steps, &Analysing { at, srcs, steps: &steps });
    edit(&mut steps, edits, &mut ordered, &mut bags);
    let edits = analyse::implied_inverses(&steps, &Analysing { at, srcs, steps: &steps });
    edit(&mut steps, edits, &mut ordered, &mut bags);
    let edits = analyse::sums(&steps, out);
    edit(&mut steps, edits, &mut ordered, &mut bags);
    let edits = analyse::bags(&steps);
    edit(&mut steps, edits, &mut ordered, &mut bags);
    let mut ranges = analyse::ranges(&steps);
    let edits = analyse::ordered(&steps, &ranges, &Analysing { at, srcs, steps: &steps });
    edit(&mut steps, edits, &mut ordered, &mut bags);
    let f = Analysing { at, srcs, steps: &steps };
    for (i, r) in ranges.iter_mut().enumerate() {
        if r.is_some() && analyse::at_most_one(&steps, i, &f).is_some() {
            *r = None;
        }
    }
    let mut multi = multi.to_vec();
    for (st, r) in steps.iter().zip(&ranges) {
        if let (Step::Atom { src: Src::Full(rel) | Src::Delta(rel), keys, .. }, Some(r)) = (st, r)
            && keys.is_empty()
            && !multi.iter().any(|(m, cols)| m == rel && cols.as_slice() == [r.col])
        {
            multi.push((*rel, vec![r.col]));
        }
    }
    let probes = analyse::probes(&steps, out);
    let one: Vec<bool> = (0..steps.len()).map(|i| analyse::at_most_one(&steps, i, &f).is_some()).collect();
    let lookups = analyse::lookups(&steps, &ranges, &one, &f);
    Analysed { steps: steps.clone(), multi, ranges, ordered, bags, probes, one, lookups }
}

/// The limits of the classes a chain is for (`RuleFacts::limits`, `stage_limits`): a class's slots and steps, and a
/// witness's probes, a stage's keys and tests. The class executor's, given by its caller: exec depends on no class
/// crate.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub slots: usize,
    pub steps: usize,
    pub witness_probes: usize,
    pub stage_keys: usize,
    pub stage_tests: usize,
}

/// A fused row program as a chain over the run holds it: exec's own, with no block program.
pub type Fused = fuse::Fused<Arc<dyn vtab::Source>>;

/// The views a fused test reads (`fuse::Views`), of the inputs over the run: a view read by its own ids with no dead
/// rows, where the run's view tests are on.
struct InputViews<'a, P: ?Sized> {
    at: &'a P,
    srcs: &'a [Option<Source>],
    sw: Switches,
}

impl<P: PlanAt + ?Sized> fuse::Views for InputViews<'_, P> {
    type Src = Arc<dyn vtab::Source>;
    fn view(&self, n: usize) -> Option<fuse::View<Self::Src>> {
        let v = self.at.view(self.srcs.get(n)?.as_ref()?)?;
        (v.read_by_own() && !v.dead && self.sw.view_tests).then(|| fuse::View { src: Arc::clone(&v.src), cols: v.cols.iter().copied().collect(), eqs: v.eqs.clone() })
    }
    fn pairs(&self, src: &Self::Src, cols: [usize; 2]) -> bool {
        self.sw.keyed && src.holds_batch(cols, &[], &mut [])
    }
    fn own(&self, src: &Self::Src, col: usize) -> bool {
        src.read_own_batch(col, &[], &[], &mut [], &mut [], &mut vtab::ProbeCursor::default())
    }
}

/// What a chain reads of the run (`RuleFacts`, S4d4), for the CPU's classes: the analysed steps (`Analysed`), the head
/// and slots, each input's source (`srcs`) and the run (`at`); the fused programs, made once (`fused`).
struct Chaining<'a, P: ?Sized> {
    at: &'a P,
    a: &'a Analysed,
    out: &'a [Term],
    nslots: usize,
    srcs: &'a [Option<Source>],
    limits: Limits,
    sw: Switches,
    fused: Vec<Option<Box<Fused>>>,
}

impl<P: PlanAt + ?Sized> Chaining<'_, P> {
    fn view_at(&self, n: usize) -> Option<ViewAt> {
        self.at.view(self.srcs.get(n)?.as_ref()?)
    }

    /// Whether input `n` is a view with dead rows: no class reads it.
    fn dead_view(&self, n: usize) -> bool {
        self.view_at(n).is_some_and(|v| v.dead)
    }
}

impl<P: PlanAt + ?Sized> crate::rule::RuleFacts for Chaining<'_, P> {
    type View = Arc<dyn vtab::Source>;
    type Fused = Box<Fused>;
    fn steps(&self) -> &[Step] {
        &self.a.steps
    }
    fn out(&self) -> &[Term] {
        self.out
    }
    fn nslots(&self) -> usize {
        self.nslots
    }
    fn limits(&self) -> (usize, usize) {
        (self.limits.slots, self.limits.steps)
    }
    fn stage_limits(&self) -> (usize, usize, usize) {
        (self.limits.witness_probes, self.limits.stage_keys, self.limits.stage_tests)
    }
    fn input(&self, n: usize) -> crate::rule::InputFacts {
        crate::rule::InputFacts { view: self.view_at(n).map(|v| v.whole()) }
    }
    /// A CPU class reads an input where `probed_by` does: no view with dead rows.
    fn device_readable(&self, n: usize, _: usize) -> bool {
        !self.dead_view(n)
    }
    /// A CPU class reads no view in place: a view's atom is a plain part, and whether a CPU form reads it is its
    /// signature's.
    fn device_viewed(&self, _: usize, _: &[usize]) -> bool {
        false
    }
    /// A view with dead rows, or a component relation probed across orders of other columns than its keys': no part
    /// probes it. An input that is no view is read in its planned form, one its blocks hold or one the plan makes.
    fn probed_by(&self, i: usize) -> Result<(), &'static str> {
        let Some(Step::Atom { src, keys, .. } | Step::Scalar { src, keys, .. }) = self.a.steps.get(i) else { return Ok(()) };
        match src {
            Src::In(n) if self.dead_view(*n) => Err("a view with dead rows"),
            Src::FullMulti(_, cols) if !(cols.len() == keys.len() && cols.iter().zip(keys).all(|(&c, &(k, _))| c == k)) => Err("a probe by several orders of other columns than its keys'"),
            _ => Ok(()),
        }
    }
    /// The same relation: the same input's source, or the same component relation.
    fn back_at_extreme(&self, i: usize) -> bool {
        let same = |a: &Src, b: &Src| match (a, b) {
            (Src::In(x), Src::In(y)) => matches!((self.srcs.get(*x), self.srcs.get(*y)), (Some(Some(p)), Some(Some(q))) if p == q),
            (Src::Full(x), Src::Full(y)) => x == y,
            _ => false,
        };
        self.sw.latest && analyse::back_at_extreme(&self.a.steps, i, &same)
    }
    fn lookup(&self, i: usize) -> bool {
        self.a.lookups.get(i).copied().unwrap_or(false)
    }
    fn ranged(&self, i: usize) -> bool {
        matches!(self.a.ranges.get(i), Some(Some(_)))
    }
    fn finds(&self, i: usize) -> bool {
        self.a.probes.get(i).is_some_and(|p| p & analyse::PROBE_OUT != 0)
    }
    fn probe(&self, i: usize) -> u8 {
        self.a.probes.get(i).copied().unwrap_or(0)
    }
    fn fused_at(&self, i: usize) -> bool {
        matches!(self.fused.get(i), Some(Some(_)))
    }
    fn device_fused(&self, i: usize) -> bool {
        self.device_fused_at(i).is_some()
    }
    /// Its fused program with no test of an input and no call: the filters after its atom fused, nothing asked.
    fn device_fused_at(&self, i: usize) -> Option<Box<Fused>> {
        let f = self.fused.get(i)?.as_ref()?;
        if f.tests.is_empty() && f.calls.is_empty() {
            return Some(f.clone());
        }
        let Step::Atom { binds, .. } = &self.a.steps[i] else { return None };
        fuse::fused(binds, &self.a.steps[i + 1..], false, &[]).map(Box::new)
    }
    fn filters_fused(&self, slots: &[(usize, usize)], from: usize, stop: usize) -> Option<Box<Fused>> {
        fuse::fused(slots, &self.a.steps[from..stop], false, &[]).filter(|f| f.steps > 0).map(Box::new)
    }
    fn device_fn(&self, name: &str) -> Option<DeviceFn> {
        self.at.device_fn(name)
    }
    fn result_of(&self, name: &str) -> Option<crate::rule::Of> {
        catalogue::result_of(name)
    }
    fn path_atom_read(&self, name: &str) -> bool {
        vtab::PATH_ATOM_READS.contains(&name)
    }
}

/// A compiled spec's chain of parts over the run (the Class Executor plan, S4d4): `rule::chain` over its analysed steps
/// (`a`), its head (`out`) and slots, each input's source (`srcs`) and the run (`at`), for the CPU's classes of
/// `limits`. Its fused programs are made here (`fuse::fuse`, as setfix's `fused_tail`); no device fact is read.
pub fn chained<P: PlanAt + ?Sized>(a: &Analysed, out: &[Term], nslots: usize, srcs: &[Option<Source>], at: &P, limits: Limits) -> Result<crate::rule::Chain<Box<Fused>>, crate::rule::Refused> {
    let sw = at.switches();
    let fused = if sw.row_programs {
        fuse::fuse(&a.steps, &a.lookups, &InputViews { at, srcs, sw }).into_iter().map(|f| f.map(Box::new)).collect()
    } else {
        a.steps.iter().map(|_| None).collect()
    };
    crate::rule::chain(&Chaining { at, a, out, nslots, srcs, limits, sw, fused })
}

/// The functions' catalogue, as the compile reads it (`rule::compile::SpecFacts`): logic_core's tables, the same the
/// walk's SQL functions are registered from.
pub mod catalogue {
    use rerail_logic_core::code_rule_dsl::facts::vtab::NODE_READS;
    use rerail_logic_core::code_rule_dsl::logic::strings::{self, functions};

    use crate::rule::{Key, Of};

    /// Function `name`'s argument kinds, where it is one.
    pub fn signature(name: &str) -> Option<Vec<Of>> {
        let (_, kinds, _) = functions::signature(name)?;
        Some(kinds.iter().map(|k| match k {
            functions::Kind::Text => Of::Text,
            functions::Kind::Number => Of::Number,
        }).collect())
    }

    /// Function `name`'s result's kind, where it is one.
    pub fn result_of(name: &str) -> Option<Of> {
        let (_, _, k) = functions::signature(name)?;
        Some(if k == functions::Kind::Text { Of::Text } else { Of::Number })
    }

    /// Whether `op` is a text test.
    pub fn test_op(op: &str) -> bool {
        strings::TESTS.contains(&op)
    }

    /// Whether function `name` reads a node through the run's long-text nodes.
    pub fn node_read(name: &str) -> bool {
        NODE_READS.contains(&name)
    }

    /// Whether `eval_func` can evaluate `name` directly (not a node read, and present in the pure function catalogue).
    pub fn has_func(name: &str) -> bool {
        !node_read(name) && functions::signature(name).or_else(|| functions::native_call(name)).is_some()
    }

    /// The value returned by evaluating a pure catalogue function (`eval_func`).
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum EvalVal {
        Int(i64),
        Text(String),
    }

    /// Evaluates a pure catalogue function `name` on raw `i64` arguments (atoms for `Text` slots, integers for `Number`
    /// slots), using the exact same `functions::eval` implementation as SQL and setfix.
    pub fn eval_func<F: FnMut(i64) -> String>(name: &str, vals: &[i64], mut text_of: F) -> Option<EvalVal> {
        let (canon, kinds, _) = functions::signature(name).or_else(|| functions::native_call(name))?;
        if vals.len() != kinds.len() {
            return None;
        }
        let mut texts = Vec::new();
        let mut nums = Vec::new();
        for (&v, &k) in vals.iter().zip(kinds.iter()) {
            match k {
                functions::Kind::Text => texts.push(text_of(v)),
                functions::Kind::Number => nums.push(v),
            }
        }
        let tref: Vec<&str> = texts.iter().map(String::as_str).collect();
        match functions::eval(canon, &tref, &nums) {
            rusqlite::types::Value::Integer(n) => Some(EvalVal::Int(n)),
            rusqlite::types::Value::Text(s) => Some(EvalVal::Text(s)),
            _ => None,
        }
    }

    /// Evaluates a catalogue text test (`equals`, `prefix`, `suffix`, `contains`, `glob`, `word`, `rx`, and `i*`
    /// variants), using `strings::test`'s shared compiled matcher cache.
    pub fn eval_text_test(op: &str, s: &str, pattern: &str) -> bool {
        strings::test(op, s, pattern)
    }

    /// Function `name`'s text kept by its constants (`device_text`: the device makes its text from a text,
    /// `PlanAt::device_text`), where its first argument is a slot of text and the rest constants: the id it is kept by
    /// (`text::automata::text_functions`), given at its first ask.
    pub fn kept(name: &str, device_text: bool, args: &[Key]) -> Option<u32> {
        let (name, kinds, _) = functions::signature(name)?;
        if !device_text || !matches!(kinds.first(), Some(functions::Kind::Text)) || !matches!(args.first(), Some(Key::Slot(_))) {
            return None;
        }
        let consts: rerail_blocks::vector::Vector<i64> = args[1..].iter().map(|a| match *a {
            Key::Const(c) => Some(c),
            Key::Slot(_) => None,
        }).collect::<Option<_>>()?;
        rerail_logic_core::code_rule_dsl::text::automata::text_functions(&format!("/{name}{consts:?}"))
    }
}

/// The run's held relations as plain records, and its planning facts over them (S4d6a).
pub mod held;
/// Component/cone planning before asking executors (S4d6b).
pub mod comp;
mod order;
pub use comp::{PlannedComp, plan_component, plan_component_exec, plan_component_with_roles};
pub use order::{HeadAt, HeadOrder, WriterAt, laid_of, layout_at, listing_at, order_plan, order_plan_exec, plan_writes, writer_at};

#[cfg(test)]
mod tests;
