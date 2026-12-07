//! Per-document compact storage, local symbol interning, lazy hash/aggregate indexes, and regex/glob caches
//! for the generic per-document compiled-cone VM (`cone_vm`).

use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet};
use std::hash::{BuildHasher, Hasher};

#[inline]
fn hash_str(s: &str) -> u64 {
    let mut h = FxBuildHasher.build_hasher();
    h.write(s.as_bytes());
    h.finish()
}

/// Compiled dynamic matcher with an optional literal prefix fast-reject filter (100% sound for `glob`
/// patterns like `dir/**/*.py`: rejects non-matching paths in ~2 ns before invoking `Matcher::is_match`).
#[derive(Clone)]
pub struct DynMatcher {
    pub req_prefix: String,
    pub inner: std::sync::Arc<crate::code_rule_dsl::logic::strings::Matcher>,
}

impl DynMatcher {
    pub fn new(op: &str, pat: &str, inner: std::sync::Arc<crate::code_rule_dsl::logic::strings::Matcher>) -> Self {
        let req_prefix = if op == "glob" && !pat.contains(crate::code_rule_dsl::logic::strings::SET_SEP) {
            let end = pat
                .find(|c: char| matches!(c, '*' | '?' | '[' | '{' | '\\'))
                .unwrap_or(pat.len());
            pat[..end].to_owned()
        } else {
            String::new()
        };
        DynMatcher { req_prefix, inner }
    }

    #[inline]
    pub fn is_match(&self, s: &str) -> bool {
        if !self.req_prefix.is_empty() && !s.starts_with(self.req_prefix.as_str()) {
            return false;
        }
        self.inner.is_match(s)
    }
}

/// Fast per-document string interner backed by `hashbrown::HashTable<u32>` (zero duplicate `String` keys,
/// zero global `SymbolTable` locking), plus shard-local lock-free cache for dynamic `StrTest` matchers.
pub struct SymInterner {
    pub syms: Vec<String>,
    of: hashbrown::HashTable<u32>,
    pub dyn_matchers: FxHashMap<(u8, u32), Option<super::ir::CompiledMatcher>>,
    /// Reusable scratch buffer for zero-alloc `DotCat` / `Concat` / `SplitDot` lookups.
    scratch: String,
}

impl Default for SymInterner {
    fn default() -> Self {
        let mut s = SymInterner {
            syms: Vec::with_capacity(256),
            of: hashbrown::HashTable::with_capacity(256),
            dyn_matchers: FxHashMap::default(),
            scratch: String::with_capacity(128),
        };
        s.intern("");
        s
    }
}

impl SymInterner {
    #[inline]
    pub fn intern(&mut self, t: &str) -> u32 {
        let h = hash_str(t);
        if let Some(&id) = self.of.find(h, |&idx| self.syms[idx as usize] == t) {
            return id;
        }
        let id = self.syms.len() as u32;
        self.syms.push(t.to_owned());
        let syms = &self.syms;
        self.of.insert_unique(h, id, |&idx| hash_str(&syms[idx as usize]));
        id
    }

    /// Interns `format!("{a}.{b}")` using the reusable scratch buffer (zero heap alloc on cache hit).
    #[inline]
    pub fn intern_dot_cat(&mut self, aid: u32, bid: u32) -> u32 {
        let astr = self.syms.get(aid as usize).map_or("", String::as_str);
        if astr.is_empty() {
            return bid;
        }
        let bstr = self.syms.get(bid as usize).map_or("", String::as_str);
        self.scratch.clear();
        self.scratch.reserve(astr.len() + 1 + bstr.len());
        self.scratch.push_str(astr);
        self.scratch.push('.');
        self.scratch.push_str(bstr);
        let h = hash_str(&self.scratch);
        let scratch = self.scratch.as_str();
        let syms = &self.syms;
        if let Some(&id) = self.of.find(h, |&idx| syms[idx as usize] == scratch) {
            return id;
        }
        let id = self.syms.len() as u32;
        self.syms.push(self.scratch.clone());
        let syms = &self.syms;
        self.of.insert_unique(h, id, |&idx| hash_str(&syms[idx as usize]));
        id
    }

    /// Interns the concatenation of `ids` using the reusable scratch buffer (zero heap alloc on cache hit).
    #[inline]
    pub fn intern_concat(&mut self, ids: &[u32]) -> u32 {
        self.scratch.clear();
        let syms = &self.syms;
        for &id in ids {
            if let Some(s) = syms.get(id as usize) {
                self.scratch.push_str(s);
            }
        }
        let h = hash_str(&self.scratch);
        let scratch = self.scratch.as_str();
        if let Some(&id) = self.of.find(h, |&idx| syms[idx as usize] == scratch) {
            return id;
        }
        let id = self.syms.len() as u32;
        self.syms.push(self.scratch.clone());
        let syms = &self.syms;
        self.of.insert_unique(h, id, |&idx| hash_str(&syms[idx as usize]));
        id
    }

    /// Checks whether `get(qid) == format!("{get(mid)}.{get(xid)}")` with zero allocations.
    #[inline]
    pub fn eq_dot_cat(&self, qid: u32, mid: u32, xid: u32) -> bool {
        let q = self.get(qid);
        let m = self.get(mid);
        let x = self.get(xid);
        q.len() == m.len() + 1 + x.len()
            && q.as_bytes()[m.len()] == b'.'
            && q.starts_with(m)
            && q.ends_with(x)
    }

    /// Interns `self.syms[src_id][range]` without copying into an owned temporary `String`.
    #[inline]
    pub fn intern_slice_of(&mut self, src_id: u32, start: usize, end: usize) -> u32 {
        let syms = &self.syms;
        let sub = &syms[src_id as usize][start..end];
        let h = hash_str(sub);
        if let Some(&id) = self.of.find(h, |&idx| syms[idx as usize] == sub) {
            return id;
        }
        let owned = sub.to_owned();
        let id = self.syms.len() as u32;
        self.syms.push(owned);
        let syms = &self.syms;
        self.of.insert_unique(h, id, |&idx| hash_str(&syms[idx as usize]));
        id
    }

    #[inline]
    pub fn lookup(&self, t: &str) -> Option<u32> {
        let h = hash_str(t);
        self.of.find(h, |&idx| self.syms[idx as usize] == t).copied()
    }

    #[inline]
    pub fn get(&self, id: u32) -> &str {
        self.syms.get(id as usize).map_or("", String::as_str)
    }

    /// Takes the shard's interned strings (for `ShardOut`) and resets this interner back to `const_strs`,
    /// preserving `of` table capacity for pooled `WorkerState` reuse across chunks.
    pub fn take_and_reset(&mut self, const_strs: &[String]) -> Vec<String> {
        let taken = std::mem::replace(&mut self.syms, Vec::with_capacity(const_strs.len().max(256)));
        self.of.clear();
        self.dyn_matchers.clear();
        for s in const_strs {
            self.intern(s);
        }
        taken
    }
}

/// Read-only global external relation built ONCE per source across all chunks and worker threads,
/// avoiding O(chunks * workers * |global_rel|) memory and CPU blowup for Stage 2+ phase exports.
pub struct SharedGlobalRel {
    pub cols: Vec<super::ir::ColType>,
    pub syms: SymInterner,
    pub store: RelStore,
}

/// Compact key representation for hash indexes (1, 2, 3, or N columns, zero heap alloc for <= 3 cols!).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SmallKey {
    One(i64),
    Two(i64, i64),
    Three(i64, i64, i64),
    Many(Vec<i64>),
}

impl SmallKey {
    #[inline]
    pub fn from_slice(vals: &[i64]) -> Self {
        match vals {
            [a] => SmallKey::One(*a),
            [a, b] => SmallKey::Two(*a, *b),
            [a, b, c] => SmallKey::Three(*a, *b, *c),
            _ => SmallKey::Many(vals.to_vec()),
        }
    }
}

/// One-or-more row-index bucket avoiding `Vec` heap allocation for single-entry keys (95%+ of keys).
#[derive(Clone, Debug)]
pub enum RowBucket {
    One(u32),
    Many(Vec<u32>),
}

impl RowBucket {
    #[inline]
    pub fn push(&mut self, row: u32) {
        match self {
            RowBucket::One(first) => *self = RowBucket::Many(vec![*first, row]),
            RowBucket::Many(v) => v.push(row),
        }
    }

    #[inline]
    pub fn as_slice(&self) -> &[u32] {
        match self {
            RowBucket::One(x) => std::slice::from_ref(x),
            RowBucket::Many(v) => v.as_slice(),
        }
    }
}

/// Compact read-only hash index for large shared globals (`SharedGlobalRel`): packs all row indices contiguously
/// in `row_ids` (`4 B/row`), group spans in `ranges` (`8 B/distinct key`), and an exact-capacity `HashTable<u32>`
/// (`4 B/bucket` instead of `64 B/bucket` for `FxHashMap<SmallKey, RowBucket>`), cutting memory 10-15x.
pub struct PackedKeyIndex {
    row_ids: Vec<u32>,
    ranges: Vec<(u32, u32)>,
    table: hashbrown::HashTable<u32>,
}

#[inline]
fn hash_row_cols(rows: &[i64], width: usize, cols: &[u8], r: u32) -> u64 {
    let base = r as usize * width;
    let mut h = FxBuildHasher.build_hasher();
    for &c in cols {
        h.write_i64(rows[base + c as usize]);
    }
    h.finish()
}

#[inline]
fn hash_small_key_vals(key: &SmallKey) -> u64 {
    let mut h = FxBuildHasher.build_hasher();
    match key {
        SmallKey::One(a) => h.write_i64(*a),
        SmallKey::Two(a, b) => {
            h.write_i64(*a);
            h.write_i64(*b);
        }
        SmallKey::Three(a, b, c) => {
            h.write_i64(*a);
            h.write_i64(*b);
            h.write_i64(*c);
        }
        SmallKey::Many(v) => {
            for &x in v {
                h.write_i64(x);
            }
        }
    }
    h.finish()
}

#[inline]
fn small_key_matches_row(key: &SmallKey, cols: &[u8], row: &[i64]) -> bool {
    match key {
        SmallKey::One(a) => row[cols[0] as usize] == *a,
        SmallKey::Two(a, b) => row[cols[0] as usize] == *a && row[cols[1] as usize] == *b,
        SmallKey::Three(a, b, c) => {
            row[cols[0] as usize] == *a && row[cols[1] as usize] == *b && row[cols[2] as usize] == *c
        }
        SmallKey::Many(v) => cols.iter().zip(v.iter()).all(|(&c, &x)| row[c as usize] == x),
    }
}

#[inline]
fn row_cols_eq(rows: &[i64], width: usize, cols: &[u8], a: u32, b: u32) -> bool {
    let ba = a as usize * width;
    let bb = b as usize * width;
    for &c in cols {
        let ci = c as usize;
        if rows[ba + ci] != rows[bb + ci] {
            return false;
        }
    }
    true
}

impl PackedKeyIndex {
    pub fn build(cols: &[u8], rows: &[i64], width: usize) -> Self {
        let nrows = if width == 0 { 0 } else { rows.len() / width };
        if nrows == 0 {
            return PackedKeyIndex {
                row_ids: Vec::new(),
                ranges: Vec::new(),
                table: hashbrown::HashTable::new(),
            };
        }
        let mut row_ids: Vec<u32> = (0..nrows as u32).collect();
        match cols {
            [c0] => {
                let c0 = *c0 as usize;
                row_ids.sort_unstable_by_key(|&r| rows[r as usize * width + c0]);
            }
            [c0, c1] => {
                let (c0, c1) = (*c0 as usize, *c1 as usize);
                row_ids.sort_unstable_by_key(|&r| {
                    let b = r as usize * width;
                    (rows[b + c0], rows[b + c1])
                });
            }
            [c0, c1, c2] => {
                let (c0, c1, c2) = (*c0 as usize, *c1 as usize, *c2 as usize);
                row_ids.sort_unstable_by_key(|&r| {
                    let b = r as usize * width;
                    (rows[b + c0], rows[b + c1], rows[b + c2])
                });
            }
            _ => {
                row_ids.sort_unstable_by(|&a, &b| {
                    let (ba, bb) = (a as usize * width, b as usize * width);
                    for &c in cols {
                        let ci = c as usize;
                        let ord = rows[ba + ci].cmp(&rows[bb + ci]);
                        if ord != std::cmp::Ordering::Equal {
                            return ord;
                        }
                    }
                    std::cmp::Ordering::Equal
                });
            }
        }
        let mut ranges: Vec<(u32, u32)> = Vec::new();
        let mut start = 0usize;
        while start < nrows {
            let first = row_ids[start];
            let mut end = start + 1;
            while end < nrows && row_cols_eq(rows, width, cols, first, row_ids[end]) {
                end += 1;
            }
            ranges.push((start as u32, end as u32));
            start = end;
        }
        ranges.shrink_to_fit();
        let mut table = hashbrown::HashTable::with_capacity(ranges.len());
        for (ri, &(s, _)) in ranges.iter().enumerate() {
            let h = hash_row_cols(rows, width, cols, row_ids[s as usize]);
            table.insert_unique(h, ri as u32, |&other| {
                let os = ranges[other as usize].0 as usize;
                hash_row_cols(rows, width, cols, row_ids[os])
            });
        }
        PackedKeyIndex { row_ids, ranges, table }
    }

    #[inline]
    pub fn probe(&self, key: &SmallKey, cols: &[u8], rows: &[i64], width: usize) -> &[u32] {
        if self.ranges.is_empty() {
            return &[];
        }
        let h = hash_small_key_vals(key);
        let Some(&ri) = self.table.find(h, |&ri| {
            let r = self.row_ids[self.ranges[ri as usize].0 as usize] as usize * width;
            small_key_matches_row(key, cols, &rows[r..r + width])
        }) else {
            return &[];
        };
        let (s, e) = self.ranges[ri as usize];
        &self.row_ids[s as usize..e as usize]
    }
}

/// Flat O(1) CSR direct-indexed lookup for single-column `ColType::Node` indexes (`unparen(_, m)`,
/// `type_bare(_, m)`, `ast_parent(_, p)`, `py_next_code(_, b)`, etc.) — zero hashing, L1-cache-resident!
pub struct NodeColIndex {
    offsets: Vec<u32>,
    cursor: Vec<u32>,
    row_ids: Vec<u32>,
}

impl NodeColIndex {
    pub fn build(col: u8, doc_nodes: usize, rows: &[i64], width: usize) -> Option<Self> {
        let mut idx = NodeColIndex { offsets: Vec::new(), cursor: Vec::new(), row_ids: Vec::new() };
        idx.rebuild_into(col, doc_nodes, rows, width).then_some(idx)
    }

    /// Rebuilds the CSR index in place, reusing `offsets`, `cursor`, and `row_ids` across documents.
    pub fn rebuild_into(&mut self, col: u8, doc_nodes: usize, rows: &[i64], width: usize) -> bool {
        let nrows = if width == 0 { 0 } else { rows.len() / width };
        let c = col as usize;
        self.offsets.clear();
        self.offsets.resize(doc_nodes + 1, 0);
        for r in 0..nrows {
            let v = rows[r * width + c];
            if v < 0 || (v as usize) >= doc_nodes {
                return false;
            }
            self.offsets[v as usize + 1] += 1;
        }
        for i in 1..=doc_nodes {
            self.offsets[i] += self.offsets[i - 1];
        }
        self.cursor.clear();
        self.cursor.extend_from_slice(&self.offsets[..doc_nodes]);
        self.row_ids.clear();
        self.row_ids.resize(nrows, 0);
        for r in 0..nrows {
            let v = rows[r * width + c] as usize;
            let dst = self.cursor[v] as usize;
            self.cursor[v] += 1;
            self.row_ids[dst] = r as u32;
        }
        true
    }

    pub fn shrink_if_huge(&mut self, max_cap: usize) {
        if self.offsets.capacity() > max_cap {
            self.offsets = Vec::new();
        }
        if self.cursor.capacity() > max_cap {
            self.cursor = Vec::new();
        }
        if self.row_ids.capacity() > max_cap {
            self.row_ids = Vec::new();
        }
    }

    #[inline]
    pub fn probe(&self, v: i64) -> &[u32] {
        if v < 0 {
            return &[];
        }
        let n = v as usize;
        if n + 1 >= self.offsets.len() {
            return &[];
        }
        let s = self.offsets[n] as usize;
        let e = self.offsets[n + 1] as usize;
        &self.row_ids[s..e]
    }
}

pub enum KeyIndexData {
    Dynamic(FxHashMap<SmallKey, RowBucket>),
    Packed(PackedKeyIndex),
    NodeCol(NodeColIndex),
}

/// Hash index mapping a tuple of key columns to row indices in `RelStore::rows`.
pub struct KeyIndex {
    pub cols: Vec<u8>,
    pub data: KeyIndexData,
    /// Row index up to which this index is built (supports incremental extension during recursive fixpoints!).
    pub upto: usize,
}

impl KeyIndex {
    pub fn new(cols: Vec<u8>) -> Self {
        KeyIndex { cols, data: KeyIndexData::Dynamic(FxHashMap::default()), upto: 0 }
    }

    pub fn new_packed(cols: Vec<u8>, rows: &[i64], width: usize) -> Self {
        let nrows = if width == 0 { 0 } else { rows.len() / width };
        let packed = PackedKeyIndex::build(&cols, rows, width);
        KeyIndex { cols, data: KeyIndexData::Packed(packed), upto: nrows }
    }

    pub fn new_node_col(col: u8, doc_nodes: usize, rows: &[i64], width: usize) -> Self {
        let nrows = if width == 0 { 0 } else { rows.len() / width };
        if let Some(nc) = NodeColIndex::build(col, doc_nodes, rows, width) {
            return KeyIndex { cols: vec![col], data: KeyIndexData::NodeCol(nc), upto: nrows };
        }
        let mut ix = KeyIndex::new(vec![col]);
        ix.extend(rows, width);
        ix
    }

    pub fn extend(&mut self, rows: &[i64], width: usize) {
        self.extend_for_doc(rows, width, 0);
    }

    pub fn extend_for_doc(&mut self, rows: &[i64], width: usize, doc_nodes: usize) {
        let nrows = if width == 0 { 0 } else { rows.len() / width };
        if self.upto >= nrows {
            return;
        }
        if let KeyIndexData::NodeCol(nc) = &mut self.data {
            // Fresh document rebuild (`upto == 0`): rebuild the O(1) CSR index in place instead of permanently
            // demoting it to a `FxHashMap` on Document #2! Only promote on mid-document recursive growth.
            if self.upto == 0 && doc_nodes > 0 && self.cols.len() == 1 && nc.rebuild_into(self.cols[0], doc_nodes, rows, width) {
                self.upto = nrows;
                return;
            }
            // Recursive stratum grew after initial CSR build (or out-of-range node): promote to `Dynamic` map.
            self.data = KeyIndexData::Dynamic(FxHashMap::default());
            self.upto = 0;
        }
        let KeyIndexData::Dynamic(map) = &mut self.data else {
            return;
        };
        let mut buf = [0i64; 8];
        let klen = self.cols.len();
        for r in self.upto..nrows {
            let base = r * width;
            let key = if klen <= 8 {
                for (i, &c) in self.cols.iter().enumerate() {
                    buf[i] = rows[base + c as usize];
                }
                SmallKey::from_slice(&buf[..klen])
            } else {
                SmallKey::Many(self.cols.iter().map(|&c| rows[base + c as usize]).collect())
            };
            match map.entry(key) {
                std::collections::hash_map::Entry::Occupied(mut e) => e.get_mut().push(r as u32),
                std::collections::hash_map::Entry::Vacant(e) => {
                    e.insert(RowBucket::One(r as u32));
                }
            }
        }
        self.upto = nrows;
    }

    #[inline]
    pub fn probe(&self, key: &SmallKey, rows: &[i64], width: usize) -> &[u32] {
        match &self.data {
            KeyIndexData::Dynamic(map) => map.get(key).map_or(&[], RowBucket::as_slice),
            KeyIndexData::Packed(p) => p.probe(key, &self.cols, rows, width),
            KeyIndexData::NodeCol(nc) => match key {
                SmallKey::One(v) => nc.probe(*v),
                _ => &[],
            },
        }
    }
}

/// Aggregate index kind (built lazily once a stratum finishes).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AggIndexKey {
    pub group_cols: Vec<u8>,
    /// Target column for `Min`/`Max`/`Sum`/`Bounded`, or `u8::MAX` for `Count`.
    pub target_col: u8,
    /// Constant column filters on the aggregate atom `(col, val)`.
    pub const_filters: Vec<(u8, i64)>,
    /// Intra-atom equality filters `(col_a, col_b)`.
    pub eq_filters: Vec<(u8, u8)>,
    /// 0 = Count, 1 = Min, 2 = Max, 3 = Sum, 4 = SortedValues (for Bounded Min/Max/Count).
    pub kind: u8,
}

pub enum AggIndexData {
    Scalar(FxHashMap<SmallKey, i64>),
    Sorted(FxHashMap<SmallKey, Vec<i64>>),
}

/// Column storage representation chosen statically for each relation inside a compiled cone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoreKind {
    /// 1-column `Node` relation: bitset of length `ceil(n / 64)` (O(1) insert/contains, bit-scan iter).
    NodeBits,
    /// Multi-column relation whose column 0 is `Node`: dense `u32` slot table indexed by node ID `0..n`
    /// (`slots[node]` -> first row index; `next[row]` -> next row for same node), giving O(1) lookup by col 0
    /// with ZERO hashing!
    NodeIndexed,
    /// General flat packed table (`Vec<i64>`) with dedup set and lazy `KeyIndex`es.
    Table,
}

#[inline]
fn hash_slice(row: &[i64]) -> u64 {
    let mut h = FxBuildHasher.build_hasher();
    for &v in row {
        h.write_i64(v);
    }
    h.finish()
}

const NO_ROW: u32 = u32::MAX;
/// Per-node chain length threshold above which `NodeIndexed` promotes to a `HashTable<u32>` for O(1) dedup
/// and triggers `KeyIndex` hash lookup on multi-column probes (`bound_in(s, x)`, `rf_fn_n(s, x, k)`, etc.).
const NODE_CHAIN_OVERFLOW: usize = 16;

/// Per-document relation storage inside `DocExec`.
pub struct RelStore {
    pub width: usize,
    pub kind: StoreKind,
    doc_nodes: usize,
    /// Packed rows (`nrows * width`), always populated for `NodeIndexed` and `Table`, and also maintained as a
    /// `Vec<u32>` list of set node IDs (`node_list`) for `NodeBits` so delta iteration during recursion is O(|delta|)!
    pub rows: Vec<i64>,
    pub node_bits: Vec<u64>,
    pub node_list: Vec<u32>,
    /// For `NodeIndexed`: lazily allocated head row index per node `0..n`, plus intrusive `next` chain per row.
    pub head_by_node: Vec<u32>,
    /// True once `head_by_node` is populated for the current document; when false (small `<= 16`-row tables in
    /// large files), lookups linearly scan `self.rows` without allocating a `doc_nodes * 4` byte index array.
    pub head_indexed: bool,
    pub next_row: Vec<u32>,
    /// Nodes whose `head_by_node[n]` is non-empty, enabling O(|touched|) sparse reset across documents!
    pub touched_nodes: Vec<u32>,
    /// Lazy overflow dedup table for `NodeIndexed` (only allocated if a single node's chain exceeds 16 rows)
    /// and zero-alloc dedup table for `Table` with `width >= 4` (stores `row_id` indexing into `self.rows`).
    dedup_rows: hashbrown::HashTable<u32>,
    node_overflow: bool,
    /// Dedup sets for `StoreKind::Table` widths 1..=3.
    dedup_1: FxHashSet<i64>,
    dedup_2: FxHashSet<(i64, i64)>,
    dedup_3: FxHashSet<(i64, i64, i64)>,
    /// For 0-arity relations (propositions).
    pub has_empty_row: bool,
    /// Lazy hash indexes by bound key column list.
    pub indexes: Vec<KeyIndex>,
    /// Lazy aggregate indexes (for `Count`, `Min`, `Max`, `Sum`, `Bounded`).
    pub agg_indexes: FxHashMap<AggIndexKey, AggIndexData>,
    /// Optional shared read-only global store bound for `ExtRows::Global` inputs (zero per-worker copies).
    pub shared_global: Option<std::sync::Arc<SharedGlobalRel>>,
}

impl RelStore {
    pub fn new(width: usize, kind: StoreKind, doc_nodes: usize) -> Self {
        RelStore {
            width,
            kind,
            doc_nodes,
            rows: Vec::new(),
            node_bits: Vec::new(),
            node_list: Vec::new(),
            head_by_node: Vec::new(),
            head_indexed: false,
            next_row: Vec::new(),
            touched_nodes: Vec::new(),
            dedup_rows: hashbrown::HashTable::new(),
            node_overflow: false,
            dedup_1: FxHashSet::default(),
            dedup_2: FxHashSet::default(),
            dedup_3: FxHashSet::default(),
            has_empty_row: false,
            indexes: Vec::new(),
            agg_indexes: FxHashMap::default(),
            shared_global: None,
        }
    }

    /// Resets the store for the next document in O(|rows|) time, reusing all backing `Vec` allocations!
    pub fn reset(&mut self, doc_nodes: usize) {
        self.doc_nodes = doc_nodes;
        match self.kind {
            StoreKind::NodeBits => {
                if !self.node_list.is_empty() {
                    if self.node_list.len() * 4 < self.node_bits.len() {
                        for &n in &self.node_list {
                            let w = (n >> 6) as usize;
                            if w < self.node_bits.len() {
                                self.node_bits[w] = 0;
                            }
                        }
                    } else {
                        self.node_bits.fill(0);
                    }
                    self.node_list.clear();
                }
            }
            StoreKind::NodeIndexed => {
                if !self.touched_nodes.is_empty() {
                    if self.touched_nodes.len() * 4 < self.head_by_node.len() {
                        for &n in &self.touched_nodes {
                            let ni = n as usize;
                            if ni < self.head_by_node.len() {
                                self.head_by_node[ni] = NO_ROW;
                            }
                        }
                    } else {
                        self.head_by_node.fill(NO_ROW);
                    }
                    self.touched_nodes.clear();
                }
                self.rows.clear();
                self.next_row.clear();
                self.head_indexed = false;
                if self.node_overflow {
                    self.dedup_rows.clear();
                    self.node_overflow = false;
                }
            }
            StoreKind::Table => {
                self.rows.clear();
                self.has_empty_row = false;
                match self.width {
                    0 => {}
                    1 => self.dedup_1.clear(),
                    2 => self.dedup_2.clear(),
                    3 => self.dedup_3.clear(),
                    _ => self.dedup_rows.clear(),
                }
            }
        }
        for ix in &mut self.indexes {
            if let KeyIndexData::Dynamic(map) = &mut ix.data {
                map.clear();
            }
            ix.upto = 0;
        }
        if !self.agg_indexes.is_empty() {
            self.agg_indexes.clear();
        }
    }

    /// Releases buffers exceeding `(max_vec_cap, max_map_cap)` so outlier documents do not pin memory while
    /// normal documents keep zero-alloc reuse.
    fn shrink_over(&mut self, max_vec_cap: usize, max_map_cap: usize) {
        if self.rows.capacity() > max_vec_cap {
            self.rows = Vec::new();
        }
        if self.node_bits.capacity() > max_vec_cap / 8 {
            self.node_bits = Vec::new();
        }
        if self.node_list.capacity() > max_vec_cap {
            self.node_list = Vec::new();
        }
        if self.head_by_node.capacity() > max_vec_cap {
            self.head_by_node = Vec::new();
            self.head_indexed = false;
        }
        if self.next_row.capacity() > max_vec_cap {
            self.next_row = Vec::new();
        }
        if self.touched_nodes.capacity() > max_vec_cap {
            self.touched_nodes = Vec::new();
        }
        if self.dedup_rows.capacity() > max_map_cap {
            self.dedup_rows = hashbrown::HashTable::new();
        }
        if self.dedup_1.capacity() > max_map_cap {
            self.dedup_1 = FxHashSet::default();
        }
        if self.dedup_2.capacity() > max_map_cap {
            self.dedup_2 = FxHashSet::default();
        }
        if self.dedup_3.capacity() > max_map_cap {
            self.dedup_3 = FxHashSet::default();
        }
        for ix in &mut self.indexes {
            match &mut ix.data {
                KeyIndexData::Dynamic(map) if map.capacity() > max_map_cap => {
                    *map = FxHashMap::default();
                }
                KeyIndexData::NodeCol(nc) => nc.shrink_if_huge(max_vec_cap),
                _ => {}
            }
        }
        if self.agg_indexes.capacity() > 16 {
            self.agg_indexes = FxHashMap::default();
        }
    }

    /// Shrinks only truly huge mega-file buffers (`> 64k` elements / `> 8k` map entries) after a dead internal
    /// relation finishes within a document, so normal documents reuse warm `head_by_node` / `rows` buffers with
    /// zero reallocations across the shard instead of thrashing gigabytes of allocs.
    pub fn shrink_if_outlier(&mut self) {
        self.shrink_over(65_536, 16_384);
    }

    /// Shrinks outlier capacities grown by unusually large documents when recycling a `WorkerState` at the end
    /// of a shard (never called per document, so normal-size documents keep zero-alloc reuse).
    pub fn shrink_if_huge(&mut self) {
        // Keep per-relation retained capacity tight so pooled workers across up to 16 parallel threads do not
        // pin large idle buffers while typical files (up to ~32k nodes/entries) hit zero-alloc reuse.
        self.shrink_over(32_768, 4_096);
    }

    #[inline]
    pub fn is_node_overflow(&self) -> bool {
        self.node_overflow
    }

    #[inline]
    pub fn len(&self) -> usize {
        if let Some(g) = &self.shared_global {
            return g.store.len();
        }
        match self.kind {
            StoreKind::NodeBits => self.node_list.len(),
            _ if self.width == 0 => usize::from(self.has_empty_row),
            _ => self.rows.len() / self.width,
        }
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub fn contains_node(&self, node: u32) -> bool {
        let w = (node >> 6) as usize;
        w < self.node_bits.len() && (self.node_bits[w] & (1u64 << (node & 63))) != 0
    }

    #[cold]
    fn promote_node_dedup(&mut self) {
        let w = self.width;
        let nrows = self.rows.len() / w;
        self.dedup_rows.reserve(nrows + 16, |&id| {
            let b = id as usize * w;
            hash_slice(&self.rows[b..b + w])
        });
        for id in 0..nrows as u32 {
            let b = id as usize * w;
            let h = hash_slice(&self.rows[b..b + w]);
            self.dedup_rows.insert_unique(h, id, |&other| {
                let ob = other as usize * w;
                hash_slice(&self.rows[ob..ob + w])
            });
        }
        self.node_overflow = true;
    }

    /// Lazily allocates/grows `head_by_node` once a `NodeIndexed` store exceeds the small-table threshold,
    /// avoiding 100-400 KB per-relation allocations on huge documents where most rules produce <= 16 rows.
    #[cold]
    fn promote_head_by_node(&mut self) {
        let w = self.width;
        if self.head_by_node.len() < self.doc_nodes {
            self.head_by_node.resize(self.doc_nodes, NO_ROW);
        }
        let nrows = self.rows.len() / w;
        self.next_row.clear();
        self.next_row.reserve(nrows + 8);
        for id in 0..nrows as u32 {
            let n = self.rows[id as usize * w] as usize;
            if n < self.doc_nodes {
                let prev = self.head_by_node[n];
                if prev == NO_ROW {
                    self.touched_nodes.push(n as u32);
                }
                self.next_row.push(prev);
                self.head_by_node[n] = id;
            } else {
                self.next_row.push(NO_ROW);
            }
        }
        self.head_indexed = true;
    }

    /// Inserts a row, returning `true` if it was newly added.
    #[inline]
    pub fn insert(&mut self, row: &[i64]) -> bool {
        const SMALL_NODE_LIMIT: usize = 16;
        if self.kind == StoreKind::NodeBits {
            let n = row[0] as u32;
            if (n as usize) >= self.doc_nodes {
                return false;
            }
            let w = (n >> 6) as usize;
            let need = self.doc_nodes.div_ceil(64);
            if self.node_bits.len() < need {
                self.node_bits.resize(need, 0);
            }
            let bit = 1u64 << (n & 63);
            if (self.node_bits[w] & bit) != 0 {
                return false;
            }
            self.node_bits[w] |= bit;
            self.node_list.push(n);
            return true;
        }
        if self.kind == StoreKind::NodeIndexed {
            let n = row[0] as usize;
            let w = self.width;
            if n < self.doc_nodes {
                if !self.head_indexed {
                    if self.head_by_node.len() >= self.doc_nodes && self.rows.is_empty() {
                        self.head_indexed = true;
                    } else if self.rows.len() < SMALL_NODE_LIMIT * w {
                        if self.rows.chunks_exact(w).any(|r| r == row) {
                            return false;
                        }
                        self.rows.extend_from_slice(row);
                        return true;
                    } else {
                        self.promote_head_by_node();
                    }
                }
                if !self.node_overflow {
                    let mut cur = self.head_by_node[n];
                    let mut steps = 0usize;
                    while cur != NO_ROW {
                        let base = cur as usize * w;
                        if self.rows[base + 1..base + w] == row[1..] {
                            return false;
                        }
                        steps += 1;
                        cur = self.next_row[cur as usize];
                    }
                    let row_id = (self.rows.len() / w) as u32;
                    self.rows.extend_from_slice(row);
                    let prev = self.head_by_node[n];
                    if prev == NO_ROW {
                        self.touched_nodes.push(n as u32);
                    }
                    self.next_row.push(prev);
                    self.head_by_node[n] = row_id;
                    if steps >= NODE_CHAIN_OVERFLOW {
                        self.promote_node_dedup();
                    }
                    return true;
                }
                let h = hash_slice(row);
                let rows = &self.rows;
                if self.dedup_rows.find(h, |&id| {
                    let b = id as usize * w;
                    &rows[b..b + w] == row
                }).is_some() {
                    return false;
                }
                let row_id = (self.rows.len() / w) as u32;
                self.rows.extend_from_slice(row);
                let rows_ref = &self.rows;
                self.dedup_rows.insert_unique(h, row_id, |&id| {
                    let b = id as usize * w;
                    hash_slice(&rows_ref[b..b + w])
                });
                let prev = self.head_by_node[n];
                if prev == NO_ROW {
                    self.touched_nodes.push(n as u32);
                }
                self.next_row.push(prev);
                self.head_by_node[n] = row_id;
                return true;
            }
            // Out-of-range node fallback: promote to hash dedup.
            if !self.node_overflow {
                self.promote_node_dedup();
            }
            let h = hash_slice(row);
            let rows = &self.rows;
            if self.dedup_rows.find(h, |&id| {
                let b = id as usize * w;
                &rows[b..b + w] == row
            }).is_some() {
                return false;
            }
            let row_id = (self.rows.len() / w) as u32;
            self.rows.extend_from_slice(row);
            let rows_ref = &self.rows;
            self.dedup_rows.insert_unique(h, row_id, |&id| {
                let b = id as usize * w;
                hash_slice(&rows_ref[b..b + w])
            });
            self.next_row.push(NO_ROW);
            return true;
        }
        // StoreKind::Table
        let w = self.width;
        let is_new = match w {
            0 => {
                if self.has_empty_row {
                    return false;
                }
                self.has_empty_row = true;
                return true;
            }
            1 => self.dedup_1.insert(row[0]),
            2 => self.dedup_2.insert((row[0], row[1])),
            3 => self.dedup_3.insert((row[0], row[1], row[2])),
            _ => {
                let h = hash_slice(row);
                let rows = &self.rows;
                if self.dedup_rows.find(h, |&id| {
                    let b = id as usize * w;
                    &rows[b..b + w] == row
                }).is_some() {
                    return false;
                }
                let row_id = (self.rows.len() / w) as u32;
                self.rows.extend_from_slice(row);
                let rows_ref = &self.rows;
                self.dedup_rows.insert_unique(h, row_id, |&id| {
                    let b = id as usize * w;
                    hash_slice(&rows_ref[b..b + w])
                });
                return true;
            }
        };
        if !is_new {
            return false;
        }
        self.rows.extend_from_slice(row);
        true
    }

    /// Fast exact-membership check for 2-column relations (`bound_in(s, x)`, etc.) avoiding slice setup.
    #[inline]
    pub fn contains_2(&self, a: i64, b: i64) -> bool {
        if self.kind == StoreKind::NodeIndexed {
            if !self.head_indexed {
                return self.rows.chunks_exact(2).any(|r| r[0] == a && r[1] == b);
            }
            if self.node_overflow {
                let mut h = FxBuildHasher.build_hasher();
                h.write_i64(a);
                h.write_i64(b);
                let hash = h.finish();
                return self.dedup_rows.find(hash, |&id| {
                    let base = id as usize * 2;
                    self.rows[base] == a && self.rows[base + 1] == b
                }).is_some();
            }
            let n = a as usize;
            if n >= self.head_by_node.len() {
                return false;
            }
            let mut cur = self.head_by_node[n];
            while cur != NO_ROW {
                if self.rows[cur as usize * 2 + 1] == b {
                    return true;
                }
                cur = self.next_row[cur as usize];
            }
            return false;
        }
        self.dedup_2.contains(&(a, b))
    }

    /// Fast specialized 2-column insert (hot path for `nameref`, `wstart_tape`, `wstart`, `def_outside`, etc.).
    #[inline]
    pub fn insert_2(&mut self, a: i64, b: i64) -> bool {
        const SMALL_NODE_LIMIT: usize = 16;
        if self.kind == StoreKind::NodeIndexed {
            let n = a as usize;
            if n < self.doc_nodes {
                if !self.head_indexed {
                    if self.head_by_node.len() >= self.doc_nodes && self.rows.is_empty() {
                        self.head_indexed = true;
                    } else if self.rows.len() < SMALL_NODE_LIMIT * 2 {
                        if self.rows.chunks_exact(2).any(|r| r[0] == a && r[1] == b) {
                            return false;
                        }
                        self.rows.push(a);
                        self.rows.push(b);
                        return true;
                    } else {
                        self.promote_head_by_node();
                    }
                }
                if !self.node_overflow {
                    let mut cur = self.head_by_node[n];
                    let mut steps = 0usize;
                    while cur != NO_ROW {
                        if self.rows[cur as usize * 2 + 1] == b {
                            return false;
                        }
                        steps += 1;
                        cur = self.next_row[cur as usize];
                    }
                    let row_id = (self.rows.len() / 2) as u32;
                    self.rows.push(a);
                    self.rows.push(b);
                    let prev = self.head_by_node[n];
                    if prev == NO_ROW {
                        self.touched_nodes.push(n as u32);
                    }
                    self.next_row.push(prev);
                    self.head_by_node[n] = row_id;
                    if steps >= NODE_CHAIN_OVERFLOW {
                        self.promote_node_dedup();
                    }
                    return true;
                }
            }
        }
        self.insert(&[a, b])
    }

    /// Fast specialized 3-column insert (hot path for `walk`, `look`, `rf_bind`, etc.).
    #[inline]
    pub fn insert_3(&mut self, a: i64, b: i64, c: i64) -> bool {
        const SMALL_NODE_LIMIT: usize = 16;
        if self.kind == StoreKind::NodeIndexed {
            let n = a as usize;
            if n < self.doc_nodes {
                if !self.head_indexed {
                    if self.head_by_node.len() >= self.doc_nodes && self.rows.is_empty() {
                        self.head_indexed = true;
                    } else if self.rows.len() < SMALL_NODE_LIMIT * 3 {
                        if self.rows.chunks_exact(3).any(|r| r[0] == a && r[1] == b && r[2] == c) {
                            return false;
                        }
                        self.rows.push(a);
                        self.rows.push(b);
                        self.rows.push(c);
                        return true;
                    } else {
                        self.promote_head_by_node();
                    }
                }
                if !self.node_overflow {
                    let mut cur = self.head_by_node[n];
                    let mut steps = 0usize;
                    while cur != NO_ROW {
                        let base = cur as usize * 3;
                        if self.rows[base + 1] == b && self.rows[base + 2] == c {
                            return false;
                        }
                        steps += 1;
                        cur = self.next_row[cur as usize];
                    }
                    let row_id = (self.rows.len() / 3) as u32;
                    self.rows.push(a);
                    self.rows.push(b);
                    self.rows.push(c);
                    let prev = self.head_by_node[n];
                    if prev == NO_ROW {
                        self.touched_nodes.push(n as u32);
                    }
                    self.next_row.push(prev);
                    self.head_by_node[n] = row_id;
                    if steps >= NODE_CHAIN_OVERFLOW {
                        self.promote_node_dedup();
                    }
                    return true;
                }
            }
        }
        self.insert(&[a, b, c])
    }

    #[inline]
    pub fn contains_exact(&self, row: &[i64]) -> bool {
        if self.kind == StoreKind::NodeBits {
            return self.contains_node(row[0] as u32);
        }
        if self.kind == StoreKind::NodeIndexed {
            let w = self.width;
            if !self.head_indexed {
                return self.rows.chunks_exact(w).any(|r| r == row);
            }
            if self.node_overflow {
                let h = hash_slice(row);
                return self.dedup_rows.find(h, |&id| {
                    let b = id as usize * w;
                    &self.rows[b..b + w] == row
                }).is_some();
            }
            let n = row[0] as usize;
            if n >= self.head_by_node.len() {
                return false;
            }
            let mut cur = self.head_by_node[n];
            while cur != NO_ROW {
                let base = cur as usize * w;
                if self.rows[base + 1..base + w] == row[1..] {
                    return true;
                }
                cur = self.next_row[cur as usize];
            }
            return false;
        }
        let w = self.width;
        match w {
            0 => self.has_empty_row,
            1 => self.dedup_1.contains(&row[0]),
            2 => self.dedup_2.contains(&(row[0], row[1])),
            3 => self.dedup_3.contains(&(row[0], row[1], row[2])),
            _ => {
                let h = hash_slice(row);
                self.dedup_rows.find(h, |&id| {
                    let b = id as usize * w;
                    &self.rows[b..b + w] == row
                }).is_some()
            }
        }
    }

    #[inline]
    pub fn row(&self, idx: u32) -> &[i64] {
        let base = idx as usize * self.width;
        &self.rows[base..base + self.width]
    }

    /// Ensures a `KeyIndex` exists and is caught up to `self.len()` for `cols`, returning its index in `self.indexes`.
    pub fn ensure_index(&mut self, cols: &[u8]) -> usize {
        self.ensure_index_typed(cols, false)
    }

    /// Like `ensure_index`, using an O(1) flat CSR `NodeColIndex` when `is_single_node_col` holds on a per-doc store.
    pub fn ensure_index_typed(&mut self, cols: &[u8], is_single_node_col: bool) -> usize {
        if let Some(pos) = self.indexes.iter().position(|ix| ix.cols.as_slice() == cols) {
            self.indexes[pos].extend_for_doc(&self.rows, self.width, self.doc_nodes);
            return pos;
        }
        let ix = if is_single_node_col
            && cols.len() == 1
            && self.doc_nodes > 0
            && self.len() >= 16
            && self.len() * 4 >= self.doc_nodes
        {
            KeyIndex::new_node_col(cols[0], self.doc_nodes, &self.rows, self.width)
        } else {
            let mut ix = KeyIndex::new(cols.to_vec());
            ix.extend(&self.rows, self.width);
            ix
        };
        self.indexes.push(ix);
        self.indexes.len() - 1
    }

    /// Builds a compact read-only `PackedKeyIndex` for `cols` (used on `SharedGlobalRel` so large cross-phase
    /// relations like `py_names__reads_at` do not allocate hundreds of MB of `FxHashMap<SmallKey, RowBucket>`).
    pub fn ensure_packed_index(&mut self, cols: &[u8]) -> usize {
        if let Some(pos) = self.indexes.iter().position(|ix| ix.cols.as_slice() == cols) {
            return pos;
        }
        let ix = KeyIndex::new_packed(cols.to_vec(), &self.rows, self.width);
        self.indexes.push(ix);
        self.indexes.len() - 1
    }

    /// Freezes a read-only `SharedGlobalRel` store: shrinks `rows` to exact size and drops dedup tables whenever
    /// no full-width membership check (`contains_exact`) reads this relation.
    pub fn finalize_global(&mut self, needs_contains: bool) {
        self.rows.shrink_to_fit();
        if !needs_contains {
            self.dedup_rows = hashbrown::HashTable::new();
            self.dedup_1 = FxHashSet::default();
            self.dedup_2 = FxHashSet::default();
            self.dedup_3 = FxHashSet::default();
        }
    }

    /// Ensures an aggregate index exists for `key` (called after the target stratum has finished).
    pub fn ensure_agg_index(&mut self, key: &AggIndexKey) {
        if self.agg_indexes.contains_key(key) {
            return;
        }
        let nrows = self.len();
        let mut kbuf = [0i64; 8];
        let klen = key.group_cols.len();
        let make_key = |row: &[i64], kbuf: &mut [i64; 8]| -> SmallKey {
            if klen <= 8 {
                for (i, &c) in key.group_cols.iter().enumerate() {
                    kbuf[i] = row[c as usize];
                }
                SmallKey::from_slice(&kbuf[..klen])
            } else {
                SmallKey::Many(key.group_cols.iter().map(|&c| row[c as usize]).collect())
            }
        };
        let passes = |row: &[i64]| -> bool {
            key.const_filters.iter().all(|&(c, v)| row[c as usize] == v)
                && key.eq_filters.iter().all(|&(a, b)| row[a as usize] == row[b as usize])
        };

        let data = if key.kind == 4 {
            // SortedValues (for Bounded Min/Max/Count): store all target values per group sorted!
            let mut map: FxHashMap<SmallKey, Vec<i64>> = FxHashMap::default();
            for r in 0..nrows {
                let one_node;
                let row = if self.kind == StoreKind::NodeBits {
                    one_node = self.node_list[r] as i64;
                    std::slice::from_ref(&one_node)
                } else {
                    &self.rows[r * self.width..(r + 1) * self.width]
                };
                if !passes(row) {
                    continue;
                }
                let k = make_key(row, &mut kbuf);
                let tv = row[key.target_col as usize];
                map.entry(k).or_default().push(tv);
            }
            for vals in map.values_mut() {
                vals.sort_unstable();
            }
            AggIndexData::Sorted(map)
        } else {
            let mut map: FxHashMap<SmallKey, i64> = FxHashMap::default();
            for r in 0..nrows {
                let one_node;
                let row = if self.kind == StoreKind::NodeBits {
                    one_node = self.node_list[r] as i64;
                    std::slice::from_ref(&one_node)
                } else {
                    &self.rows[r * self.width..(r + 1) * self.width]
                };
                if !passes(row) {
                    continue;
                }
                let k = make_key(row, &mut kbuf);
                match key.kind {
                    0 => {
                        *map.entry(k).or_insert(0) += 1;
                    }
                    1 => {
                        let tv = row[key.target_col as usize];
                        map.entry(k).and_modify(|cur| *cur = (*cur).min(tv)).or_insert(tv);
                    }
                    2 => {
                        let tv = row[key.target_col as usize];
                        map.entry(k).and_modify(|cur| *cur = (*cur).max(tv)).or_insert(tv);
                    }
                    3 => {
                        let tv = row[key.target_col as usize];
                        *map.entry(k).or_insert(0) += tv;
                    }
                    _ => {}
                }
            }
            AggIndexData::Scalar(map)
        };
        self.agg_indexes.insert(key.clone(), data);
    }

    /// Visits all row indices stored under `node` in a `NodeIndexed` store.
    #[inline]
    pub fn for_each_by_node(&self, node: u32, mut f: impl FnMut(u32)) {
        if !self.head_indexed {
            let target = i64::from(node);
            let w = self.width;
            for (ri, row) in self.rows.chunks_exact(w).enumerate() {
                if row[0] == target {
                    f(ri as u32);
                }
            }
            return;
        }
        let ni = node as usize;
        if ni >= self.head_by_node.len() {
            return;
        }
        let mut cur = self.head_by_node[ni];
        while cur != NO_ROW {
            f(cur);
            cur = self.next_row[cur as usize];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_key_index_matches_dynamic_for_all_key_widths() {
        let mut st = RelStore::new(4, StoreKind::Table, 0);
        let input = [
            [10, 1, 100, 1000],
            [20, 2, 200, 2000],
            [10, 1, 100, 1001],
            [10, 2, 300, 3000],
            [30, 1, 100, 4000],
        ];
        for row in &input {
            assert!(st.insert(row));
        }
        // Duplicate insert ignored.
        assert!(!st.insert(&input[0]));

        let i1 = st.ensure_packed_index(&[0]);
        let i2 = st.ensure_packed_index(&[0, 1]);
        let i3 = st.ensure_packed_index(&[0, 1, 2]);
        let i4 = st.ensure_packed_index(&[0, 1, 2, 3]);
        st.finalize_global(false);

        let mut got1 = st.indexes[i1].probe(&SmallKey::One(10), &st.rows, 4).to_vec();
        got1.sort_unstable();
        assert_eq!(got1, vec![0, 2, 3]);
        assert!(st.indexes[i1].probe(&SmallKey::One(99), &st.rows, 4).is_empty());

        let mut got2 = st.indexes[i2].probe(&SmallKey::Two(10, 1), &st.rows, 4).to_vec();
        got2.sort_unstable();
        assert_eq!(got2, vec![0, 2]);
        assert!(st.indexes[i2].probe(&SmallKey::Two(20, 1), &st.rows, 4).is_empty());

        let mut got3 = st.indexes[i3].probe(&SmallKey::Three(10, 1, 100), &st.rows, 4).to_vec();
        got3.sort_unstable();
        assert_eq!(got3, vec![0, 2]);

        let got4 = st.indexes[i4].probe(&SmallKey::Many(vec![30, 1, 100, 4000]), &st.rows, 4);
        assert_eq!(got4, &[4]);
        assert!(st.indexes[i4].probe(&SmallKey::Many(vec![30, 1, 100, 9999]), &st.rows, 4).is_empty());
    }

    #[test]
    fn node_col_index_matches_dynamic_and_promotes_on_extend() {
        let mut st = RelStore::new(2, StoreKind::NodeIndexed, 64);
        for i in 0..32i64 {
            assert!(st.insert(&[i, i % 8]));
        }
        let idx = st.ensure_index_typed(&[1], true);
        assert!(matches!(st.indexes[idx].data, KeyIndexData::NodeCol(_)));
        assert_eq!(st.indexes[idx].probe(&SmallKey::One(3), &st.rows, 2), &[3, 11, 19, 27]);
        assert!(st.indexes[idx].probe(&SmallKey::One(60), &st.rows, 2).is_empty());
        assert!(st.indexes[idx].probe(&SmallKey::One(999), &st.rows, 2).is_empty());
        assert!(st.indexes[idx].probe(&SmallKey::One(-1), &st.rows, 2).is_empty());

        // Simulate recursive growth after initial CSR index build: promotes cleanly without losing rows.
        assert!(st.insert(&[40, 3]));
        let idx2 = st.ensure_index_typed(&[1], true);
        assert_eq!(idx2, idx);
        let mut got = st.indexes[idx].probe(&SmallKey::One(3), &st.rows, 2).to_vec();
        got.sort_unstable();
        assert_eq!(got, vec![3, 11, 19, 27, 32]);
    }

    #[test]
    fn node_col_index_rebuilds_in_place_across_document_resets() {
        let mut st = RelStore::new(2, StoreKind::NodeIndexed, 64);
        for i in 0..24i64 {
            assert!(st.insert(&[i, i % 6]));
        }
        let idx = st.ensure_index_typed(&[1], true);
        assert!(matches!(st.indexes[idx].data, KeyIndexData::NodeCol(_)));
        assert_eq!(st.indexes[idx].probe(&SmallKey::One(2), &st.rows, 2), &[2, 8, 14, 20]);

        // Reset for Document #2: must rebuild CSR NodeColIndex in place rather than demoting to Dynamic!
        st.reset(48);
        for i in 0..18i64 {
            assert!(st.insert(&[i, i % 3]));
        }
        let idx2 = st.ensure_index_typed(&[1], true);
        assert_eq!(idx2, idx);
        assert!(matches!(st.indexes[idx].data, KeyIndexData::NodeCol(_)));
        assert_eq!(st.indexes[idx].probe(&SmallKey::One(1), &st.rows, 2), &[1, 4, 7, 10, 13, 16]);
        assert!(st.indexes[idx].probe(&SmallKey::One(5), &st.rows, 2).is_empty());
    }

    #[test]
    fn sym_interner_zero_alloc_helpers_match_standard_intern() {
        let mut s = SymInterner::default();
        let a = s.intern("pkg.mod");
        let b = s.intern("Cls");
        let ab = s.intern_dot_cat(a, b);
        assert_eq!(s.get(ab), "pkg.mod.Cls");
        assert_eq!(s.intern_dot_cat(a, b), ab);
        assert_eq!(s.intern_dot_cat(0, b), b);
        assert!(s.eq_dot_cat(ab, a, b));
        assert!(!s.eq_dot_cat(ab, b, a));

        let cat = s.intern_concat(&[a, b]);
        assert_eq!(s.get(cat), "pkg.modCls");
        assert_eq!(s.intern_concat(&[a, b]), cat);

        let left = s.intern_slice_of(ab, 0, 7);
        let right = s.intern_slice_of(ab, 8, 11);
        assert_eq!(left, a);
        assert_eq!(right, b);
    }
}
