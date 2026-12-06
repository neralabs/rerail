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

/// Fast per-document string interner backed by `hashbrown::HashTable<u32>` (zero duplicate `String` keys,
/// zero global `SymbolTable` locking).
pub struct SymInterner {
    pub syms: Vec<String>,
    of: hashbrown::HashTable<u32>,
}

impl Default for SymInterner {
    fn default() -> Self {
        let mut s = SymInterner { syms: Vec::with_capacity(256), of: hashbrown::HashTable::with_capacity(256) };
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

    #[inline]
    pub fn lookup(&self, t: &str) -> Option<u32> {
        let h = hash_str(t);
        self.of.find(h, |&idx| self.syms[idx as usize] == t).copied()
    }

    #[inline]
    pub fn get(&self, id: u32) -> &str {
        self.syms.get(id as usize).map_or("", String::as_str)
    }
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

/// Hash index mapping a tuple of key columns to row indices in `RelStore::rows`.
pub struct KeyIndex {
    pub cols: Vec<u8>,
    pub map: FxHashMap<SmallKey, RowBucket>,
    /// Row index up to which this index is built (supports incremental extension during recursive fixpoints!).
    pub upto: usize,
}

impl KeyIndex {
    pub fn new(cols: Vec<u8>) -> Self {
        KeyIndex { cols, map: FxHashMap::default(), upto: 0 }
    }

    pub fn extend(&mut self, rows: &[i64], width: usize) {
        let nrows = if width == 0 { 0 } else { rows.len() / width };
        if self.upto >= nrows {
            return;
        }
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
            match self.map.entry(key) {
                std::collections::hash_map::Entry::Occupied(mut e) => e.get_mut().push(r as u32),
                std::collections::hash_map::Entry::Vacant(e) => {
                    e.insert(RowBucket::One(r as u32));
                }
            }
        }
        self.upto = nrows;
    }

    #[inline]
    pub fn probe(&self, key: &SmallKey) -> &[u32] {
        self.map.get(key).map_or(&[], RowBucket::as_slice)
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

const NO_ROW: u32 = u32::MAX;

/// Per-document relation storage inside `DocExec`.
pub struct RelStore {
    pub width: usize,
    pub kind: StoreKind,
    /// Packed rows (`nrows * width`), always populated for `NodeIndexed` and `Table`, and also maintained as a
    /// `Vec<u32>` list of set node IDs (`node_list`) for `NodeBits` so delta iteration during recursion is O(|delta|)!
    pub rows: Vec<i64>,
    pub node_bits: Vec<u64>,
    pub node_list: Vec<u32>,
    /// For `NodeIndexed`: head row index per node `0..n`, plus intrusive `next` chain per row.
    pub head_by_node: Vec<u32>,
    pub next_row: Vec<u32>,
    /// Dedup sets: specialized by width for zero-alloc O(1) dedup!
    dedup_1: FxHashSet<i64>,
    dedup_2: FxHashSet<(i64, i64)>,
    dedup_3: FxHashSet<(i64, i64, i64)>,
    dedup_n: FxHashSet<Vec<i64>>,
    /// For 0-arity relations (propositions).
    pub has_empty_row: bool,
    /// Lazy hash indexes by bound key column list.
    pub indexes: Vec<KeyIndex>,
    /// Lazy aggregate indexes (for `Count`, `Min`, `Max`, `Sum`, `Bounded`).
    pub agg_indexes: FxHashMap<AggIndexKey, AggIndexData>,
}

impl RelStore {
    pub fn new(width: usize, kind: StoreKind, doc_nodes: usize) -> Self {
        let (node_bits, head_by_node) = match kind {
            StoreKind::NodeBits => (vec![0u64; doc_nodes.div_ceil(64)], Vec::new()),
            StoreKind::NodeIndexed => (Vec::new(), vec![NO_ROW; doc_nodes]),
            StoreKind::Table => (Vec::new(), Vec::new()),
        };
        RelStore {
            width,
            kind,
            rows: Vec::new(),
            node_bits,
            node_list: Vec::new(),
            head_by_node,
            next_row: Vec::new(),
            dedup_1: FxHashSet::default(),
            dedup_2: FxHashSet::default(),
            dedup_3: FxHashSet::default(),
            dedup_n: FxHashSet::default(),
            has_empty_row: false,
            indexes: Vec::new(),
            agg_indexes: FxHashMap::default(),
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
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

    /// Inserts a row, returning `true` if it was newly added.
    #[inline]
    pub fn insert(&mut self, row: &[i64]) -> bool {
        if self.kind == StoreKind::NodeBits {
            let n = row[0] as u32;
            let w = (n >> 6) as usize;
            let bit = 1u64 << (n & 63);
            if w < self.node_bits.len() {
                if (self.node_bits[w] & bit) != 0 {
                    return false;
                }
                self.node_bits[w] |= bit;
                self.node_list.push(n);
                return true;
            }
            return false;
        }
        let is_new = match self.width {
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
            _ => self.dedup_n.insert(row.to_vec()),
        };
        if !is_new {
            return false;
        }
        let row_id = (self.rows.len() / self.width) as u32;
        self.rows.extend_from_slice(row);
        if self.kind == StoreKind::NodeIndexed {
            let n = row[0] as usize;
            if n < self.head_by_node.len() {
                let prev = self.head_by_node[n];
                self.next_row.push(prev);
                self.head_by_node[n] = row_id;
            } else {
                self.next_row.push(NO_ROW);
            }
        }
        true
    }

    #[inline]
    pub fn contains_exact(&self, row: &[i64]) -> bool {
        if self.kind == StoreKind::NodeBits {
            return self.contains_node(row[0] as u32);
        }
        match self.width {
            0 => self.has_empty_row,
            1 => self.dedup_1.contains(&row[0]),
            2 => self.dedup_2.contains(&(row[0], row[1])),
            3 => self.dedup_3.contains(&(row[0], row[1], row[2])),
            _ => self.dedup_n.contains(row),
        }
    }

    #[inline]
    pub fn row(&self, idx: u32) -> &[i64] {
        let base = idx as usize * self.width;
        &self.rows[base..base + self.width]
    }

    /// Ensures a `KeyIndex` exists and is caught up to `self.len()` for `cols`, returning its index in `self.indexes`.
    pub fn ensure_index(&mut self, cols: &[u8]) -> usize {
        if let Some(pos) = self.indexes.iter().position(|ix| ix.cols.as_slice() == cols) {
            self.indexes[pos].extend(&self.rows, self.width);
            return pos;
        }
        let mut ix = KeyIndex::new(cols.to_vec());
        ix.extend(&self.rows, self.width);
        self.indexes.push(ix);
        self.indexes.len() - 1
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
