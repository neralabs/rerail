//! One immutable demand snapshot per completed relation in a run.
use rerail_blocks::vector::Vector;
use super::{Error, Result};
use crate::code_rule_dsl::{facts::vtab::Source, logic::profile};
use rusqlite::Connection;
use std::{collections::HashMap, sync::Arc};

#[derive(Default)]
pub struct Demands {
    /// By relation and the column read (`read_at`).
    rows: HashMap<(String, usize), Arc<Vector<i64>>>,
}
impl Demands {
    pub fn forget(&mut self, rel: &str) {
        self.rows.retain(|(r, _), _| r != rel);
    }

    pub fn read(
        &mut self,
        db: &Connection,
        rel: &str,
        column: &str,
        source: Option<Arc<dyn Source>>,
    ) -> Result<Arc<Vector<i64>>> {
        self.read_at(db, rel, 0, column, source)
    }

    /// `read` of column `at` (named `column` in SQL): a per-file relation's keyed form is read past its document, in
    /// place (a Rust form's `within_skip`).
    pub fn read_at(
        &mut self,
        db: &Connection,
        rel: &str,
        at: usize,
        column: &str,
        source: Option<Arc<dyn Source>>,
    ) -> Result<Arc<Vector<i64>>> {
        if let Some(rows) = self.rows.get(&(rel.to_owned(), at)) {
            profile::decision("native demand read", || {
                format!("{rel}: cache rows={}", rows.len())
            });
            return Ok(Arc::clone(rows));
        }
        let _read = profile::span(|| format!("native demand snapshot {rel}"));
        let retained = source.is_some();
        let mut rows: Vector<i64> = if let Some(source) = source {
            let rows = (0..source.len()).map(|r| source.value(r, at)).collect();
            if let Some(error) = source.failure() {
                return Err(Error::Plan(error));
            }
            rows
        } else {
            let mut statement = db.prepare(&format!(
                "SELECT DISTINCT {column} FROM {}",
                super::super::sql::ident(rel)
            ))?;
            statement
                .query_map([], |r| r.get::<_, i64>(0))?
                .collect::<rusqlite::Result<_>>()?
        };
        rows.sort_unstable();
        rows.dedup();
        profile::decision("native demand read", || {
            format!(
                "{rel}: {} rows={}",
                if retained { "retained" } else { "SQL" },
                rows.len()
            )
        });
        let rows = Arc::new(rows);
        self.rows.insert((rel.to_owned(), at), Arc::clone(&rows));
        Ok(rows)
    }
}

#[cfg(test)]
pub mod tests;
