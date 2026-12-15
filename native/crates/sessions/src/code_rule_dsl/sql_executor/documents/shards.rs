//! Per-family document indexes with cached subtree estimates and dense native row ids.
use rerail_blocks::located::Located;
use rerail_blocks::vector::Vector;
use super::{
    tree::{Link, Measure, Node},
    *,
};
use std::sync::OnceLock;

#[derive(Clone, Default)]
struct Column {
    single: usize,
    batch: usize,
    max_single: usize,
    max_batch: usize,
    no_index: usize,
    no_range: usize,
    no_doc: usize,
}
#[derive(Clone, Default)]
pub(super) struct Stats {
    rows: usize,
    estimate: usize,
    lazy: usize,
    columns: Vec<Column>,
}
impl Stats {
    fn of(s: &dyn Source) -> Self {
        let lazy = usize::from(s.made_on_lookup());
        Self {
            rows: if lazy == 0 { s.len() } else { 0 },
            estimate: s.estimated_len(),
            lazy,
            columns: (0..s.columns().len())
                .map(|c| {
                    let (single, batch) =
                        (s.estimated_matches(c, false), s.estimated_matches(c, true));
                    Column {
                        single,
                        batch,
                        max_single: single,
                        max_batch: batch,
                        no_index: usize::from(!s.indexed(c)),
                        no_range: usize::from(s.range_indexed(c).is_none()),
                        no_doc: usize::from(!s.kept_to_doc(c)),
                    }
                })
                .collect(),
        }
    }
    fn add(&mut self, other: &Self) {
        self.rows += other.rows;
        self.estimate += other.estimate;
        self.lazy += other.lazy;
        for (a, b) in self.columns.iter_mut().zip(&other.columns) {
            a.single += b.single;
            a.batch += b.batch;
            a.max_single = a.max_single.max(b.max_single);
            a.max_batch = a.max_batch.max(b.max_batch);
            a.no_index += b.no_index;
            a.no_range += b.no_range;
            a.no_doc += b.no_doc;
        }
    }
}
#[derive(Clone)]
pub(super) struct Part {
    source: Arc<dyn Source>,
    stats: Stats,
    at: Locate,
}
impl Part {
    fn new(key: u32, source: Arc<dyn Source>, cells: Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Cells>>) -> Self {
        Self { stats: Stats::of(source.as_ref()), at: Locate::new(key, source.as_ref(), cells), source }
    }
    #[inline]
    fn out(&self, v: i64) -> i64 {
        self.at.out(v)
    }
    #[inline]
    fn cell(&self, v: i64) -> i64 {
        self.at.cell(v)
    }
    #[allow(clippy::type_complexity)]
    fn bounds(&self, k: u32, lo: Option<(i64, bool)>, hi: Option<(i64, bool)>) -> Option<(Option<(i64, bool)>, Option<(i64, bool)>)> {
        self.at.bounds(k, lo, hi)
    }
}
/// How a document's rows' nodes leave its part, and come back: its batch's cells are its own (decision 0724 §9), so a
/// node leaves located, its document's key above its tape position, and a located node is read back as its cell.
#[derive(Clone)]
pub(super) struct Locate {
    /// Its batch's cells (`Source::cells`).
    cells: Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Cells>>,
    /// Its document's key above 0 and its nodes' cells `[first, past)` (`Cells::range`): a cell of its own document
    /// is located with no search of the batch's directory, a guest's through `cells`.
    own: Option<(i64, i64, i64)>,
}
impl Locate {
    /// Document `key`'s, of `source`'s cells or else `cells`.
    pub(super) fn new(key: u32, source: &dyn Source, cells: Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Cells>>) -> Self {
        let cells = source.cells().or(cells);
        let own = cells.as_ref().and_then(|c| c.range(i64::from(key))).map(|[first, past]| (Located::new(key, 0).0, first, past));
        Self { cells, own }
    }
    /// Node `v` as it leaves the part: located.
    #[inline]
    fn out(&self, v: i64) -> i64 {
        match self.own {
            Some((high, first, past)) if (first..past).contains(&v) => high | (v - first),
            _ => self.cells.as_ref().map_or(v, |cells| cells.located(v)),
        }
    }
    /// A located node `v` as the part's rows hold it: its cell (`out`'s inverse); any other value as it is.
    #[inline]
    fn cell(&self, v: i64) -> i64 {
        match self.own {
            Some((high, first, past)) if Located::key_wide(v) == Located::key_wide(high) && first + i64::from(Located(v).low()) < past => first + i64::from(Located(v).low()),
            _ => self.cells.as_ref().map_or(v, |cells| cells.cell_of(v)),
        }
    }
    /// `source`'s rows as they leave the part, the columns in `nodes` (a bit a column, `node_columns`) located.
    pub(super) fn rows_out(&self, source: &dyn Source, nodes: u64) -> BTreeSet<Vector<i64>> {
        let width = source.columns().len();
        (0..source.len())
            .map(|r| (0..width).map(|c| if c < 64 && nodes >> c & 1 != 0 { self.out(source.value(r, c)) } else { source.value(r, c) }).collect())
            .collect()
    }
    /// Range bounds `lo`, `hi` of a node column as the part's cells, its document's key `k`: `None` where no node of
    /// it is in the range. A located bound of an earlier document (a later one's for `hi`) leaves its side open.
    #[allow(clippy::type_complexity)]
    fn bounds(&self, k: u32, lo: Option<(i64, bool)>, hi: Option<(i64, bool)>) -> Option<(Option<(i64, bool)>, Option<(i64, bool)>)> {
        if self.cells.is_none() {
            // Rows of no batch's cells: their nodes are as they leave.
            return Some((lo, hi));
        }
        let own = |b: Option<(i64, bool)>, low: bool| -> Option<Option<(i64, bool)>> {
            let Some((v, inclusive)) = b else { return Some(None) };
            let cell = self.cell(v);
            if !rerail_blocks::located::is_located(cell) {
                return Some(Some((cell, inclusive)));
            }
            match rerail_blocks::located::Located::key_wide(cell).cmp(&i64::from(k)) {
                std::cmp::Ordering::Less => low.then_some(None),
                std::cmp::Ordering::Greater => (!low).then_some(None),
                // Past its document's cells.
                std::cmp::Ordering::Equal => (!low).then_some(None),
            }
        };
        Some((own(lo, true)?, own(hi, false)?))
    }
}
impl Measure<u32> for Part {
    type Summary = Stats;
    fn measure(&self, _: &u32, left: Option<&Stats>, right: Option<&Stats>) -> Stats {
        let mut s = self.stats.clone();
        if let Some(l) = left {
            s.add(l)
        }
        if let Some(r) = right {
            s.add(r)
        }
        s
    }
}
type Tree = Node<u32, Arc<Part>>;
impl Measure<u32> for Arc<Part> {
    type Summary = Stats;
    fn measure(&self, key: &u32, left: Option<&Stats>, right: Option<&Stats>) -> Stats {
        self.as_ref().measure(key, left, right)
    }
}
struct Scan {
    start: usize,
    end: usize,
    part: Arc<Part>,
}
struct Probes {
    ids: HashMap<(u32, usize), usize>,
    rows: Vec<(Arc<Part>, usize)>,
}
const PROBE: usize = 1usize << 31;
// Native producer schemas identify these columns as locations or document ids. A numeric
// range index alone does not identify a node column (literal values and ordinals have one too).
fn domains(name: &str) -> (&'static [usize], &'static [usize]) {
    match name {
        "node" => (&[1], &[0]),
        "core_node" => (&[2], &[0]),
        "child" | "within" | "span_within" | "next_sibling" | "def_unit" => (&[0, 1], &[]),
        "field" => (&[0, 2], &[]),
        "tape" => (&[0, 1], &[]),
        "docof" => (&[0], &[1]),
        "py_call" => (&[1, 2], &[0]),
        "py_call_site" | "py_attribute" => (&[1, 2, 3], &[0]),
        "py_exec_context" => (&[1, 2], &[0]),
        "py_call_arg" => (&[1, 2, 4, 6], &[0]),
        // Guests belong to the host file's shard. A guest id can identify a different document.
        "sub_tape" => (&[0], &[]),
        "host_node" => (&[1], &[]),
        // Decision 0431: a string's parsed nodes are its file's rows.
        "guest_of" | "guest_place" => (&[1], &[]),
        "str_part" | "str_part_word" => (&[0, 3], &[]),
        "doc" | "pkg" | "unpackaged" | "tape_error" | "path_part" | "file_name" | "source" | "src_line" | "split_line"
        | "lf_line" | "clone_line" | "line_count" | "syntax_error" | "doc_grammar" | "doc_role" | "tape_of" => (&[], &[0]),
        // A program's document underneath is its file's shard's.
        "rr_program" => (&[], &[1]),
        "name" | "text" | "str" | "strprefix" | "comment" | "value" | "static_value" | "static_value_type_of" | "value_type_of" | "rr_value_lit" | "intval"
        | "op" | "op_t" | "op_at" | "line" | "end_line" | "col" | "visit_index" | "ast_depth" | "node_order"
        | "tree_digest" | "def_digest" | "spread" | "str_part_start" | "structural_before" | "structural_after" => (&[0], &[]),
        "first_token" | "last_token" | "token_before" | "token_after" | "end_point" => (&[0, 1], &[]),
        _ => (&[], &[]),
    }
}
/// Whether column `c` (`column`) of a native relation holds nodes: located as its rows leave their files' batches
/// (decision 0724 §9), and a family's lookup on it probes the one shard its value names. The producers' schemas above,
/// and every column a base relation declares a node.
pub fn located_column(name: &str, c: usize, column: &str) -> bool {
    domains(name).0.contains(&c) || rerail_rr::code_rule_dsl::logic::rr::place_type::base_node_column(name, c, column)
}
/// Relation `name`'s columns that hold nodes, a bit a column: its place columns (`located_column`, the one definition)
/// and the columns its batch makes nodes of the row's document (`syntax::source_node_columns`). A node leaves its part
/// located (`Locate::out`).
pub fn node_columns(name: &str, source: &dyn Source) -> u64 {
    let made = crate::code_rule_dsl::facts::vtab::syntax::source_node_columns(name, source);
    let placed = source.columns().iter().enumerate().filter(|(c, column)| located_column(name, *c, column)).map(|(c, _)| c).collect::<Vec<_>>();
    placed.iter().chain(&made).filter(|&&c| c < 64).fold(0, |bits, &c| bits | 1 << c)
}
pub(super) struct Family {
    root: Link<u32, Arc<Part>>,
    empty: Arc<dyn Source>,
    columns: Vec<String>,
    doc: Option<usize>,
    name: Arc<str>,
    /// Its node columns (`node_columns`): its template's and each part's (a batch of no documents names fewer).
    nodes: u64,
    locations: Vec<usize>,
    documents: &'static [usize],
    scan: OnceLock<Vec<Scan>>,
    probes: parking_lot::Mutex<Probes>,
}
impl Family {
    pub fn empty(name: &str, source: Arc<dyn Source>) -> Self {
        let columns = source.columns();
        let locations = columns.iter().enumerate().filter(|(c, column)| located_column(name, *c, column)).map(|(c, _)| c).collect();
        let documents = domains(name).1;
        Self {
            columns,
            doc: source.doc_column(),
            nodes: node_columns(name, source.as_ref()),
            name: name.into(),
            locations,
            documents,
            empty: source,
            root: None,
            scan: OnceLock::new(),
            probes: parking_lot::Mutex::new(Probes {
                ids: HashMap::new(),
                rows: vec![],
            }),
        }
    }
    /// Its node columns (`node_columns`), a bit a column.
    pub fn nodes(&self) -> u64 {
        self.nodes
    }
    pub fn changed(
        &self,
        changes: &[(u32, Option<(Arc<dyn Source>, Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Cells>>)>)],
        work: &mut usize,
    ) -> Option<Self> {
        let mut root = self.root.clone();
        let mut nodes = self.nodes;
        for (key, source) in changes {
            if let Some((source, _)) = source {
                nodes |= node_columns(&self.name, source.as_ref());
            }
            let part = source
                .as_ref()
                .map(|(source, cells)| Arc::new(Part::new(*key, source.clone(), cells.clone())))
                .filter(|p| p.stats.lazy != 0 || p.stats.rows != 0);
            if part.is_some() || Tree::get(&root, key).is_some() {
                root = Tree::set(&root, *key, part, work)
            }
        }
        let same = match (&self.root, &root) {
            (None, None) => true,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        };
        if same {
            return None;
        }
        Some(Self {
            root,
            empty: self.empty.clone(),
            columns: self.columns.clone(),
            doc: self.doc,
            name: self.name.clone(),
            nodes,
            locations: self.locations.clone(),
            documents: self.documents,
            scan: OnceLock::new(),
            probes: parking_lot::Mutex::new(Probes {
                ids: HashMap::new(),
                rows: vec![],
            }),
        })
    }
    fn stats(&self) -> Option<&Stats> {
        self.root.as_ref().map(|n| &n.summary)
    }
    #[inline]
    fn is_node(&self, c: usize) -> bool {
        c < 64 && self.nodes >> c & 1 != 0
    }
    fn lazy(&self) -> bool {
        self.stats().is_some_and(|s| s.lazy > 0)
    }
    fn scan(&self) -> &[Scan] {
        self.scan.get_or_init(|| {
            let mut rows = vec![];
            let mut start = 0;
            Tree::visit(&self.root, &mut |n| {
                let end = start + n.value.source.len();
                rows.push(Scan {
                    start,
                    end,
                    part: n.value.clone(),
                });
                start = end;
            });
            rows
        })
    }
    fn probe(&self, key: u32, part: &Arc<Part>, base: usize, row: usize) -> usize {
        if !self.lazy() {
            return base + row;
        }
        let mut p = self.probes.lock();
        let id = if let Some(&id) = p.ids.get(&(key, row)) {
            id
        } else {
            let id = p.rows.len();
            assert!(id < PROBE);
            p.rows.push((part.clone(), row));
            p.ids.insert((key, row), id);
            id
        };
        PROBE | id
    }
    fn visit(
        root: &Link<u32, Arc<Part>>,
        base: usize,
        lo: u32,
        hi: u32,
        f: &mut impl FnMut(u32, &Arc<Part>, usize),
    ) {
        if let Some(n) = root {
            if n.key >= lo {
                Self::visit(&n.left, base, lo, hi, f);
            }
            let at = base + n.left.as_ref().map_or(0, |n| n.summary.rows);
            if n.key >= lo && n.key <= hi {
                f(n.key, &n.value, at);
            }
            if n.key <= hi {
                Self::visit(&n.right, at + n.value.stats.rows, lo, hi, f);
            }
        }
    }
    fn get(&self, key: u32) -> Option<(&Arc<Part>, usize)> {
        let mut node = self.root.as_deref();
        let mut base = 0;
        while let Some(n) = node {
            let left = n.left.as_ref().map_or(0, |n| n.summary.rows);
            match key.cmp(&n.key) {
                std::cmp::Ordering::Equal => return Some((&n.value, base + left)),
                std::cmp::Ordering::Less => node = n.left.as_deref(),
                std::cmp::Ordering::Greater => {
                    base += left + n.value.stats.rows;
                    node = n.right.as_deref()
                }
            }
        }
        None
    }
    fn collect(&self, probe: impl Fn(&Part) -> Option<rerail_blocks::vector::Vector<usize>>) -> Option<rerail_blocks::vector::Vector<usize>> {
        self.collect_in(0, u32::MAX, probe)
    }
    fn collect_in(
        &self,
        lo: u32,
        hi: u32,
        probe: impl Fn(&Part) -> Option<rerail_blocks::vector::Vector<usize>>,
    ) -> Option<rerail_blocks::vector::Vector<usize>> {
        let mut rows = rerail_blocks::vector![];
        let mut indexed = true;
        Self::visit(
            &self.root,
            0,
            lo,
            hi,
            &mut |key, p, base| match probe(p) {
                Some(found) => rows.extend(found.into_iter().map(|r| self.probe(key, p, base, r))),
                None => indexed = false,
            },
        );
        indexed.then_some(rows)
    }
}
impl Source for Family {
    /// Its parts' runs, part after part in its tree's order, each as its part's source lays them.
    fn laid(&self) -> rerail_blocks::order::Laid {
        let mut l = rerail_blocks::order::Laid::no_rows();
        Tree::visit(&self.root, &mut |n| l.extend(&n.value.source.laid()));
        l
    }
    fn revision(&self)->Option<u64> {Some(0)}
    fn columns(&self) -> Vec<String> {
        self.columns.clone()
    }
    fn len(&self) -> usize {
        if self.lazy() {
            self.scan().last().map_or(0, |s| s.end)
        } else {
            self.stats().map_or(0, |s| s.rows)
        }
    }
    fn estimated_len(&self) -> usize {
        self.stats().map_or(0, |s| s.estimate)
    }
    fn estimated_matches(&self, c: usize, b: bool) -> usize {
        self.stats().map_or(0, |s| {
            let x = &s.columns[c];
            // A bound location or document routes to a shard. Summing all shards here can
            // make the planner choose a broad kind scan instead of that point probe.
            let routed =
                self.doc == Some(c) || self.locations.contains(&c) || self.documents.contains(&c);
            match (routed, b) {
                (true, true) => x.max_batch,
                (true, false) => x.max_single,
                (false, true) => x.batch,
                (false, false) => x.single,
            }
        })
    }
    fn indexed(&self, c: usize) -> bool {
        self.stats()
            .map_or_else(|| self.empty.indexed(c), |s| s.columns[c].no_index == 0)
    }
    /// Where every shard's is, for SQL's plan; no range lookup (`range_lookup`'s `None`): read as a scan, in row
    /// order.
    fn range_indexed(&self, c: usize) -> Option<crate::code_rule_dsl::facts::vtab::RangeListing> {
        let indexed = self.stats().map_or_else(
            || self.empty.range_indexed(c).is_some(),
            |s| s.columns[c].no_range == 0,
        );
        indexed.then_some(crate::code_rule_dsl::facts::vtab::RangeListing::Rows)
    }
    fn made_on_lookup(&self) -> bool {
        self.lazy()
    }
    fn doc_column(&self) -> Option<usize> {
        self.doc
    }
    fn kept_to_doc(&self, c: usize) -> bool {
        self.stats().is_some_and(|s| s.columns[c].no_doc == 0)
    }
    fn lookup(&self, c: usize, values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
        let location = self.locations.contains(&c);
        let document = self.documents.contains(&c) || self.doc == Some(c);
        if (location || document) && values.iter().all(|&v| v >= 0) {
            let mut rows = rerail_blocks::vector![];
            for &v in values {
                let encoded = if location { rerail_blocks::located::Located::key_wide(v) } else { v };
                if let Ok(key) = u32::try_from(encoded)
                    && let Some((p, base)) = self.get(key) {
                        let v = if location { p.cell(v) } else { v };
                        rows.extend(
                            p.source
                                .lookup(c, &[v])?
                                .into_iter()
                                .map(|r| self.probe(key, p, base, r)),
                        )
                    }
            }
            Some(rows)
        } else if self.is_node(c) {
            // A node column no document routes (a guest's node may be in its host's part): each part's own cells.
            self.collect(|p| {
                let cells: Vec<i64> = values.iter().map(|&v| p.cell(v)).collect(); // A probe's keys
                p.source.lookup(c, &cells)
            })
        } else {
            self.collect(|p| p.source.lookup(c, values))
        }
    }
    fn lookup_in(&self, c: usize, values: &[i64], doc: i64) -> Option<rerail_blocks::vector::Vector<usize>> {
        let Ok(key) = u32::try_from(doc) else {
            return Some(rerail_blocks::vector![]);
        };
        let Some((p, base)) = self.get(key) else {
            return Some(rerail_blocks::vector![]);
        };
        let cells: Vec<i64>;
        let values = if self.is_node(c) {
            cells = values.iter().map(|&v| p.cell(v)).collect(); // A probe's keys
            &cells[..]
        } else {
            values
        };
        Some(
            p.source
                .lookup_in(c, values, doc)?
                .into_iter()
                .map(|r| self.probe(key, p, base, r))
                .collect(),
        )
    }
    fn range_lookup(
        &self,
        c: usize,
        lo: Option<(i64, bool)>,
        hi: Option<(i64, bool)>,
    ) -> Option<rerail_blocks::vector::Vector<usize>> {
        let location = self.locations.contains(&c);
        let document = self.documents.contains(&c) || self.doc == Some(c);
        let (mut lower, mut upper) = (0, i64::from(u32::MAX));
        if (location || document)
            && lo.is_some_and(|(v, _)| v >= 0)
            && hi.is_none_or(|(v, _)| v >= 0)
        {
            let key = |v: i64| if location { rerail_blocks::located::Located::key_wide(v) } else { v };
            lower = key(lo.unwrap().0);
            if lower > i64::from(u32::MAX) {
                return Some(rerail_blocks::vector![]);
            }
            upper = hi.map_or(upper, |(v, _)| key(v)).min(upper);
            if !location {
                return self.collect_in(lower as u32, upper as u32, |p| p.source.range_lookup(c, lo, hi));
            }
        }
        if !self.is_node(c) {
            return self.collect(|p| p.source.range_lookup(c, lo, hi));
        }
        // A part's bounds are its own cells (`Part::bounds`), its parts past the range's none.
        let mut rows = rerail_blocks::vector![];
        let mut indexed = true;
        Self::visit(&self.root, 0, lower as u32, upper as u32, &mut |k, p, base| {
            let Some((lo, hi)) = p.bounds(k, lo, hi) else { return };
            match p.source.range_lookup(c, lo, hi) {
                Some(found) => rows.extend(found.into_iter().map(|r| self.probe(k, p, base, r))),
                None => indexed = false,
            }
        });
        indexed.then_some(rows)
    }
    fn value(&self, r: usize, c: usize) -> i64 {
        let located = self.is_node(c);
        let out = |part: &Part, v: i64| if located { part.out(v) } else { v };
        if self.lazy() {
            if r & PROBE != 0 {
                let p = self.probes.lock();
                let (part, row) = &p.rows[r & !PROBE];
                return out(part, part.source.value(*row, c));
            }
            let scan = self.scan();
            let i = scan.partition_point(|s| s.end <= r);
            return out(&scan[i].part, scan[i].part.source.value(r - scan[i].start, c));
        }
        let mut node = self.root.as_deref().expect("row in nonempty family");
        let mut r = r;
        loop {
            let left = node.left.as_ref().map_or(0, |n| n.summary.rows);
            if r < left {
                node = node.left.as_deref().unwrap()
            } else if r < left + node.value.stats.rows {
                return out(&node.value, node.value.source.value(r - left, c));
            } else {
                r -= left + node.value.stats.rows;
                node = node.right.as_deref().unwrap()
            }
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Counted {
        row: Vector<i64>,
        probes: Arc<AtomicUsize>,
    }
    impl Source for Counted {
        fn laid(&self) -> rerail_blocks::order::Laid {
            rerail_blocks::order::Laid::one(1, rerail_blocks::order::Order::every(self.row.len()))
        }
        fn columns(&self) -> Vec<String> {
            (0..self.row.len()).map(|i| format!("c{i}")).collect()
        }
        fn len(&self) -> usize {
            1
        }
        fn estimated_matches(&self, _: usize, _: bool) -> usize {
            1
        }
        fn indexed(&self, _: usize) -> bool {
            true
        }
        fn range_indexed(&self, _: usize) -> Option<crate::code_rule_dsl::facts::vtab::RangeListing> {
            Some(crate::code_rule_dsl::facts::vtab::RangeListing::Rows)
        }
        fn range_lookup(
            &self,
            c: usize,
            lo: Option<(i64, bool)>,
            hi: Option<(i64, bool)>,
        ) -> Option<rerail_blocks::vector::Vector<usize>> {
            self.probes.fetch_add(1, Ordering::Relaxed);
            let v = self.row[c];
            Some(
                if lo.is_none_or(|(b, inclusive)| v > b || inclusive && v == b)
                    && hi.is_none_or(|(b, inclusive)| v < b || inclusive && v == b)
                {
                    rerail_blocks::vector![0]
                } else {
                    rerail_blocks::vector![]
                },
            )
        }
        fn lookup(&self, c: usize, values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
            self.probes.fetch_add(1, Ordering::Relaxed);
            Some(if values.contains(&self.row[c]) {
                rerail_blocks::vector![0]
            } else {
                rerail_blocks::vector![]
            })
        }
        fn value(&self, _: usize, c: usize) -> i64 {
            self.row[c]
        }
    }

    #[test]
    fn python_locations_probe_one_shard_and_sentinels_keep_all_matches() {
        for count in [10, 1000] {
            for (name, width, locations) in [
                ("py_call", 3, vec![1, 2]),
                ("py_call_site", 4, vec![1, 2, 3]),
                ("py_exec_context", 4, vec![1, 2]),
                ("py_call_arg", 7, vec![1, 2, 4, 6]),
                ("py_attribute", 4, vec![1, 2, 3]),
            ] {
                let probes = Arc::new(AtomicUsize::new(0));
                let make = |d: u32| {
                    let mut row = rerail_blocks::vector![7; width];
                    row[0] = i64::from(d);
                    for &c in &locations {
                        row[c] = (i64::from(d) << 32) | 1;
                    }
                    // Missing keyword/owner/ref are valid sentinel lookups in every file.
                    if let Some(&c) = locations.last() {
                        row[c] = -1;
                    }
                    Arc::new(Counted {
                        row,
                        probes: probes.clone(),
                    }) as Arc<dyn Source>
                };
                let family = Family::empty(name, make(0));
                let updates = (1..=count).map(|d| (d, Some((make(d), None)))).collect::<Vec<_>>();
                let family = family.changed(&updates, &mut 0).unwrap();
                for &c in &locations {
                    assert_eq!(
                        family.estimated_matches(c, false),
                        1,
                        "{name}[{c}] estimate"
                    );
                    probes.store(0, Ordering::Relaxed);
                    let rows = family.lookup(c, &[(5i64 << 32) | 1]).unwrap();
                    assert_eq!(
                        probes.load(Ordering::Relaxed),
                        1,
                        "{name}[{c}], {count} files"
                    );
                    assert!(rows.iter().all(|&r| family.value(r, 0) == 5));
                    probes.store(0, Ordering::Relaxed);
                    let rows = family
                        .range_lookup(c, Some((5i64 << 32, true)), Some(((6i64 << 32) - 1, true)))
                        .unwrap();
                    assert_eq!(probes.load(Ordering::Relaxed), 1, "{name}[{c}] range");
                    assert!(rows.iter().all(|&r| family.value(r, 0) == 5));
                }
                let sentinel = *locations.last().unwrap();
                probes.store(0, Ordering::Relaxed);
                assert_eq!(
                    family.lookup(sentinel, &[-1]).unwrap().len(),
                    count as usize
                );
                assert_eq!(probes.load(Ordering::Relaxed), count as usize);
                // Document keys and node ids select the same shard through different encodings.
                probes.store(0, Ordering::Relaxed);
                assert_eq!(family.lookup(0, &[5]).unwrap().len(), 1);
                assert_eq!(probes.load(Ordering::Relaxed), 1);
            }
        }
    }
}
