//! The attached schema's tables read in place (the cross-file pass's `x`), moved from setfix (the Class Executor plan,
//! S4d6a2): a binding reads an input over one as a view (`bind::view`).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use rerail_blocks::vector::Vector;
use rerail_logic_core::code_rule_dsl::facts::vtab;
use rerail_logic_core::code_rule_dsl::logic::sql_names;
use rerail_prof::code_rule_dsl::logic::profile::{Unit, work as charge};
use rusqlite::Connection;
use rusqlite::types::ValueRef;

/// A table of integer columns in an attached schema (the cross-file pass's `x`), read in place: the columns an input
/// reads are loaded by one statement the first time any input of the run needs them (a table scan, `NOT INDEXED`,
/// so every column is in the table's row order), and every filtered or projected input over it is then a view
/// (`HeldView`). A column's index is built on its first lookup. A table holding a non-integer value is not one.
pub(super) struct Stored {
    columns: Vec<String>,
    n: std::sync::OnceLock<usize>,
    values: Vec<std::sync::OnceLock<Vector<i64>>>,
    /// Each column's rows ordered by value, with its distinct values and where each one's run starts (`Sorted`).
    index: Vec<std::sync::OnceLock<Sorted>>,
    /// Each column's count of distinct values, from its index (for SQL's estimates).
    distinct: Vec<std::sync::OnceLock<usize>>,
    /// Lexicographic orders over several columns, built on a first `lookup_all` over them (4 bytes a row each;
    /// the table never changes, so an order costs no insert). One serves every search whose columns are its prefix.
    orders: Mutex<Vec<(Vector<usize>, Arc<Vector<u32>>)>>,
    /// Whether each column is in row order (a table's column read in its order): its probes are ranges found by a
    /// search of the column (`sorted_range`), its distinct values counted along it; no `Sorted` is built for it.
    in_order: Vec<std::sync::OnceLock<bool>>,
}
impl Stored {
    fn new(columns: Vec<String>, values: Vec<std::sync::OnceLock<Vector<i64>>>) -> Self {
        let k = columns.len();
        Stored { columns, n: std::sync::OnceLock::new(), values, index: (0..k).map(|_| std::sync::OnceLock::new()).collect(), distinct: (0..k).map(|_| std::sync::OnceLock::new()).collect(), orders: Mutex::default(), in_order: (0..k).map(|_| std::sync::OnceLock::new()).collect() }
    }
    fn distinct(&self, c: usize) -> usize {
        *self.distinct[c].get_or_init(|| {
            if self.in_order(c) {
                let col = self.col(c);
                (1 + (1..col.len()).filter(|&i| col[i] != col[i - 1]).count()).min(col.len()).max(1)
            } else {
                self.sorted(c).keys.len().max(1)
            }
        })
    }
    /// Whether column `c` is held and in row order (`in_order`).
    fn in_order(&self, c: usize) -> bool {
        self.values[c].get().is_some() && *self.in_order[c].get_or_init(|| self.col(c).is_sorted())
    }
    /// Column `c`'s rows whose value is `v`, the column in row order: two searches of the column.
    fn range_of(&self, c: usize, v: i64) -> std::ops::Range<u32> {
        let col = self.col(c);
        col.partition_point(|&x| x < v) as u32..col.partition_point(|&x| x <= v) as u32
    }
    /// An order whose leading columns are exactly `cols` (as a set), built most selective column first.
    fn order(&self, cols: &[usize]) -> (Vector<usize>, Arc<Vector<u32>>) {
        let mut orders = self.orders.lock().unwrap();
        let fits = |o: &[usize]| o.len() >= cols.len() && { let mut p = o[..cols.len()].to_vec(); p.sort_unstable(); p == cols };
        if let Some((o, ids)) = orders.iter().find(|(o, _)| fits(o)) { return (o.clone(), Arc::clone(ids)); }
        let mut by: Vector<usize> = cols.iter().copied().collect();
        by.sort_by_key(|&c| std::cmp::Reverse(self.distinct(c)));
        let cols_v: Vec<&[i64]> = by.iter().map(|&c| self.col(c)).collect();
        let mut ids: Vector<u32> = (0..self.n.get().copied().unwrap_or(0) as u32).collect();
        ids.sort_by(|&a, &b| cols_v.iter().map(|v| v[a as usize].cmp(&v[b as usize])).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal));
        let ids = Arc::new(ids);
        orders.push((by.clone(), Arc::clone(&ids)));
        (by, ids)
    }
    fn col(&self, c: usize) -> &[i64] { self.values[c].get().map_or(&[], |v| v.as_slice()) }
    /// Column `c`'s rows ordered by value (4 bytes a row, no allocation per key); a value's rows are one run.
    fn index(&self, c: usize) -> &[u32] {
        &self.sorted(c).ids
    }
    fn sorted(&self, c: usize) -> &Sorted {
        self.index[c].get_or_init(|| {
            let _s = rerail_prof::code_rule_dsl::logic::profile::span(|| format!("sort a stored column ({} rows)", self.col(c).len()));
            Sorted::of(self.col(c))
        })
    }
    /// The rows whose column `c` is `v`: a search of the column's distinct values (contiguous, one per value), not of
    /// its rows through their ids (a cache miss a step).
    fn rows_of(&self, c: usize, v: i64) -> &[u32] {
        let s = self.sorted(c);
        match s.keys.binary_search(&v) {
            Ok(i) => &s.ids[s.starts[i] as usize..s.starts[i + 1] as usize],
            Err(_) => &[],
        }
    }
    /// Loads the columns among `need` not yet loaded, in one statement. False if one holds a non-integer value.
    fn load(&self, conn: &Connection, table: &str, need: &[usize]) -> bool {
        let missing: Vector<usize> = need.iter().copied().filter(|&c| self.values[c].get().is_none()).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
        if missing.is_empty() { return true; }
        let names: Vec<&str> = missing.iter().map(|&c| self.columns[c].as_str()).collect();
        let read = || -> rusqlite::Result<Option<Vec<Vector<i64>>>> {
            // Its rows in an order (the design "Planned Row Orders", step 4): its loader writes them in order on every
            // column, each load in the same order, its sort counted.
            let every: Vec<String> = self.columns.iter().map(|c| sql_names::ident(c).into_owned()).collect();
            let mut st = conn.prepare(&format!("SELECT {} FROM {} ORDER BY {}", names.join(", "), sql_names::table(table), every.join(", ")))?;
            let mut values = vec![Vector::new(); missing.len()];
            let mut q = st.query([])?;
            while let Some(r) = q.next()? {
                for (i, v) in values.iter_mut().enumerate() {
                    match r.get_ref(i)? { ValueRef::Integer(x) => v.push(x), _ => return Ok(None) }
                }
            }
            drop(q);
            charge(Unit::VmStep, st.get_status(rusqlite::StatementStatus::VmStep) as u64);
            Ok(Some(values))
        };
        let Ok(Some(values)) = read() else { return false };
        rerail_prof::count("input load: a stored table's rows written sorted by its loader", values.first().map_or(0, |v| v.len()));
        for (c, v) in missing.into_iter().zip(values) {
            let _ = self.n.set(v.len());
            let _ = self.values[c].set(v);
        }
        true
    }
}
/// A column's rows ordered by value (`ids`, in row order within a value), its distinct values ascending (`keys`), and
/// where each value's run of `ids` starts (`starts`, one more than `keys`: the last is the row count). 4 bytes a row
/// and 12 a distinct value.
pub struct Sorted { pub ids: Vector<u32>, pub keys: Vector<i64>, pub starts: Vector<u32> }
impl Sorted {
    pub fn of(col: &[i64]) -> Sorted {
        charge(Unit::IndexEntry, col.len() as u64);
        // In each case the rows of a value are in row order, as a stable sort by value leaves them.
        // A column already in order (a node column of rows in document order): its runs, nothing sorted.
        if col.is_sorted() {
            let (mut keys, mut starts) = (Vector::new(), Vector::new());
            for (i, &v) in col.iter().enumerate() {
                if keys.last() != Some(&v) {
                    keys.push(v);
                    starts.push(i as u32);
                }
            }
            starts.push(col.len() as u32);
            return Sorted { ids: (0..col.len() as u32).collect(), keys, starts };
        }
        // Few values (a kind, a name): counted, the values alone sorted, and each row placed at its value's next slot.
        let mut counts: rustc_hash::FxHashMap<i64, u32> = rustc_hash::FxHashMap::default();
        let few = col.len() / 8;
        for &v in col {
            *counts.entry(v).or_default() += 1;
            if counts.len() > few {
                break;
            }
        }
        if counts.len() <= few {
            let mut keys: Vector<i64> = counts.keys().copied().collect();
            keys.sort_unstable();
            let mut starts = rerail_blocks::vector::Vector::with_capacity(keys.len() + 1);
            let mut at = 0u32;
            for k in &keys {
                starts.push(at);
                let n = counts[k];
                // The value's next slot, counted up from its start as its rows are placed.
                counts.insert(*k, at);
                at += n;
            }
            starts.push(at);
            let mut ids = rerail_blocks::vector![0u32; col.len()];
            for (r, v) in col.iter().enumerate() {
                let slot = counts.get_mut(v).expect("counted");
                ids[*slot as usize] = r as u32;
                *slot += 1;
            }
            return Sorted { ids, keys, starts };
        }
        // Sorted as (value, row) pairs in place: the same order as rows sorted stably by value, without reading a
        // value through its row id at each comparison.
        let mut pairs: Vec<(i64, u32)> = col.iter().enumerate().map(|(r, &v)| (v, r as u32)).collect();
        pairs.sort_unstable();
        let mut keys = rerail_blocks::vector::Vector::new();
        let mut starts = rerail_blocks::vector::Vector::new();
        for (i, &(v, _)) in pairs.iter().enumerate() {
            if keys.last() != Some(&v) {
                keys.push(v);
                starts.push(i as u32);
            }
        }
        starts.push(pairs.len() as u32);
        Sorted { ids: pairs.into_iter().map(|(_, r)| r).collect(), keys, starts }
    }
}
impl vtab::Source for Stored {
    fn as_any(&self) -> Option<&dyn std::any::Any> { Some(self) }
    /// Its rows as its loader wrote them (`load`): in order on every column.
    fn laid(&self) -> rerail_blocks::order::Laid {
        rerail_blocks::order::Laid::one(self.len() as u32, rerail_blocks::order::Order::every(self.columns.len()))
    }
    fn columns(&self) -> Vec<String> { self.columns.clone() }
    fn len(&self) -> usize { self.n.get().copied().unwrap_or(0) }
    fn estimated_matches(&self, c: usize, batch: bool) -> usize {
        let one = self.len().div_ceil(self.distinct(c).max(1));
        if batch { one * 8 } else { one }
    }
    fn composite(&self) -> bool { true }
    fn lookup_all(&self, equal: &[(usize, i64)]) -> Option<rerail_blocks::vector::Vector<usize>> {
        // Omitted columns read as zero, just as `value` does. They have no array to sort or probe.
        // Remove their satisfied predicates before using an order over the columns that are held.
        if equal.iter().any(|&(c, _)| self.values[c].get().is_none()) {
            if equal.iter().any(|&(c, v)| self.values[c].get().is_none() && v != 0) {
                return Some(rerail_blocks::vector::Vector::new());
            }
            let held: Vec<_> = equal.iter().copied().filter(|&(c, _)| self.values[c].get().is_some()).collect();
            return self.lookup_all(&held);
        }
        if equal.is_empty() {
            return Some((0..self.len()).collect());
        }
        let cols: Vector<usize> = equal.iter().map(|e| e.0).collect();
        let (on, order) = self.order(&cols);
        let by: Vec<(&[i64], i64)> = on[..cols.len()].iter().map(|&c| (self.col(c), equal.iter().find(|e| e.0 == c).map_or(0, |e| e.1))).collect();
        let cmp = |r: u32| by.iter().map(|&(v, x)| v[r as usize].cmp(&x)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal);
        let lo = order.partition_point(|&r| cmp(r).is_lt());
        let hi = order.partition_point(|&r| cmp(r).is_le());
        let mut out: rerail_blocks::vector::Vector<usize> = order[lo..hi.max(lo)].iter().map(|&r| r as usize).collect();
        out.sort_unstable();
        Some(out)
    }
    /// For SQL over its vtab and a view's constant filters (`lookup`); a join probes the sorted index in place
    /// (`sorted_rows`), or builds its own over a filtered view.
    fn indexed(&self, _: usize) -> bool { true }
    fn lookup(&self, c: usize, values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
        if self.values[c].get().is_none() {
            return Some(if values.contains(&0) { (0..self.len()).collect() } else { rerail_blocks::vector::Vector::new() });
        }
        let mut out: rerail_blocks::vector::Vector<usize> = if self.in_order(c) {
            values.iter().flat_map(|&v| self.range_of(c, v).map(|r| r as usize)).collect()
        } else {
            values.iter().flat_map(|&v| self.rows_of(c, v).iter().map(|&r| r as usize)).collect()
        };
        out.sort_unstable();
        Some(out)
    }
    /// A column held nowhere (no rule names it, `columns_source`) reads as 0.
    fn value(&self, row: usize, c: usize) -> i64 { self.col(c).get(row).copied().unwrap_or(0) }
    fn sorted_rows(&self, c: usize, v: i64) -> Option<&[u32]> { self.values[c].get().map(|_| self.rows_of(c, v)) }
    fn sorted_range(&self, c: usize, v: i64) -> Option<std::ops::Range<u32>> { self.in_order(c).then(|| self.range_of(c, v)) }
    fn sorts_rows(&self, c: usize) -> bool { self.values[c].get().is_some() }
}

/// The stored tables read this run, by database and `schema.table` (dropped with the inputs, `forget`).
#[derive(Default)]
struct StoredTables(Mutex<HashMap<(String, String), Option<Arc<Stored>>>>);

/// The stored table `schema.name` of the database at `path` (`conn`'s) with the columns named in `need` loaded
/// (`None`: not one, or not integers).
pub fn stored_table(conn: &Connection, path: &str, schema: &str, name: &str, need: &[&str]) -> Option<Arc<dyn vtab::Source>> {
    if schema == "temp" || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let key = (path.to_owned(), format!("{schema}.{name}"));
    let tables = rerail_prof::code_rule_dsl::logic::profile::shared::<StoredTables>();
    let t = tables.0.lock().unwrap().get(&key).cloned();
    let t = match t {
        Some(t) => t?,
        None => {
            // The columns' names, from the statement (prepared, not run).
            let columns: Vec<String> = conn.prepare(&format!("SELECT * FROM {schema}.{}", sql_names::ident(name))).ok()?.column_names().map(str::to_owned).collect();
            let k = columns.len();
            let t = Arc::new(Stored::new(columns, (0..k).map(|_| std::sync::OnceLock::new()).collect()));
            tables.0.lock().unwrap().insert(key.clone(), Some(t.clone()));
            t
        }
    };
    let need: Vector<usize> = need.iter().map(|c| t.columns.iter().position(|n| n == c.trim())).collect::<Option<_>>()?;
    if !t.load(conn, &format!("{schema}.{name}"), &need) {
        tables.0.lock().unwrap().insert(key, None);
        return None;
    }
    Some(t as Arc<dyn vtab::Source>)
}

/// The table `schema.name` read once into memory, every column (`None`: not a table of integers).
pub fn table_source(conn: &Connection, path: &str, schema: &str, name: &str) -> Option<Arc<dyn vtab::Source>> {
    let columns: Vec<String> = conn.prepare(&format!("SELECT * FROM {schema}.{}", sql_names::ident(name))).ok()?.column_names().map(str::to_owned).collect();
    let need: Vec<&str> = columns.iter().map(String::as_str).collect();
    stored_table(conn, path, schema, name, &need)
}

/// Drops the stored tables of the database at `path` whose `schema.table` `drop` names: no later stratum reads them.
pub fn forget(path: &str, drop: impl Fn(&str) -> bool) {
    rerail_prof::code_rule_dsl::logic::profile::shared::<StoredTables>().0.lock().unwrap().retain(|(p, t), _| p != path || !drop(t));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stored table's column in row order is its own index (from django-bugs' 63c36e0c0): a probe of it is a range
    /// of row ids (`sorted_range`), the rows a sorted index gives, and its distinct values are counted along it; no
    /// index is built for it.
    #[test]
    fn a_column_in_row_order_is_probed_as_a_range() {
        use rerail_logic_core::code_rule_dsl::facts::vtab::Source;
        let n = 12_299;
        let mut rows: Vector<[i64; 2]> = (0..n as i64).map(|i| [(7 + i / 500) << 32 | (i % 50), (i * 7919) % 97]).collect();
        rows.sort_unstable();
        let cols: Vec<Vector<i64>> = (0..2).map(|c| rows.iter().map(|r| r[c]).collect()).collect();
        let stored = || {
            let t = Stored::new(vec!["n".into(), "a".into()], cols.iter().map(|c| { let l = std::sync::OnceLock::new(); let _ = l.set(c.clone()); l }).collect());
            let _ = t.n.set(cols[0].len());
            t
        };
        let (fresh, plain) = (stored(), stored());
        let _ = plain.sorted(0);
        for v in [cols[0][0], cols[0][2000], cols[0][cols[0].len() / 2], -5] {
            let range: Vector<u32> = fresh.sorted_range(0, v).expect("in order").collect();
            assert_eq!(range, plain.rows_of(0, v), "range of {v}");
            assert_eq!(fresh.lookup(0, &[v]), plain.lookup(0, &[v]));
        }
        assert_eq!(fresh.distinct(0), plain.sorted(0).keys.len());
        assert!(fresh.sorted_range(1, 40).is_none(), "a column out of order has no range");
        assert!(fresh.index[0].get().is_none(), "no index of the column in order");
    }
}
