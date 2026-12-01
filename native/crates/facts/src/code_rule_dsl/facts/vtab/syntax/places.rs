//! core.rerail's places of nodes and spans (`line`, `end_line`, `col`, `docof`), read off the tape (decision 0353
//! step 3, Q216).
//!
//! A node's or a token's place is the `Loc` view's: computed from its byte span and its document's lines where it is
//! read. Only the spans `Extra` numbers (`source`, `src_line`, the comments, the regexes' matches) have rows, which
//! `Extra` writes once where it makes the spans (`LineTable::place`). A program that read a span relation made every
//! node's places as rows too before: on the M3's 300-file run, 71 MB of the batch's 150 MB block of relations, and
//! the heap that staged them. [`Places`] binds the view and the span rows as one relation: the view's rows first,
//! then the spans'.
//!
//! A lookup by id goes to the side that holds the id (`granules::is_extra`). A node's id never reaches the spans, so a
//! probe of a node's place makes no document (the made rows' probes made a node's document and every relation of its
//! group).
//!
//! The device reads it in place too (`device_view`): the view through the views' reads, the spans' rows in their
//! block, one relation to a stage (`PlacedDir`, the kernels' `vread` of a kind with `VIEW_PLACED`). Its `PlacedDir`
//! names both by reference (decision 0740), so the host, the CPU device and Metal read the same bytes.

use super::super::Source;
use rerail_blocks::vector::Vector;
use super::granules;
use std::collections::BTreeSet;
use std::sync::Arc;

/// The places core.rerail's shape reads as the `Loc` view, with rows only for `Extra`'s spans; and `text`, the `Text`
/// view's likewise (decision 0656 step 4: a node's or position's text is read off the tape, a span's is made with it).
pub(super) const NAMES: [&str; 5] = ["line", "end_line", "col", "docof", "text"];

/// A place relation: the `Loc` view's rows (`view`), then the rows of `Extra`'s spans (`spans`), numbered past them.
pub struct Places {
    view: Arc<dyn Source>,
    spans: Arc<dyn Source>,
    /// Where the device reads it, made on the first ask (`device_view`); `None` where it cannot.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    device: std::sync::OnceLock<Option<OnDevice>>,
    /// Where the host's join programs read it (`rerail_accel::gpu::shared::on_host`), made on the first ask there.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    host: std::sync::OnceLock<Option<OnHost>>,
}

/// Whether id `id` is one of `Extra`'s spans (`granules::ExtraSpan`), not a node, token or position.
fn is_span(id: i64) -> bool {
    granules::is_extra(id as u32)
}

/// The kernels' `PlacedDir`: the view's directory, the spans' relation where it lies (its block, and its
/// descriptor's offset there), and the view's rows, which the spans' follow. The directory and the block are
/// references (decision 0740): no address, the same bytes for every reader.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[repr(C)]
#[derive(Clone, Copy)]
struct PlacedDir {
    dir: u64,
    tail: u64,
    at: u32,
    rows: u32,
}

/// The kernels' `VIEW_PLACED`: a kind's bit for a placed relation, whose directory is a `PlacedDir`: past every view's
/// kind (`device_chunk::read_kind`, `VIEWS`' places).
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub const VIEW_PLACED: u32 = 256;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
const _: () = assert!(rerail_clif::view_reads::VIEWS.len() < VIEW_PLACED as usize);

/// A placed relation on the device: its `PlacedDir` (a buffer of its own: references, no rows), the buffer its reads
/// reach past the view's (the spans' block), the spans' relation held while it is read, and its relation of no
/// columns, which its indexes go in (decision 0478 step 3).
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
struct OnDevice {
    /// Held by a ledger at its address (decision 0491 step 2), as a pooled lease is: a launch that binds it holds it.
    dir: rerail_blocks::ledger::Tracked<rerail_device::device::Buffer>,
    tail: rerail_device::device::Buffer,
    _spans: crate::code_rule_dsl::facts::rows::InBlock,
    home: crate::code_rule_dsl::facts::rows::Part,
}

/// A placed relation as the host reads it: its `PlacedDir` (the same bytes as `OnDevice`'s) in memory of its own,
/// with a ledger, so a launch's table names it (decision 0740); the spans' relation held while it is read, and its
/// relation of no columns, as `OnDevice`'s.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
struct OnHost {
    dir: rerail_blocks::ledger::Tracked<Box<PlacedDir>>,
    _spans: crate::code_rule_dsl::facts::rows::InBlock,
    home: crate::code_rule_dsl::facts::rows::Part,
}

/// A placed relation whose view's rows are another directory's (`values::Layered`: a chunk's and its values'
/// documents', of `rows` rows), these spans' rows past them: its `PlacedDir`, where the join programs read it.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub(super) enum Over {
    Host(OnHost),
    Device(OnDevice),
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
impl Over {
    /// `v`, the view read through the other directory, made this placed relation's read.
    pub(super) fn apply(&self, v: &mut crate::code_rule_dsl::facts::vtab::ViewInPlace) -> Option<()> {
        match self {
            Over::Host(on) => v.dir = on.dir_ref()?,
            Over::Device(on) => {
                v.dir = on.dir_ref()?;
                v.buffers.push((*on.dir).clone());
                v.buffers.push(on.tail.clone());
            }
        }
        v.kind |= VIEW_PLACED;
        Some(())
    }
    /// Its relation of no columns, which its indexes go in, where it keeps it.
    pub(super) fn home(&self) -> crate::code_rule_dsl::facts::rows::Part {
        match self {
            Over::Host(on) => on.home.clone(),
            Over::Device(on) => on.home.clone(),
        }
    }
}

/// A placed directory's reference (decision 0740): the block its ledger names at its first byte, and its offset there.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
fn placed_ref(at: *const u8) -> Option<rerail_blocks::descriptor::Ref> {
    rerail_blocks::descriptor::of_address(at as usize)
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
impl OnHost {
    /// Its `PlacedDir`'s reference.
    fn dir_ref(&self) -> Option<rerail_blocks::descriptor::Ref> {
        placed_ref(std::ptr::from_ref::<PlacedDir>(&**self.dir).cast())
    }
}

#[cfg(any(target_os = "macos", target_os = "linux", windows))]
impl OnDevice {
    /// Its `PlacedDir`'s reference: its buffer's bytes, which the host shares.
    fn dir_ref(&self) -> Option<rerail_blocks::descriptor::Ref> {
        placed_ref(self.dir.contents().cast::<u8>().cast_const())
    }
}

/// A placed relation's relation of no columns, of `rows` rows, which its probes' indexes go in: room for as many
/// as a relation takes (`ADDED_INDEXES`, its address space; pages taken as each is written), as a view's home has,
/// so every probe's index is built there and found again (with room for one, each probe by another key built its
/// index in a home of its own, never found again).
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
fn home(rows: usize) -> Option<crate::code_rule_dsl::facts::rows::Part> {
    crate::code_rule_dsl::facts::rows::Part::for_device_indexed(0, rows, rerail_blocks::relation::ADDED_INDEXES).ok()
}

impl Places {
    /// Its spans' rows, past the view's.
    pub(super) fn spans_len(&self) -> usize {
        self.spans.len()
    }

    /// Its spans past `rows` rows of a view read through the directory `view_dir` names (a reference:
    /// `values::Layered`'s, of the chunk's documents and its values'), where the join programs here read it.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub(super) fn over(&self, view_dir: u64, rows: usize) -> Option<Over> {
        if super::device_chunk::ViewsInPlace::read_on_host() {
            self.on_host(view_dir, rows).map(Over::Host)
        } else {
            self.on_device(view_dir, rows).map(Over::Device)
        }
    }

    pub fn new(view: Arc<dyn Source>, spans: Arc<dyn Source>) -> Self {
        debug_assert_eq!(view.columns().len(), spans.columns().len());
        Places {
            view,
            spans,
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            device: std::sync::OnceLock::new(),
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            host: std::sync::OnceLock::new(),
        }
    }

    /// The view's rows: the first span row's number.
    fn first(&self) -> usize {
        self.view.len()
    }

    /// The rows of the ids `values` on `column`, each id from the side that holds it on column 0 (a node's from the
    /// view, a span's from the spans), from both on another column: `None` when a part asked cannot answer.
    fn by_side(&self, column: usize, values: &[i64], of: impl Fn(&dyn Source, &[i64]) -> Option<Vector<usize>>) -> Option<Vector<usize>> {
        let (spans, nodes): (Vec<i64>, Vec<i64>) = if column == 0 { values.iter().partition(|&&v| is_span(v)) } else { (values.to_vec(), values.to_vec()) };
        let mut rows = if nodes.is_empty() { Vector::new() } else { of(&*self.view, &nodes)? };
        if !spans.is_empty() {
            let first = self.first();
            rows.extend(of(&*self.spans, &spans)?.into_iter().map(|r| first + r));
        }
        Some(rows)
    }

    /// Both parts' rows, the spans' past the view's: `None` when either cannot answer.
    fn both(&self, of: impl Fn(&dyn Source) -> Option<Vector<usize>>) -> Option<Vector<usize>> {
        let mut rows = of(&*self.view)?;
        let spans = of(&*self.spans)?;
        if !spans.is_empty() {
            let first = self.first();
            rows.extend(spans.iter().map(|&r| first + r));
        }
        Some(rows)
    }

    /// The `PlacedDir` of the view's directory `view_dir` names (a reference) and the spans' rows where they lie, of
    /// `rows` view rows: the same bytes for every reader. `None` where the spans' rows are in no block, or past 32 bits
    /// in it (decision 0740: an offset within a block is 32 bits).
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn placed(&self, view_dir: u64, rows: usize) -> Option<(PlacedDir, crate::code_rule_dsl::facts::rows::InBlock)> {
        let spans = self.spans.in_block()?;
        let tail = rerail_blocks::descriptor::of_address(spans.facts.block.base_ptr() as usize)?;
        let at = u32::try_from(spans.at).ok()?;
        Some((PlacedDir { dir: view_dir, tail, at, rows: rows as u32 }, spans))
    }

    /// `placed` in a buffer of the device's, which a stage binds, with the spans' block's buffer its reads reach.
    /// `None` where the spans' rows are in no block, or the device has none.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn on_device(&self, view_dir: u64, rows: usize) -> Option<OnDevice> {
        let device = crate::code_rule_dsl::tape::placed::device()?;
        let (placed, spans) = self.placed(view_dir, rows)?;
        let tail = spans.facts.block.device_buffer(device).ok()?;
        let dir = rerail_device::device::alloc_uninitialized_array_sync::<u8>(device, std::mem::size_of::<PlacedDir>());
        // SAFETY: the buffer's bytes, shared with the host, `PlacedDir`'s size, read by no stage yet.
        unsafe { dir.contents().cast::<PlacedDir>().write_unaligned(placed) };
        let at = dir.contents().cast::<u8>();
        let dir = rerail_blocks::ledger::Tracked::new(dir, at, std::mem::size_of::<PlacedDir>());
        let home = home(rows + self.spans.len())?;
        Some(OnDevice { dir, tail, _spans: spans, home })
    }

    /// `placed` for the host's join programs, in memory of its own with a ledger (a launch's table names it).
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn on_host(&self, view_dir: u64, rows: usize) -> Option<OnHost> {
        let (placed, spans) = self.placed(view_dir, rows)?;
        let dir = Box::new(placed);
        let at = std::ptr::from_ref::<PlacedDir>(&dir).cast_mut().cast::<u8>();
        let dir = rerail_blocks::ledger::Tracked::new(dir, at, std::mem::size_of::<PlacedDir>());
        let home = home(rows + self.spans.len())?;
        Some(OnHost { dir, _spans: spans, home })
    }
}

impl Source for Places {
    fn syntax_batch(&self) -> Option<Arc<dyn std::any::Any + Send + Sync>> {
        self.view.syntax_batch()
    }
    fn cells(&self) -> Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Cells>> {
        self.view.cells()
    }
    /// The view read in place, its rows then the spans' where they lie (`OnDevice`). With no spans, the view's. Where
    /// the view is not read in place, none: the stage reads its rows from the host (0353 step 6's upload).
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn device_view(&self) -> Option<crate::code_rule_dsl::facts::vtab::DeviceView> {
        let mut d = self.view.device_view()?;
        if self.spans.len() == 0 {
            return Some(d);
        }
        let v = &mut d.in_place;
        // Where the join programs run on the host, the view's directory is at its host address (`device_view` of
        // the syntax source), and so is this one.
        let view_dir = v.dir_ref()?;
        if super::device_chunk::ViewsInPlace::read_on_host() {
            let on = self.host.get_or_init(|| self.on_host(view_dir, self.first())).as_ref()?;
            v.dir = on.dir_ref()?;
            v.kind |= VIEW_PLACED;
            d.rows = self.len();
            d.home = on.home.clone();
            return Some(d);
        }
        let on = self.device.get_or_init(|| self.on_device(view_dir, self.first())).as_ref()?;
        v.dir = on.dir_ref()?;
        v.kind |= VIEW_PLACED;
        v.buffers.push((*on.dir).clone());
        v.buffers.push(on.tail.clone());
        d.rows = self.len();
        d.home = on.home.clone();
        Some(d)
    }
    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }
    fn columns(&self) -> Vec<String> {
        self.view.columns()
    }
    fn len(&self) -> usize {
        self.view.len() + self.spans.len()
    }
    /// With no spans, the view's probe of several columns (`docof(n, d)`: none made for a node of another document).
    fn looks_up_columns(&self) -> bool {
        self.spans.len() == 0 && self.view.looks_up_columns()
    }
    fn lookup_columns(&self, columns: &[usize], values: &[i64]) -> Option<Vector<usize>> {
        if self.spans.len() != 0 {
            return None;
        }
        self.view.lookup_columns(columns, values)
    }
    fn estimated_len(&self) -> usize {
        self.view.estimated_len() + self.spans.estimated_len()
    }
    fn known_len(&self) -> Option<usize> {
        Some(self.view.known_len()? + self.spans.known_len()?)
    }
    fn value(&self, row: usize, column: usize) -> i64 {
        let first = self.first();
        if row < first { self.view.value(row, column) } else { self.spans.value(row - first, column) }
    }
    fn row_at(&self, row: usize, columns: &[usize], out: &mut [i64]) {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        let first = self.first();
        if row < first { self.view.row_at(row, columns, out) } else { self.spans.row_at(row - first, columns, out) }
    }
    fn for_rows(&self, columns: &[usize], each: &mut dyn FnMut(usize, &[i64])) {
        self.view.for_rows(columns, each);
        let first = self.first();
        self.spans.for_rows(columns, &mut |r, row| each(first + r, row));
    }
    fn for_rows_in(&self, range: std::ops::Range<usize>, columns: &[usize], each: &mut dyn FnMut(usize, &[i64]) -> bool) {
        let first = self.first();
        let mut going = true;
        if range.start < first {
            self.view.for_rows_in(range.start..range.end.min(first), columns, &mut |r, row| {
                going = each(r, row);
                going
            });
        }
        if going && range.end > first {
            self.spans.for_rows_in(range.start.saturating_sub(first)..range.end - first, columns, &mut |r, row| each(first + r, row));
        }
    }
    /// The view's walk of the keyed rows, then the spans': only at the keys that are `Extra` spans' ids (no node's is:
    /// `granules::is_extra`), their own keyed walk, else the rows of those keys' documents, else every span row with a
    /// key. A walk of every span row made the whole batch, every relation of every group: the cross part's count of
    /// `docof` at the exports' nodes, 85 MB of the 300-file batch at the M3's peak (ab200), though no node it was asked
    /// for is a span.
    fn for_rows_keyed(&self, column: usize, keys: &rustc_hash::FxHashSet<i64>, columns: &[usize], each: &mut dyn FnMut(usize, &[i64]) -> bool) -> bool {
        let mut going = true;
        if !self.view.for_rows_keyed(column, keys, columns, &mut |r, row| {
            going = each(r, row);
            going
        }) {
            return false;
        }
        if !going {
            return true;
        }
        let first = self.first();
        let spans: rustc_hash::FxHashSet<i64> = keys.iter().copied().filter(|&k| super::granules::is_extra(k as u32)).collect();
        if spans.is_empty() {
            return true;
        }
        if self.spans.for_rows_keyed(column, &spans, columns, &mut |r, row| each(first + r, row)) {
            return true;
        }
        let mut all = columns.to_vec();
        all.push(column);
        let k = columns.len();
        let docs: BTreeSet<u32> = spans.iter().map(|&s| rerail_blocks::located::Located(s).key()).collect();
        if let Some(rows) = self.spans.rows_of_documents(&docs) {
            let mut row = vec![0; all.len()];
            for r in rows {
                self.spans.row_at(r, &all, &mut row);
                if spans.contains(&row[k]) && !each(first + r, &row[..k]) {
                    break;
                }
            }
            return true;
        }
        self.spans.for_rows_in(0..self.spans.len(), &all, &mut |r, row| !spans.contains(&row[k]) || each(first + r, &row[..k]));
        true
    }
    fn documents_of(&self, column: usize, each: &mut dyn FnMut(usize, i64)) {
        self.view.documents_of(column, each);
        let first = self.first();
        self.spans.documents_of(column, &mut |r, d| each(first + r, d));
    }
    fn rows_of_documents(&self, docs: &BTreeSet<u32>) -> Option<Vector<usize>> {
        self.both(|s| s.rows_of_documents(docs))
    }
    fn filter_eq(&self, eqs: &[(usize, i64)]) -> Vector<u32> {
        let first = self.first() as u32;
        let mut rows = self.view.filter_eq(eqs);
        rows.extend(self.spans.filter_eq(eqs).into_iter().map(|r| r + first));
        rows
    }
    fn doc_column(&self) -> Option<usize> {
        self.view.doc_column()
    }
    fn kept_to_doc(&self, column: usize) -> bool {
        self.view.kept_to_doc(column) && self.spans.kept_to_doc(column)
    }
    fn lookup_in(&self, column: usize, values: &[i64], doc: i64) -> Option<Vector<usize>> {
        self.by_side(column, values, |s, v| s.lookup_in(column, v, doc).or_else(|| s.lookup(column, v)))
    }
    fn indexed(&self, column: usize) -> bool {
        self.view.indexed(column) && self.spans.indexed(column)
    }
    fn keys_documents(&self, column: usize) -> bool {
        self.view.keys_documents(column)
    }
    fn keys_nodes(&self, column: usize) -> bool {
        self.view.keys_nodes(column)
    }
    fn lookup_cost(&self, column: usize) -> f64 {
        self.view.lookup_cost(column).max(self.spans.lookup_cost(column))
    }
    fn estimated_matches(&self, column: usize, batch: bool) -> usize {
        // A row's id is one row, the view's or a span's.
        if column == 0 { self.view.estimated_matches(column, batch) } else { self.view.estimated_matches(column, batch) + self.spans.estimated_matches(column, batch) }
    }
    fn lookup(&self, column: usize, values: &[i64]) -> Option<Vector<usize>> {
        self.by_side(column, values, |s, v| s.lookup(column, v))
    }
    fn keys_rows(&self, column: usize) -> bool {
        column == 0 && self.view.keys_rows(0)
    }
    fn key_row(&self, column: usize, value: i64) -> Option<usize> {
        if is_span(value) {
            let first = self.first();
            return self.spans.lookup(column, &[value])?.first().map(|r| first + r);
        }
        self.view.key_row(column, value)
    }
    fn lookup_read(&self, column: usize, value: i64, columns: &[usize], each: &mut dyn FnMut(usize, &[i64])) -> bool {
        self.lookup_read_at(column, value, columns, &mut super::super::ProbeCursor::default(), each)
    }
    /// The view's matches read as found (its cursor), then the spans' (read as found, else looked up, else
    /// filtered, and read): a place relation's probe reads no row of the view a point read each. By a row's id, the
    /// side that holds it alone (`is_span`). Only the view may refuse, before any row is given; the spans always answer.
    fn lookup_read_at(&self, column: usize, value: i64, columns: &[usize], cursor: &mut super::super::ProbeCursor, each: &mut dyn FnMut(usize, &[i64])) -> bool {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        let outer = each;
        let each: &mut dyn FnMut(usize, &[i64]) = &mut |r, v| { let _caller = _kind.paused(); outer(r, v) };
        let width = columns.len();
        if width > 8 {
            return false;
        }
        let mut row = [0i64; 8];
        let routed = column == 0;
        if !(routed && is_span(value)) {
            if !self.view.lookup_read_at(column, value, columns, cursor, each) {
                let Some(rows) = self.view.lookup(column, &[value]) else { return false };
                for r in rows {
                    self.view.row_at(r, columns, &mut row[..width]);
                    each(r, &row[..width]);
                }
            }
            // A node's place is the view's read alone.
            if routed {
                return true;
            }
        }
        let first = self.first();
        if self.spans.lookup_read(column, value, columns, &mut |r, got| each(first + r, got)) {
            return true;
        }
        let rows = self.spans.lookup(column, &[value]).unwrap_or_else(|| (0..self.spans.len()).filter(|&r| self.spans.value(r, column) == value).collect());
        for r in rows {
            self.spans.row_at(r, columns, &mut row[..width]);
            each(first + r, &row[..width]);
        }
        true
    }
    /// By a row's id (decision 0706 E1): a node's or a position's place is the view's batch read; a span's is probed
    /// as one row (`found` 2).
    fn read_own_batch(&self, column: usize, values: &[i64], reads: &[usize], out: &mut [i64], found: &mut [u8], cursor: &mut super::super::ProbeCursor) -> bool {
        if column != 0 || !self.view.read_own_batch(column, values, reads, out, found, cursor) {
            return false;
        }
        for (f, &v) in found.iter_mut().zip(values) {
            if is_span(v) {
                *f = 2;
            }
        }
        true
    }
    fn made_on_lookup(&self) -> bool {
        self.spans.made_on_lookup()
    }
    fn complete_rows(&self) -> bool {
        self.spans.complete_rows()
    }
    fn expect_lookups(&self, column: usize, keys: f64) {
        self.spans.expect_lookups(column, keys);
    }
    /// Counted in an array in a block of the run's (`place_statistics`). Counted as a view's rows by `RelStats`, its counts took 48 bytes a row on the heap (`line`'s and `col`'s 49.5 MB each at the
    /// M3's 300-file peak, ab160).
    fn statistics(&self) -> Option<Vec<(String, i64, i64, i64, i64)>> {
        place_statistics(self, false)
    }
    /// `statistics`, or with its spans not made, their sample's added (`place_statistics`).
    fn estimated_statistics(&self) -> Option<Vec<(String, i64, i64, i64, i64)>> {
        place_statistics(self, true)
    }
    fn failure(&self) -> Option<String> {
        self.view.failure().or_else(|| self.spans.failure())
    }
    fn failed(&self) -> Option<String> {
        self.view.failed().or_else(|| self.spans.failed())
    }
}

/// Each read of a line, a match and a token (`facts::core::TYPED_READS`, decision 0724 step 3) bound where `out` binds
/// its node counterpart: the same relation, which answers a node's and a span's ids alike, until each type's ids are its
/// own. A program reads it by its value's type (`lowering_tail::TypedReads`).
pub fn typed<N: AsRef<str> + From<&'static str>>(out: &mut Vec<(N, Arc<dyn Source>)>) {
    for (read, _, node) in crate::code_rule_dsl::facts::core::TYPED_READS {
        if out.iter().any(|(n, _)| n.as_ref() == read) {
            continue;
        }
        if let Some(source) = out.iter().find(|(n, _)| n.as_ref() == node).map(|(_, s)| Arc::clone(s)) {
            out.push((N::from(read), source));
        }
    }
}

/// `out`'s place relations made as `Extra`'s span rows (core.rerail's shape), each bound with the `Loc` view of its
/// nodes before them: the batch makes no node's place as a row.
pub fn join<N: AsRef<str>>(out: &mut [(N, Arc<dyn Source>)], batch: &Arc<super::Batch>) {
    if batch.shape != super::Shape::Core {
        return;
    }
    for (name, place) in super::named_views(batch.shape) {
        if !NAMES.contains(&name) || !batch.made.contains(name) {
            continue;
        }
        if let Some((_, source)) = out.iter_mut().find(|(n, _)| n.as_ref() == name) {
            let view: Arc<dyn Source> = Arc::new(super::Viewed { batch: Arc::clone(batch), view: place, home: std::sync::OnceLock::new() });
            *source = Arc::new(Places::new(view, Arc::clone(source)));
        }
    }
}

/// A place relation's second column's values with each row's document (`value`, `document`), in an array in the
/// run's blocks, none on the heap: sorted, a run of one value is its postings, and within it a run of one document
/// that document's, whatever the rows' order or the values' range.
struct Pairs(rerail_blocks::vector::Vector<[i64; 2]>);

impl Pairs {
    fn new() -> Pairs {
        Pairs(crate::code_rule_dsl::facts::rows::vector_in(None, 0))
    }
    /// A row of `id` (the first column: its document is the high half) and `value`.
    fn add(&mut self, id: i64, value: i64) {
        self.0.push([value, rerail_blocks::located::Located::key_wide(id)]);
    }
    /// `(rows, distinct values, the sum of their postings' squares, that sum within each document)`.
    fn measure(mut self) -> (i64, i64, i64, i64) {
        self.0.sort_unstable();
        let (mut ndv, mut sq, mut sqd) = (0i64, 0i64, 0i64);
        for value in self.0.chunk_by(|a, b| a[0] == b[0]) {
            ndv += 1;
            sq += (value.len() * value.len()) as i64;
            for doc in value.chunk_by(|a, b| a[1] == b[1]) {
                sqd += (doc.len() * doc.len()) as i64;
            }
        }
        (self.0.len() as i64, ndv, sq, sqd)
    }
}

/// A place relation's statistics, as `syntax::measured` gives them: each column's `(name, rows, distinct values, the
/// sum of their counts' squares, that sum within each document)`. Its first column is a node or span, one row each;
/// its second counted by value (`Pairs`). Its spans' rows not made yet, the view's are counted on the tape and the
/// spans' measured on a sample of their documents (`MadeRows::sampled`), so the measure makes no document's rows (a
/// walk of the spans made the whole batch: `col`'s measure did, ab175). Rows add; the second column's values (lines,
/// columns, documents) are the view's mostly, the spans' among them, so its distinct values are the more of the two's,
/// and its postings' squares add with their cross term at its most (each value's postings in both, in proportion).
/// With its spans not made, only an estimate (`estimate`) counts them, on their sample: the exact statistics are
/// counted where the spans lie (the chunks'), and a walk of them here would make them.
fn place_statistics(p: &Places, estimate: bool) -> Option<Vec<(String, i64, i64, i64, i64)>> {
    let names = p.columns();
    // `text`'s second column is a text: counted by value, every text of the batch would be interned to measure it.
    if names.len() != 2 || names[1] == "s" {
        return None;
    }
    let mut view = Pairs::new();
    let unmade = p.spans.as_any().and_then(|a| a.downcast_ref::<super::made::MadeRows>()).is_some_and(|s| !s.is_done());
    if unmade && !estimate {
        return None;
    }
    let sampled = if unmade { p.spans.estimated_statistics() } else { None };
    p.view.for_rows(&[0, 1], &mut |_, row| view.add(row[0], row[1]));
    if sampled.is_none() {
        p.spans.for_rows(&[0, 1], &mut |_, row| view.add(row[0], row[1]));
    }
    let (rows, ndv, sq, sqd) = view.measure();
    let (r, ndv, sq, sqd) = match sampled.as_ref().and_then(|s| s.get(1)) {
        Some(&(_, s_rows, s_ndv, s_sq, s_sqd)) => {
            let cross = |a: i64, b: i64| 2 * ((a as f64) * (b as f64)).sqrt() as i64;
            (rows + s_rows, ndv.max(s_ndv), sq + s_sq + cross(sq, s_sq), sqd + s_sqd + cross(sqd, s_sqd))
        }
        None => (rows, ndv, sq, sqd),
    };
    Some(vec![(names[0].clone(), r, r, r, r), (names[1].clone(), r, ndv, sq, sqd)])
}
