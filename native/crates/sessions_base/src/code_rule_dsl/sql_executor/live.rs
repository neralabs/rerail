//! Indexed, connection-local facts. Updates require an idle connection, so cursors see stable rows.
use rerail_blocks::vector::Vector;
use super::*;
use parking_lot::RwLock;

#[derive(Default)]
struct Rows {
    revision:u64,
    values: Vec<Vector<i64>>,
    positions: BTreeMap<Vector<i64>, usize>,
    indexes: Vec<BTreeMap<i64, BTreeSet<usize>>>,
}
pub struct Live {
    columns: Vec<String>,
    rows: RwLock<Rows>,
}
impl Rows {
    fn insert(&mut self, row: Vector<i64>) {
        if self.positions.contains_key(&row) {
            return;
        }
        let i = self.values.len();
        for (c, v) in row.iter().enumerate() {
            self.indexes[c].entry(*v).or_default().insert(i);
        }
        self.positions.insert(row.clone(), i);
        self.values.push(row);
    }
    fn delete(&mut self, row: &[i64]) {
        let Some(i) = self.positions.remove(row) else {
            return;
        };
        let last = self.values.len() - 1;
        for (c, v) in row.iter().enumerate() {
            let index = &mut self.indexes[c];
            let group = index.get_mut(v).unwrap();
            group.remove(&i);
            if group.is_empty() {
                index.remove(v);
            }
        }
        self.values.swap_remove(i);
        if i != last {
            let moved = &self.values[i];
            *self.positions.get_mut(moved).unwrap() = i;
            for (c, v) in moved.iter().enumerate() {
                let group = self.indexes[c].get_mut(v).unwrap();
                group.remove(&last);
                group.insert(i);
            }
        }
    }
}
impl Live {
    pub fn from_source(source: &dyn Source) -> Self {
        let columns = source.columns();
        let width = columns.len();
        Self::from_rows(
            columns,
            (0..source.len()).map(|i| (0..width).map(|c| source.value(i, c)).collect()),
        )
    }
    pub fn from_rows(columns: Vec<String>, values: impl IntoIterator<Item = Vector<i64>>) -> Self {
        let mut rows = Rows {
            indexes: vec![BTreeMap::new(); columns.len()],
            ..Rows::default()
        };
        for row in values {
            rows.insert(row);
        }
        Self {
            columns,
            rows: RwLock::new(rows),
        }
    }
    pub fn changes(
        &self,
        insert: &BTreeSet<Vector<i64>>,
        delete: &BTreeSet<Vector<i64>>,
    ) -> (Vec<Vector<i64>>, Vec<Vector<i64>>) {
        let rows = self.rows.read();
        (
            insert
                .iter()
                .filter(|r| !rows.positions.contains_key(*r))
                .cloned()
                .collect(),
            delete
                .iter()
                .filter(|r| !insert.contains(*r) && rows.positions.contains_key(*r))
                .cloned()
                .collect(),
        )
    }
    pub fn apply(&self, insert: &[Vector<i64>], delete: &[Vector<i64>]) {
        let mut rows = self.rows.write();
        for r in delete {
            rows.delete(r);
        }
        for r in insert {
            rows.insert(r.clone());
        }
        rows.revision=rows.revision.wrapping_add(1);
    }
}
impl Source for Live {
    /// Its rows as its changes left them, stated in order on every column, a run where a row falls.
    fn laid(&self) -> rerail_blocks::order::Laid {
        let k = self.columns.len();
        rerail_blocks::order::Laid::stated(self.len() as u32, rerail_blocks::order::Order::every(k), &|r, c| self.value(r as usize, c))
    }
    fn revision(&self)->Option<u64> {Some(self.rows.read().revision)}
    fn columns(&self) -> Vec<String> {
        self.columns.clone()
    }
    fn len(&self) -> usize {
        self.rows.read().values.len()
    }
    fn estimated_matches(&self, column: usize, batch: bool) -> usize {
        let r = self.rows.read();
        let n = r.values.len() / r.indexes[column].len().max(1);
        if batch {
            n.saturating_mul(8).max(1)
        } else {
            n.max(1)
        }
    }
    fn indexed(&self, _: usize) -> bool {
        true
    }
    fn lookup(&self, column: usize, values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
        let r = self.rows.read();
        Some(
            values
                .iter()
                .filter_map(|v| r.indexes[column].get(v))
                .flatten()
                .copied()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect(),
        )
    }
    fn value(&self, row: usize, column: usize) -> i64 {
        self.rows.read().values[row][column]
    }
}
