//! A logic program over a corpus on disk, as T ran its programs (list step 23, the Phase 6 check; the
//! `rerail-engine logic` tool).
//!
//! The corpus is parsed into core facts (`facts::core`), bound as T's base relations (`facts::vtab::syntax`), with
//! `nearest` from the transducer's file-local FIX (`typing::file_local`, O12), and the lowered program runs in a native
//! mode over atoms (`run_atoms_native`, O13). Its outputs are written as T's `rdl.py sql` writes them: one sorted,
//! tab-separated `<relation>.csv` per output, symbols as text and node ids as T's.
//!
//! With T's own `facts.sqlite` for the same corpus (to reproduce T), two things are read from it: the planner's
//! statistics (`stats.py build`'s tables, atomized as the program is: `atomized_statistics`), and each document's
//! first node id, which maps a node `d << 32 | index` to T's global id. T's documents (`doc`) name the files, in
//! T's order.
//!
//! Without it, the typing programs' own ingestion (list step 29): the files are the corpus's `.py` (or `.rs`)
//! files in path order, and every chunk measures its base relations' statistics as it binds them, the tree's
//! included (per kind its nodes and sizes, per parent kind its children, the postings of the program's constants:
//! `Own`). The cross-file part plans with the chunks' sums. Nodes are written as `path:index`.

use crate::code_rule_dsl::logic::profile::CarriedExt;
use rerail_blocks::vector::Vector;
use rerail_blocks::maps::{BlockHash, BlockInterner};
use crate::code_rule_dsl::facts::vtab::syntax::PythonBatch as _;
use rerail_store::Canonical as _;
use super::{Error, Outcome, Result, lower, output};

use crate::code_rule_dsl::facts::core::{self, Built};
use crate::code_rule_dsl::facts::vtab::{Modules, syntax};
use crate::code_rule_dsl::language::GrammarDialect;
use crate::code_rule_dsl::logic::front;
use crate::code_rule_dsl::logic::program_image::fields::{Edit, ProgramFields};
use crate::code_rule_dsl::logic::rr::WORLD;
// cratify: the corpus's base (`base`: the store and its selection, phase 0's observer, the programs combined, the
// report) and the modules the language's root reads with it (`phase0`, `phases`, `combined`, `constants`, `reuse`,
// `git`, `git_content`, `world`, `switches`, `import_closure`, `link`, `kept_link`, `kept_texts`, `analysis_history`,
// `inputs`, `source_languages`, `test_store`) are rerail-rr-root's, under the language's root (`logic::rr`); this root
// re-exports them.
pub use rerail_rr_root::code_rule_dsl::logic::plan::corpus::*;
// cratify: the memo's modules (`memo`, `guests`, `hiding`, `exports`, `keptstats`, …) are rerail-corpus-memo's,
// under the preparation; their tests that read this root or the language are mounted here.
pub use rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::own;
pub mod added {
    pub use rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::added::*;
    // `corpus/added.rs`'s imports, for its tests' `use super::*`.
    #[allow(unused_imports)]
    use crate::code_rule_dsl::logic::front::{self, Value};
    #[allow(unused_imports)]
    use crate::code_rule_dsl::logic::rr::lower::TOOL_CALLS;
    #[allow(unused_imports)]
    use std::collections::BTreeMap;
    #[cfg(test)]
    mod tests;
}
pub use rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::guests;
pub use rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::hiding;
pub use rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::exports;
pub use rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::scoping;
#[cfg(test)]
pub mod cache_architecture;
// Its tests run in the engine's test binary (its facade of this module mounts `corpus/cache_tests.rs`): they read what the
// engine registers as it loads (the languages, their `.rerail` libraries).
pub use hiding::qualified;
pub mod memo {
    pub use rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::memo::*;
    // `corpus/memo.rs`'s imports, for its tests' `use super::*`.
    #[allow(unused_imports)]
    use crate::content_store::{ContentStore, HashKey, SourceId, StoreError, StoreResult};
    #[allow(unused_imports)]
    use sha2::{Digest as _, Sha256};
    #[allow(unused_imports)]
    use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
    #[cfg(test)]
    pub mod tests;
    pub mod image {
        pub use rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::memo::image::*;
        // `corpus/memo/image.rs`'s imports, for its tests' `use super::*`.
        #[allow(unused_imports)]
        use super::{Entry, Syms};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::plan::output::{Builder, Finished, Image, Rows, col};
        #[allow(unused_imports)]
        use crate::content_store::atoms::{Atoms, Sym};
        #[allow(unused_imports)]
        use crate::content_store::{SegmentBytes, StoreError, StoreResult};
        #[allow(unused_imports)]
        use std::collections::HashMap;
        #[cfg(test)]
        mod tests;
    }
}
/// A chunk's size from measures alone (decision 0435 §4).
pub use rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::sizing;
pub mod kept_strata;
pub mod maintained;
pub mod cone_rounds;
pub mod calls;
pub mod prepared;
pub use rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::maintain;
pub mod retain;
pub mod w_references;
pub use rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::keptstats;
pub mod input_delta;
pub use inputs::parameters as input_parameters;

pub use rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::texts;
use rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::shape;
pub mod connections;

/// The engine switches read while a program is lowered and prepared (`run_observed`, before the prepared program is
/// kept): each changes the prepared program, so each is in its key. The run's other switches are not: the key also
/// keys a session's kept frames, which a diagnostic switch turned on mid-session must not make cold. A switch read in
/// lowering or preparation is listed here, in `COMBINING` (which the prepared key holds through the combined
/// program's), or as changing none, which a test checks (`every_switch_lowering_reads_is_classified`).
pub const PREPARING: &[&str] = &[
    // `simplify` and the reach index.
    "RERAIL_EXISTENCE_COUNTS",
    "RERAIL_INLINE_FILTERS",
    "RERAIL_JOIN_KEYS",
    "RERAIL_PROJECT_COLUMNS",
    "RERAIL_REACH_INDEX",
    // Lowering and its passes.
    "RERAIL_TEXT_NODES",
    "RERAIL_SPAN_PREFILTER",
    "RERAIL_NEAREST_BUFFERS",
    "RERAIL_FACTORIZE",
    "RERAIL_EXPORT_DEMAND",
    // `run_observed`'s preparation, and its passes (`preparation`): by parts (decision 0345) or whole.
    "RERAIL_PREPARE",
    "RERAIL_TEXT_TESTS",
    "RERAIL_DEMAND",
    "RERAIL_DEFERRED_JOINS",
    "RERAIL_JOIN_CACHE_ROWS",
    "RERAIL_PUSH_EQUAL_COLUMNS",
    "RERAIL_AST_PARTS",
    "RERAIL_AST_PART_CAPTURES",
    "RERAIL_AST_PART_PARENTS",
    "RERAIL_RULE_ORDER",
    // Cone capture disables simplification/inlining so every relation is stored for the lab.
    "RERAIL_CONE_CAPTURE",
];

pub mod owner {
    pub use rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::owner::*;
    // `corpus/owner.rs`'s imports, for its tests' `use super::*`.
    #[allow(unused_imports)]
    use std::collections::HashMap;
    #[allow(unused_imports)]
    use std::fs::{File, TryLockError};
    #[allow(unused_imports)]
    use std::path::{Path, PathBuf};
    #[allow(unused_imports)]
    use std::sync::{LazyLock, Mutex, MutexGuard};
    #[allow(unused_imports)]
    use std::time::{Duration, Instant};
    #[cfg(test)]
    mod tests;
}
pub use rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::matchers;
// cratify: the preparation (`preparation`, `product_demand`) is rerail-corpus-prep's, under this
// root; its tests that read the root or the language are mounted here.
pub mod preparation {
    pub use rerail_corpus_prep::code_rule_dsl::logic::plan::corpus::preparation::*;
    // `preparation.rs`'s imports, for its tests' `use super::*`.
    #[allow(unused_imports)]
    use crate::code_rule_dsl::logic::program_image::manager::{self, Run, Cx, Pipeline, ProgramPass, ProgramW};
    #[allow(unused_imports)]
    use crate::code_rule_dsl::logic::program_image::Version;
    #[allow(unused_imports)]
    use std::collections::{BTreeSet, HashSet};
    #[allow(unused_imports)]
    use std::sync::Arc;
    #[cfg(test)]
    mod tests;
    pub mod merge {
        pub use rerail_corpus_prep::code_rule_dsl::logic::plan::corpus::preparation::merge::*;
        // `preparation/merge.rs`'s imports, for its tests' `use super::*`.
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::plan::fields::{Fields, FieldsData};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::build::{Rewrite, T};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::manager::{Cx, Last, ProgramPass, ProgramW};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::{AggRef, AtomRef, Cell, Lit as L, RelId, RuleId, RuleRef, Slot, TermRef, Version};
        #[allow(unused_imports)]
        use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
        #[cfg(test)]
        mod tests;
    }
    pub mod hide {
        pub use rerail_corpus_prep::code_rule_dsl::logic::plan::corpus::preparation::hide::*;
        // `preparation/hide.rs`'s imports, for its tests' `use super::*`.
        #[allow(unused_imports)]
        use super::super::hiding::{ENTRIES, Fact, VIEWS, dialect_label, qualified};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::front::{self, Value};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::fields::{Edit as Staged, FieldsMut, ProgramFields};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::build::{Rewrite, Site, T};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::manager::{Cx, Last, ProgramPass, ProgramW, Reads, Row};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::{AtomId, AtomRef, CmpOp, Lit, RuleId, Slot, TermRef, Version};
        #[allow(unused_imports)]
        use rustc_hash::FxHashMap as HashMap;
        #[allow(unused_imports)]
        use std::collections::{BTreeMap, BTreeSet};
        #[cfg(test)]
        mod tests;
    }
    pub mod lowering_tail {
        pub use rerail_corpus_prep::code_rule_dsl::logic::plan::corpus::preparation::lowering_tail::*;
        // `preparation/lowering_tail.rs`'s imports, for its tests' `use super::*`.
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::plan::body::{Body, VarSet, lit_vars};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::build::T;
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::manager::{Cx, ProgramPass, ProgramW};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::{Lit as L, RuleId, Slot, TermRef, Version};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::fields::{FieldsMut, ProgramFields};
        #[allow(unused_imports)]
        use std::collections::{BTreeMap, BTreeSet};
        #[cfg(test)]
        mod tests;
    }
    pub mod prune {
        pub use rerail_corpus_prep::code_rule_dsl::logic::plan::corpus::preparation::prune::*;
        // `preparation/prune.rs`'s imports, for its tests' `use super::*`.
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::manager::{Cx, ProgramPass, ProgramW};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::{About, RuleRef};
        #[allow(unused_imports)]
        use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
        #[cfg(test)]
        mod tests;
    }
    pub mod rank {
        pub use rerail_corpus_prep::code_rule_dsl::logic::plan::corpus::preparation::rank::*;
        // `preparation/rank.rs`'s imports, for its tests' `use super::*`.
        #[allow(unused_imports)]
        use super::demand::{about_p, edit_native_rows, is_input, qualified};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::manager::{Cx, ProgramPass, ProgramW};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::{About, Cell, Version};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::rank_form::{self, NO_RANK};
        #[allow(unused_imports)]
        use std::collections::HashSet;
        #[cfg(test)]
        mod tests;
    }
    pub mod simplify {
        pub use rerail_corpus_prep::code_rule_dsl::logic::plan::corpus::preparation::simplify::*;
        // `preparation/simplify.rs`'s imports, for its tests' `use super::*`.
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::plan::fields::{Fields, FieldsData};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::build::{Rewrite, Site, T};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::manager::{Cx, ProgramPass, ProgramW, RuleOut, RulePass, Select, Step};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::{AggRef, AtomId, AtomRef, Builder, Cell, CmpOp, Lit, LitRef, RuleBuilder, RuleRef, Slot, TermRef, Version};
        #[allow(unused_imports)]
        use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
        #[allow(unused_imports)]
        use std::sync::Arc;
        #[cfg(test)]
        mod tests;
    }
}
pub mod product_demand {
    pub use rerail_corpus_prep::code_rule_dsl::logic::plan::corpus::product_demand::*;
    // `product_demand.rs`'s imports, for its tests' `use super::*`.
    #[allow(unused_imports)]
    use crate::code_rule_dsl::logic::front::{LatticeDecl, Native, Value};
    #[allow(unused_imports)]
    use crate::code_rule_dsl::logic::front::name::List;
    #[allow(unused_imports)]
    use crate::code_rule_dsl::logic::plan::body::{VarSet, atom_vars, lit_vars, term_vars};
    #[allow(unused_imports)]
    use crate::code_rule_dsl::logic::program_image::fields::ProgramFields as F;
    #[allow(unused_imports)]
    use crate::code_rule_dsl::logic::program_image::manager::{Cx, ProgramPass, ProgramW};
    #[allow(unused_imports)]
    use crate::code_rule_dsl::logic::program_image::{AtomRef, Builder, CmpOp, Lit, RuleBuilder, RuleId, RuleRef, Slot, T, TermRef, Version, t_of};
    #[allow(unused_imports)]
    use std::collections::{BTreeMap, BTreeSet};
    #[allow(unused_imports)]
    use std::sync::Arc;
    #[allow(unused_imports)]
    use crate::code_rule_dsl::logic::plan::body::{DEFERRED_PAIRS, PRODUCT_DEMAND as PREFIX};
    #[cfg(test)]
    mod tests;
    pub mod nullable {
        pub use rerail_corpus_prep::code_rule_dsl::logic::plan::corpus::product_demand::nullable::*;
        // `product_demand/nullable.rs`'s imports, for its tests' `use super::*`.
        #[allow(unused_imports)]
        use super::{Program, plain, rewritten, same};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::{CmpOp, Lit, LitRef, RuleId, RuleRef, T, TermRef, t_of};
        #[allow(unused_imports)]
        use std::collections::{BTreeMap, BTreeSet};
        #[cfg(test)]
        mod tests;
    }
    pub mod upstream {
        pub use rerail_corpus_prep::code_rule_dsl::logic::plan::corpus::product_demand::upstream::*;
        // `product_demand/upstream.rs`'s imports, for its tests' `use super::*`.
        #[allow(unused_imports)]
        use super::{Context, PREFIX as PRODUCT, Part, Program, connect, plain, rewritten, same, value, write_demand};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::front::name::List;
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::front::Value;
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::plan::body::{VarSet, atom_vars, lit_vars, term_vars};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_facts::Field;
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::{AggRef, AtomRef, Lit, RuleId, RuleRef, T, TermRef, Version, t_of};
        #[allow(unused_imports)]
        use std::collections::{BTreeMap, BTreeSet};
        #[cfg(test)]
        mod tests;
    }
    pub mod deferred {
        pub use rerail_corpus_prep::code_rule_dsl::logic::plan::corpus::product_demand::deferred::*;
        // `product_demand/deferred.rs`'s imports, for its tests' `use super::*`.
        #[allow(unused_imports)]
        use super::{DEFERRED_PAIRS, PREFIX, Program, plain, rewritten, same, upstream};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::plan::body::{VarSet, atom_vars, lit_vars, term_vars};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::plan::corpus::preparation::Deferral;
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::profile::author_joins::{Access, Join, TOPIC};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_facts::Field;
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::manager::{Cx, ProgramPass, ProgramW};
        #[allow(unused_imports)]
        use crate::code_rule_dsl::logic::program_image::{CmpOp, Lit, RuleRef, T, TermRef, Version};
        #[allow(unused_imports)]
        use std::collections::{BTreeMap, BTreeSet};
        #[allow(unused_imports)]
        use std::sync::Arc;
        #[cfg(test)]
        mod tests;
    }
}
/// The prefix of an `ast` matcher's relation (decision 0106).
pub(in crate::code_rule_dsl) const AST_MATCHES: &str = matchers::PREFIX;
pub use matchers::columns as ast_columns;
pub use rerail_corpus_memo::code_rule_dsl::logic::plan::corpus::typing;
// `base_tests` is the engine's (its facade of this module mounts it): it compiles rule documents through the engine.
pub use typing::{Typing, TypingReport};
use crate::code_rule_dsl::typing::file_local::Binding;
use crate::content_store::ContentStore;
use rusqlite::Connection;
use rusqlite::types::Value as SqlValue;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn int(v: &SqlValue) -> i64 {
    super::int(v)
}

/// T's statistics (`stats.py build`'s tables in `t`) with T's strings lowered as the program's are (decision 0009)
/// and T's node ids as the vtabs' (`first`: each document's first id in T's facts), in schema `s` of `db`:
/// `stat_kind`/`stat_edge` by kind atoms, `stat_val` by its column's domain, `stat_docrange` as id intervals.
pub fn atomized_statistics(t: &Connection, db: &Connection, store: &ContentStore, first: &HashMap<i64, i64>, dialect: GrammarDialect) -> Result<()> {
    use lower::Domain;
    let tag = crate::code_rule_dsl::language::tape_tag(dialect).ok_or_else(|| Error::Plan("the dialect has no tape tag".to_owned()))?;
    let kinds = dialect.kinds();
    let kind = |s: &str| i64::from(crate::code_rule_dsl::facts::core::kind_atom(tag, kinds.kind_id(s)));
    let field = |s: &str| kinds.field_id(s).map_or(-1, |f| i64::from(syntax::field_atom(tag, f)));
    let domain = |tbl: &str, col: &str| match (tbl, col) {
        ("node", "kind") => Domain::Kind,
        ("field", "f") => Domain::Field,
        ("text" | "op" | "op_at" | "path_part" | "file_name", "s") | ("value", "v") | ("doc", "path" | "module") | ("pkg", "p") => Domain::Name,
        _ => Domain::Int,
    };
    db.execute_batch(
        "ATTACH ':memory:' AS s;
         CREATE TABLE s.stat_meta(k TEXT PRIMARY KEY, v INTEGER);
         CREATE TABLE s.stat_col(tbl TEXT, col TEXT, rows INTEGER, ndv INTEGER, sq INTEGER, sqd INTEGER, PRIMARY KEY (tbl, col));
         CREATE TABLE s.stat_kind(kind INTEGER PRIMARY KEY, n INTEGER, size INTEGER);
         CREATE TABLE s.stat_edge(pkind INTEGER, ckind INTEGER, field, n INTEGER);
         CREATE TABLE s.stat_val(tbl TEXT, col TEXT, val, n INTEGER, docs INTEGER, sqd INTEGER, PRIMARY KEY (tbl, col, val));
         CREATE TABLE s.stat_docrange(d INTEGER PRIMARY KEY, lo INTEGER, hi INTEGER);",
    )?;
    let rows = |sql: &str| -> Result<Vec<Vec<SqlValue>>> {
        let mut st = t.prepare(sql)?;
        let width = st.column_count();
        let rows = st.query_map([], |r| (0..width).map(|i| r.get::<_, SqlValue>(i)).collect())?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    };
    // Rows per table, inserted many per statement at the end.
    let pending: std::cell::RefCell<BTreeMap<String, Vec<Vec<SqlValue>>>> = Default::default();
    let insert = |table: &str, row: Vec<SqlValue>| -> Result<()> {
        pending.borrow_mut().entry(format!("INSERT INTO s.{table}")).or_default().push(row);
        Ok(())
    };
    db.execute_batch("BEGIN")?;
    for table in ["stat_meta", "stat_col"] {
        for r in rows(&format!("SELECT * FROM {table}"))? {
            insert(table, r)?;
        }
    }
    for r in rows("SELECT kind, n, size FROM stat_kind")? {
        insert("stat_kind", vec![SqlValue::Integer(kind(&text(&r[0]))), r[1].clone(), r[2].clone()])?;
    }
    for r in rows("SELECT pkind, ckind, field, n FROM stat_edge")? {
        insert("stat_edge", vec![SqlValue::Integer(kind(&text(&r[0]))), SqlValue::Integer(kind(&text(&r[1]))), r[2].clone(), r[3].clone()])?;
    }
    let vals = rows("SELECT tbl, col, val, n, docs, sqd FROM stat_val")?;
    // The names among the values, interned in one transaction (not one each).
    let names: Vec<String> = vals.iter().filter(|r| domain(&text(&r[0]), &text(&r[1])) == Domain::Name).map(|r| text(&r[2])).collect();
    let atoms = store.intern_atoms(&names.iter().map(String::as_str).collect::<Vec<_>>()).map_err(|e| Error::Plan(e.to_string()))?;
    let named: HashMap<&str, i64> = names.iter().map(String::as_str).zip(atoms.into_iter().map(i64::from)).collect();
    let name = |s: &str| -> Result<i64> { Ok(named[s]) };
    for mut r in vals {
        let v = text(&r[2]);
        r[2] = match domain(&text(&r[0]), &text(&r[1])) {
            Domain::Kind => SqlValue::Integer(kind(&v)),
            Domain::Field => SqlValue::Integer(field(&v)),
            Domain::Name => SqlValue::Integer(name(&v)?),
            _ => r[2].clone(),
        };
        // Two of T's strings can lower to one atom (kinds a dialect does not have are all -1).
        pending.borrow_mut().entry("INSERT OR IGNORE INTO s.stat_val".to_owned()).or_default().push(r);
    }
    for r in rows("SELECT d, lo, hi FROM stat_docrange")? {
        let d = int(&r[0]);
        let id = |n: i64| SqlValue::Integer(rerail_blocks::located::Located::of(d, 0).0 + n - first[&d]);
        insert("stat_docrange", vec![r[0].clone(), id(int(&r[1])), id(int(&r[2]))])?;
    }
    for (statement, rows) in pending.into_inner() {
        super::insert_many(db, &statement, rows)?;
    }
    db.execute_batch("COMMIT")?;
    Ok(())
}

pub use crate::code_rule_dsl::prof::thread_usage;
use crate::code_rule_dsl::logic::program_image::passes::Parts as _;

/// The workspace documents whose bytes changed since a run that consulted `consulted`, when nothing else it
/// consulted did: the same documents, by path, and every request's answer as it was (`World::still`). `None` when
/// anything else changed, or the run cannot be compared (its documents named, typing, phases read). `read`: the
/// program the run was handed (`run_read`), whose `programs` are its key, not a text to read.
pub(crate) fn changes(programs: &[&str], graphs: &[Option<[u8; 32]>], read: Option<&Arc<crate::code_rule_dsl::logic::program_image::Version>>, root: &Path, typing: &Typing, options: &serde_json::Value, consulted: &[(String, String, String)]) -> Result<Option<Vec<String>>> {
    changes_of(programs, graphs, read, root, typing, options, consulted, None)
}

use std::collections::{BTreeMap, BTreeSet, HashSet};

/// Rows of values as a relation of atoms (`c0`, `c1`, …), the store's atoms for strings. A `node_path` column
/// (`types`, as the reader declares its columns) holds a path as its outputs show it, `base\t/steps` (decision 0722):
/// it is its word again, its base's atom the store's, the same atom the phase that made it interned.
fn atoms_source<'a>(store: &ContentStore, types: &[(String, String)], rows: impl Iterator<Item = &'a Vec<front::Value>> + Clone) -> Result<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> {
    let width = types.len();
    let names: Vec<String> = (0..width).map(|c| format!("c{c}")).collect();
    let path: Vec<bool> = types.iter().map(|(_, t)| t == "node_path").collect();
    fn split(s: &str) -> Result<(&str, u32)> {
        let (base, steps) = s.rsplit_once("\t/").ok_or_else(|| Error::Plan(format!("a node path's text holds no steps: {s:?}")))?;
        let steps = u32::from_str_radix(steps, 16).map_err(|_| Error::Plan(format!("a node path's steps are not hex: {s:?}")))?;
        Ok((base, steps))
    }
    // Deduplicate borrowed `&str` values before interning: avoids millions of String clones and repeated atom-table
    // lookups when a phase's exports repeat module/path/symbol strings across rows.
    let mut unique: Vec<&'a str> = Vec::new();
    let mut index: rustc_hash::FxHashMap<&'a str, usize> = rustc_hash::FxHashMap::default();
    let mut row_count = 0usize;
    for row in rows.clone() {
        row_count += 1;
        for (c, v) in row.iter().enumerate() {
            if let front::Value::Str(s) = v {
                let key = if path.get(c) == Some(&true) { split(s.as_str())?.0 } else { s.as_str() };
                if !index.contains_key(key) {
                    let id = unique.len();
                    index.insert(key, id);
                    unique.push(key);
                }
            }
        }
    }
    let interned: Vec<i64> = if unique.is_empty() {
        Vec::new()
    } else {
        store.intern_atoms(&unique).map_err(|e| Error::Plan(e.to_string()))?.into_iter().map(i64::from).collect()
    };
    let mut columns: Vec<Vector<i64>> = (0..width).map(|_| Vector::with_capacity(row_count)).collect();
    for row in rows {
        for (c, v) in row.iter().enumerate() {
            let val = match v {
                front::Value::Int(i) => *i,
                front::Value::Branded(a) => a.value(),
                front::Value::Str(s) if path.get(c) == Some(&true) => {
                    let (base, steps) = split(s.as_str())?;
                    rerail_blocks::located::path(interned[index[base]], steps)
                }
                front::Value::Str(s) => interned[index[s.as_str()]],
            };
            columns[c].push(val);
        }
    }
    Ok(crate::code_rule_dsl::logic::native::component::columns_source(
        names,
        columns.into_iter().map(Some).collect(),
        rerail_blocks::order::Order::on(0, &[]),
    ))
}

/// Statistics under `columns`' names, in order (a kept count's columns are named as the source it was first made of).
fn rename(measured: Vec<(String, i64, i64, i64, i64)>, columns: &[String]) -> Vec<(String, i64, i64, i64, i64)> {
    measured.into_iter().zip(columns).map(|((_, a, b, c, d), name)| (name.clone(), a, b, c, d)).collect()
}

/// `old` with the rows of `minus` gone and those of `plus` added (a set: a row gone is gone however often it stood).
fn patched(old: &dyn crate::code_rule_dsl::facts::vtab::Source, plus: &dyn crate::code_rule_dsl::facts::vtab::Source, minus: &dyn crate::code_rule_dsl::facts::vtab::Source) -> Arc<dyn crate::code_rule_dsl::facts::vtab::Source> {
    let width = old.columns().len();
    let row = |s: &dyn crate::code_rule_dsl::facts::vtab::Source, i: usize| (0..width).map(|c| s.value(i, c)).collect::<Vector<i64>>();
    let gone: std::collections::HashSet<Vector<i64>> = (0..minus.len()).map(|i| row(minus, i)).collect();
    let cols = old.columns();
    let mut relation = crate::code_rule_dsl::facts::vtab::Relation::new(&cols.iter().map(String::as_str).collect::<Vec<_>>(), rerail_blocks::order::Order::on(0, &[]));
    for i in 0..old.len() {
        let r = row(old, i);
        if !gone.contains(&r) {
            relation.push(&r);
        }
    }
    for i in 0..plus.len() {
        relation.push(&row(plus, i));
    }
    Arc::new(relation)
}

/// `Report::cone_inputs`: each document's rows of `per_file` (the exports held in memory, `exports`), by path. A value naming a node of the
/// document is its rank among those its rows name; the rest (symbols, document keys, numbers) as they are.
fn cone_digests<'a>(exports: &exports::Exports, per_file: &[String], locations: &BTreeMap<String, Vector<usize>>, program: &super::fields::Fields<'_>, docs: impl Iterator<Item = &'a (i64, String)>) -> Result<BTreeMap<String, String>> {
    use sha2::{Digest, Sha256};
    // Read where the rows lie, twice (decision 0353: never the rows copied out, a document's rows held to be sorted).
    // First each document's nodes its rows name, for their ranks: a node is digested as its rank among them, so the
    // digest stays as the document's nodes renumber.
    let located: Vec<(usize, &String, usize, usize)> = per_file
        .iter()
        .enumerate()
        .filter_map(|(i, rel)| locations.get(rel).and_then(|l| l.first().copied()).map(|at| (i, rel, at, program.arity(rel).unwrap_or(0))))
        .collect();
    let mut nodes: rustc_hash::FxHashMap<i64, BTreeSet<i64>> = Default::default();
    for &(_, rel, at, width) in &located {
        exports.visit(rel, width, |row| {
            let d = memo::document_of(row[at]);
            let mine = nodes.entry(d).or_default();
            mine.extend(row.iter().copied().filter(|v| rerail_blocks::located::is_located(*v) && rerail_blocks::located::Located::key_wide(*v) == d));
        });
    }
    let rank: rustc_hash::FxHashMap<i64, rustc_hash::FxHashMap<i64, i64>> = nodes.into_iter().map(|(d, n)| (d, n.into_iter().enumerate().map(|(k, v)| (v, -1 - k as i64)).collect())).collect();
    // Then each row's hash (its relation's place, its values with nodes ranked), summed per document: a digest of
    // the document's set of rows whatever order they lie in. A row's hash is SipHash-1-3's 128 bits under fixed keys
    // (a row is a few values: one SHA-256 block a row was the digest's cost).
    use std::hash::Hasher as _;
    use siphasher::sip128::Hasher128 as _;
    const KEYS: (u64, u64) = (0x7265_7261_696c_636f, 0x6e65_6469_6765_7374);
    let mut sums: rustc_hash::FxHashMap<i64, (u64, [u64; 2])> = Default::default();
    let none = rustc_hash::FxHashMap::default();
    for &(i, rel, at, width) in &located {
        exports.visit(rel, width, |row| {
            let d = memo::document_of(row[at]);
            let ranks = rank.get(&d).unwrap_or(&none);
            let mut h = siphasher::sip128::SipHasher13::new_with_keys(KEYS.0, KEYS.1);
            h.write(&(i as u64).to_le_bytes());
            for v in row {
                h.write(&ranks.get(v).copied().unwrap_or(*v).to_le_bytes());
            }
            let hash = h.finish128();
            let (n, sum) = sums.entry(d).or_insert((0, [0; 2]));
            *n += 1;
            sum[0] = sum[0].wrapping_add(hash.h1);
            sum[1] = sum[1].wrapping_add(hash.h2);
        });
    }
    let mut out = BTreeMap::new();
    for (d, path) in docs {
        let (n, sum) = sums.remove(d).unwrap_or((0, [0; 2]));
        let mut h = Sha256::new();
        h.update(n.to_le_bytes());
        for lane in sum {
            h.update(lane.to_le_bytes());
        }
        out.insert(path.clone(), rerail_prof::code_rule_dsl::prof::lower_hex(&h.finalize()));
    }
    Ok(out)
}

pub mod session;

/// Runs `program` (`.rerail` text, `logic::rr`) over the files T's `t_facts` names under `root`, in native `modes`, with `nearest`
/// bound as `binding`, and writes its outputs into `out` as T does. The store and its derived tables live in `out`.
///
/// The program is split at its file-local relations (`typing::file_local::programs_of`, list step 29). Documents are
/// taken in chunks of about `chunk_nodes` nodes, each built on a worker thread while the previous one runs (list
/// step 24): its file-local part is run, the exported relations are appended to `cross.sqlite` in `out` (schema `x`),
/// the base columns the cross-file part names are appended in memory, and the chunk is dropped. The cross-file part
/// runs once, over the base relations held in memory and the exports read once from `x`, all bound in `main`. Memory
/// is two chunks', the held base columns, and the cross-file part's own.
/// Repository readers publish typed rows once, before file-local partitioning.
fn external_inputs(prog: &mut Edit<'_>, shape: &shape::Shape, root: &Path, options: &serde_json::Value) -> Result<()> {
    inputs::populate(prog, shape, root, secret_names(options)?.as_ref())?;
    // `core.rerail` relations the engine does not make yet, read as empty, each named in the profile (open item O76).
    for (rel, what) in NOT_MADE {
        if prog.input_names().iter().any(|i| i == rel) {
            crate::code_rule_dsl::logic::profile::decision("relations not made yet (O76)", || format!("{rel} is empty: {what}"));
            prog.b.fields().retain_inputs(|i| i != rel);
        }
    }
    Ok(())
}

/// A chunk's mix, for which statistics measured on one chunk stand for another, scaled by nodes: the file types
/// (extensions) holding a tenth of its source bytes or more, in order, and its files' size, as the power of 4 of its mean
/// bytes per file. Per-document relations (`doc`, `path_part`) grow with files, not nodes, so a chunk of many small
/// files is not a chunk of a few large ones scaled. Documents are `(path, source bytes)`, independent of the tape representation.
/// A relation's rows as they leave the chunk (decision 0724 §9: a node leaves its file as `Located`, made with its
/// document's key): where its node columns (by its declaration, `types`) hold based cells, the relation made once with
/// each of them located by the chunk's cells (`Cells::located`), the chunk's own then forgotten; else `rows` itself.
fn located_rows(cells: Option<&dyn crate::code_rule_dsl::facts::vtab::Cells>, types: &[&str], rows: Arc<dyn crate::code_rule_dsl::facts::vtab::Source>) -> Arc<dyn crate::code_rule_dsl::facts::vtab::Source> {
    let Some(cells) = cells else { return rows };
    let nodes: Vec<usize> = types.iter().enumerate().filter(|(_, t)| **t == "node").map(|(c, _)| c).collect();
    let n = rows.len();
    if nodes.is_empty() || n == 0 || !(0..n).any(|r| nodes.iter().any(|&c| rerail_blocks::located::is_based_cell(rows.value(r, c)))) {
        return rows;
    }
    let names = rows.columns();
    let values = (0..names.len())
        .map(|c| {
            let node = nodes.contains(&c);
            Some((0..n).map(|r| if node { cells.located(rows.value(r, c)) } else { rows.value(r, c) }).collect::<Vector<i64>>())
        })
        .collect();
    crate::code_rule_dsl::logic::native::component::columns_source(names, values, rerail_blocks::order::Order::on(0, &[]))
}

/// The chunk's cells unbound from its connection as its evaluation ends.
struct Unbound<'a>(&'a Connection);

impl Drop for Unbound<'_> {
    fn drop(&mut self) {
        crate::code_rule_dsl::facts::vtab::bind_cells(self.0, None);
    }
}

fn chunk_mix<'a>(docs: impl Iterator<Item = (&'a str, usize)>) -> String {
    let mut by: BTreeMap<&str, usize> = BTreeMap::new();
    let mut files = 0;
    for (path, n) in docs {
        let name = path.rsplit('/').next().unwrap_or(path);
        *by.entry(name.rsplit_once('.').map_or("", |(_, ext)| ext)).or_default() += n.max(1);
        files += 1;
    }
    let total: usize = by.values().sum();
    let size = (total / files.max(1)).max(1).ilog2() / 2;
    let types = by.into_iter().filter(|(_, n)| n * 10 >= total).map(|(ext, _)| ext).collect::<Vec<_>>().join(",");
    format!("{types}/{size}")
}

/// How many chunks evaluate at once: `RERAIL_CHUNKS_AT_ONCE`, else the pool's threads less the main thread's (which
/// files them), at most 8. One is the main thread alone, on its own connection, as before.
pub fn chunks_at_once() -> usize {
    std::env::var("RERAIL_CHUNKS_AT_ONCE").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or_else(|| crate::threads::max().saturating_sub(1).min(8)).max(1)
}

/// Q88: what chunk `n` plans with is the run's as filed once chunks `0..=n - plan_window()` were, whether the chunks
/// evaluate at once or one by one: the same plans either way, and whatever the threads' timing. Two sets of the
/// chunks at once: those evaluating, and as many evaluated waiting for a slower one before them to be filed. One set
/// held them to 8 begun and unfiled: cold PostHog's chunks ran 2-4 at once in most of the phase.
pub fn plan_window() -> usize {
    2 * crate::code_rule_dsl::logic::plan::PLAN_WINDOW.max(chunks_at_once())
}

pub fn run(program: &str, root: &Path, t_facts: Option<&Path>, out: &Path, modes: &str, binding: Binding, chunk_nodes: usize) -> Result<Report> {
    run_typed(&[program], root, t_facts, out, modes, binding, chunk_nodes, &Typing::default())
}

/// Every program of `programs` in one run: each file is read, parsed and batched once, and every rule runs over each
/// chunk (`combine`).
pub fn run_all(programs: &[&str], root: &Path, out: &Path, modes: &str, binding: Binding, chunk_nodes: usize) -> Result<Report> {
    run_typed(programs, root, None, out, modes, binding, chunk_nodes, &Typing::default())
}

/// One program handed to its run (`run_read`), combined as `combine_version` combines it, past the process's own kept
/// programs: what the store gave or a miss made, what hiding it makes, and what the store then keeps under its texts'
/// digest. For the tests of decision 0275.
#[cfg(any(test, feature = "test-hooks"))]
pub fn combine_handed(read: &Arc<crate::code_rule_dsl::logic::program_image::Version>) -> Result<(Arc<crate::code_rule_dsl::logic::program_image::Version>, Arc<crate::code_rule_dsl::logic::program_image::Version>, Option<Arc<crate::code_rule_dsl::logic::program_image::Version>>)> {
    let text = crate::code_rule_dsl::logic::rr::print_version(read)?;
    let none = added::Added::default();
    let key = texts_digest(&[text.as_str()], &[None], &none, true);
    let made = combine_stored_version(&[text.as_str()], &none, &key, Some(read))?;
    let hidden = combine_tail(&[text.as_str()], &none, Some(read), None)?.0;
    let kept = phases::reading_store().and_then(|store| {
        store.settle(&combined::queued(&key));
        combined::lookup_version(&store, &key).ok().flatten()
    });
    Ok((made, hidden, kept))
}

/// The version given `edit`'s edit of its fields (`fields::Edit`, decision 0276 §3): what the edit states, the rest
/// the version's. An edit that states nothing leaves the version as it is.
fn edit_fields(v: &mut Arc<crate::code_rule_dsl::logic::program_image::Version>, edit: impl FnOnce(&mut Edit<'_>) -> Result<()>) -> Result<()> {
    let next = {
        let mut e = Edit::on(v);
        edit(&mut e)?;
        e.finish().map_err(Error::Plan)?
    };
    *v = next;
    Ok(())
}

/// A program prepared for a run (`run_with_options`): pruned, simplified, demanded, lowered, its joins pushed into the
/// chunks, located and split. A function of the combined program's texts, what the run added to it (facts, inputs,
/// outputs), the stage and the dialect; and of the store's atoms, so `interned` is every intern call lowering made,
/// asked again of the store on reuse.
#[derive(Clone)]
pub struct Prepared {
    /// The program before lowering, as the run's readers read it (decision 0281's path, step R): the image of the
    /// tree the preparation passes before lowering made, the last tree the run holds.
    pub source: Arc<crate::code_rule_dsl::logic::program_image::Version>,
    pub vocabulary: Arc<crate::code_rule_dsl::logic::strings::Vocabulary>,
    pub lowered: lower::Lowered,
    pub sets: Vec<(String, Vector<i64>)>,
    /// The `ast` atoms' matchers, by relation (`preparation::text::MatcherRelations`, decision 0106).
    pub matchers: Vec<(String, String, Vec<String>)>,
    pub demanded: Vec<String>,
    pub pushed: Vec<String>,
    /// The exports handed on as parts (decision 0099, `file_local::FactorizeExports`), a line each.
    pub factorized: Vec<String>,
    pub located: std::result::Result<Vec<String>, Vec<String>>,
    pub merged: (usize, usize),
    pub split: crate::code_rule_dsl::typing::file_local::Programs,
    pub interned: Vec<(Vec<String>, Vector<u32>)>,
    /// The decisions preparing made (decision 0269), kept with the program: a run that reuses it states them.
    pub decided: Vec<crate::code_rule_dsl::logic::profile::Decided>,
    /// The sources its programs' texts are kept under, by the store that keeps them (its path): a run that takes it
    /// from memory names them in its manifest as one that read it from the store does.
    pub documents: Arc<parking_lot::Mutex<Vec<(std::path::PathBuf, Vec<crate::content_store::SourceId>)>>>,
    /// The pipelines' runs its preparing run kept (decision 0333): a run that takes it from memory names them, as the
    /// preparing run's manifest did, though that manifest is gone (its scope deleted), and keeps them again in a store
    /// that no longer has them (collected), as `documents` are. None for one read from the store, whose runs the root's
    /// newest manifest of its lane names (`corpus_lane_also`).
    pub runs: Option<Arc<PreparationRuns>>,
    /// The cone of requests of `split`'s cross-file part (`cone_of`), made by the first run that loads documents
    /// and shared by the later ones: it is the split's, as the split is the program's.
    pub(in crate::code_rule_dsl) cone: std::sync::OnceLock<std::result::Result<Arc<Cone>, String>>,
    /// The cross-file part as a session maintains it (`maintained_cross`), made by the first run that keeps it, for
    /// the part it was made of (by digest) and the process's settings of it: a later run of the same part shares it.
    pub(in crate::code_rule_dsl) maintained: std::sync::OnceLock<(MaintainedOf, lower::Lowered)>,
    /// The run's file-local and cross-file parts, and its constants' program (`run_constants`), made by the first run
    /// for the constants it found (`once`): a later run finding the same ones shares them.
    pub(in crate::code_rule_dsl) parts: std::sync::OnceLock<(BTreeSet<String>, RunParts)>,
    /// The per-file memo's strata of the file-local part (`memo::strata`), with the digest of the part they are of
    /// (`memo::program_digest`): made by the first run, or read with the prepared program from the store (decision
    /// 0246 §4); a run whose part is that one adds its options, phases' rows and projection to them.
    pub(in crate::code_rule_dsl) memo_strata: std::sync::OnceLock<([u8; 32], memo::Strata)>,
}

/// A preparing run's pipelines' runs (decision 0333), under their digest (`preparation::runs_digest`).
pub struct PreparationRuns {
    pub named: [u8; 32],
    front: crate::code_rule_dsl::logic::program_image::manager::Run,
    prepared: crate::code_rule_dsl::logic::program_image::manager::Run,
}

impl PreparationRuns {
    /// Kept in `store` (`program_text::record_runs`): its manifest names their sources once the writer stores them.
    fn record(&self, store: &ContentStore) {
        crate::code_rule_dsl::logic::program_text::record_runs(store, &[
            (preparation::run_key(preparation::FRONT, &self.named), &self.front),
            (preparation::run_key(preparation::PREPARATION, &self.named), &self.prepared),
        ]);
    }
}

impl Prepared {
    /// The sources its texts are kept under in the store at `path`, when known (`documents`).
    fn documents_in(&self, path: &std::path::Path) -> Option<Vec<crate::content_store::SourceId>> {
        self.documents.lock().iter().find(|(p, _)| p == path).map(|(_, d)| d.clone())
    }

    fn keep_documents(&self, path: &std::path::Path, documents: &[crate::content_store::SourceId]) {
        let mut all = self.documents.lock();
        all.retain(|(p, _)| p != path);
        all.push((path.to_path_buf(), documents.to_vec()));
    }
}

/// A run's parts made from the prepared split (`Prepared::parts`): file-local, cross-file, and the constants'.
type RunParts = (lower::Lowered, lower::Lowered, Option<(lower::Lowered, Vec<String>)>);

/// What `Prepared::maintained` is made of: the cross-file part's digest and `maintained_cross`'s settings.
type MaintainedOf = (u64, [bool; 2]);

/// The cross-file part's requests answered inside the fixpoint (decision 0065 §2a, `cone_of`): the cone's program
/// (`load`) and the relations it reads, the rest of the part, and each one's version (decision 0244).
pub(in crate::code_rule_dsl) struct Cone {
    load: Arc<crate::code_rule_dsl::logic::program_image::Version>,
    reads: BTreeSet<String>,
    rest: Arc<crate::code_rule_dsl::logic::program_image::Version>,
}

/// A measurement (dev only, `RERAIL_SPLIT_DUMP=<file>`): each cross-file relation of the split, by how its rules read
/// other files, one line each: `relation  own  inherited  output|-  rule`. A rule's own class is the first that holds:
/// `recursive` (its stratum reads itself), `total` (an aggregate with no group variable), `grouped` (an aggregate by
/// a key that is not one document), `negation` (a negated atom on another or any document), `lookup` (atoms on two
/// or more documents, joined by values), `same-unit` (every atom on one document), `config` (no document at all).
/// A relation inherits the worst class of the relations its rules read.
fn dump_split(path: &std::path::Path, split: &crate::code_rule_dsl::typing::file_local::Programs) {
    use crate::code_rule_dsl::logic::program_image::{CmpOp, Lit, LitRef, RuleRef, Slot, TermRef, Version};
    use std::io::Write;
    // The two parts' rules beside it, a line each (printed from their versions, 0276 §6), and the exports.
    let rules = |v: &Version| v.rules().map(|r| format!("{}\n", v.show_rule(r))).collect::<String>();
    // One set of files a program: a batch (`run-policies`) splits several, each to the next free number.
    let stem = path.file_stem().map_or_else(|| "split".into(), |s| s.to_string_lossy().into_owned());
    let n = (0..).find(|n| !path.with_file_name(format!("{stem}-{n}.cross.rerail")).exists()).unwrap_or(0);
    let numbered = path.with_file_name(format!("{stem}-{n}.txt"));
    let path = numbered.as_path();
    let _ = std::fs::write(path.with_extension("local.rerail"), rules(&split.versions.local));
    let _ = std::fs::write(path.with_extension("cross.rerail"), rules(&split.versions.cross));
    let _ = std::fs::write(path.with_extension("exports.txt"), split.exports.join("\n"));
    // Why each cross-file relation is: the first rule the split found not to stay on one document.
    let _ = std::fs::write(path.with_extension("causes.txt"), split.causes.iter().map(|(r, c)| format!("{r}\t{c}\n")).collect::<String>());
    const ORDER: [&str; 10] = ["config", "same-unit", "union", "recursive-local", "lookup", "exists", "grouped", "total", "recursive", "-"];
    let rank = |c: &str| ORDER.iter().position(|o| *o == c).unwrap_or(0);
    let cross = &split.versions.cross;
    let placed = super::body::Placed::whole(Arc::clone(cross));
    let (Ok(f), Ok(sccs)) = (placed.fields(), placed.components()) else { return };
    let scc_of = |rel: &str| sccs.iter().find(|s| s.contains(rel));
    let head = |r: RuleRef<'_>| cross.rel_name(r.head().rel());
    let derived: BTreeSet<String> = cross.rules().map(|r| head(r).to_owned()).collect();
    // The columns of a relation that name a document or a node of one (a node id holds its document).
    let carriers = |rel: &str| -> Vector<usize> {
        let mut c: BTreeSet<usize> = split.same_doc.get(rel).or_else(|| split.locations.get(rel)).cloned().unwrap_or_default().into_iter().collect();
        c.extend(f.types(rel).iter().enumerate().filter(|(_, t)| **t == "node").map(|(i, _)| i));
        c.into_iter().collect()
    };
    // The variables of a term, of a literal.
    fn term_vars(t: TermRef<'_>, out: &mut BTreeSet<Slot>) {
        match t {
            TermRef::Var(s) => {
                out.insert(s);
            }
            TermRef::Call(_, args) => args.for_each(|a| term_vars(a, out)),
            _ => {}
        }
    }
    let lit_vars = |l: LitRef<'_>| -> BTreeSet<Slot> {
        let mut out = BTreeSet::new();
        match l.view() {
            Lit::Atom(a) => a.args().for_each(|t| term_vars(t, &mut out)),
            Lit::Cmp { l, r, .. } => {
                term_vars(l, &mut out);
                term_vars(r, &mut out);
            }
            Lit::Agg { var, op, over, atom } => {
                out.insert(var);
                out.extend(over);
                out.extend(op.bound());
                atom.args().for_each(|t| term_vars(t, &mut out));
            }
            Lit::Nearest { n, a, .. } => out.extend([n, a]),
            Lit::Ast { document, node, .. } => out.extend([document, node]),
        }
        out
    };
    // Whether a relation's carriers are always on one document: known for base and file-local relations (their
    // same-document columns), and for derived ones the greatest fixpoint of their rules keeping them so.
    let one_doc_known = |rel: &str| !derived.contains(rel) && split.same_doc.contains_key(rel);
    // The classes of a rule's carrier variables, joined where an atom on one document holds both; `None` when some
    // literal is on any document (a wildcard or constant in every carrier).
    let classes = |rule: RuleRef<'_>, unit: &BTreeSet<String>| -> Option<usize> {
        let mut parent: HashMap<Slot, Slot> = HashMap::new();
        fn find(p: &mut HashMap<Slot, Slot>, x: Slot) -> Slot {
            let up = *p.entry(x).or_insert(x);
            if up == x {
                return up;
            }
            let r = find(p, up);
            p.insert(x, r);
            r
        }
        let mut seen: BTreeSet<Slot> = BTreeSet::new();
        for a in rule.reads() {
            let rel = cross.rel_name(a.rel());
            let args: Vec<TermRef<'_>> = a.args().collect();
            let vars: Vec<Slot> = carriers(rel).into_iter().filter_map(|c| args.get(c).and_then(|t| t.var())).collect();
            if vars.is_empty() {
                if !carriers(rel).is_empty() {
                    return None;
                }
                continue;
            }
            seen.extend(vars.iter().copied());
            if one_doc_known(rel) || unit.contains(rel) {
                let r0 = find(&mut parent, vars[0]);
                for v in &vars[1..] {
                    let r = find(&mut parent, *v);
                    parent.insert(r, r0);
                }
            }
        }
        // `$a = $b` names one value twice.
        for l in rule.body() {
            if let Lit::Cmp { l: TermRef::Var(a), op: CmpOp::Eq, r: TermRef::Var(b) } = l.view() {
                let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
                parent.insert(ra, rb);
            }
        }
        let roots: BTreeSet<Slot> = seen.iter().map(|v| find(&mut parent, *v)).collect();
        Some(roots.len())
    };
    let mut unit: BTreeSet<String> = derived.clone();
    loop {
        let before = unit.len();
        let gone: Vec<String> = cross.rules().filter(|r| unit.contains(head(*r)) && classes(*r, &unit).is_none_or(|n| n > 1)).map(|r| head(r).to_owned()).collect();
        for g in gone {
            unit.remove(&g);
        }
        if unit.len() == before {
            break;
        }
    }
    let own = |rule: RuleRef<'_>| -> &'static str {
        let scc = scc_of(head(rule));
        let recursive = rule.reads().any(|a| scc.is_some_and(|s| s.contains(cross.rel_name(a.rel()))));
        let n = classes(rule, &unit);
        let one = n.is_some_and(|n| n <= 1);
        let lits: Vec<LitRef<'_>> = rule.body().collect();
        let others = |k: usize| -> BTreeSet<Slot> {
            let mut v = BTreeSet::new();
            rule.head().args().for_each(|t| term_vars(t, &mut v));
            for (j, l) in lits.iter().enumerate() {
                if j != k {
                    v.extend(lit_vars(*l));
                }
            }
            v
        };
        // One positive atom with its documents projected away: a union of each document's rows.
        let union = match lits.as_slice() {
            [l] => match l.view() {
                Lit::Atom(a) => {
                    let c = carriers(cross.rel_name(a.rel()));
                    let args: Vec<TermRef<'_>> = a.args().collect();
                    !a.neg() && !c.is_empty() && c.iter().all(|&c| matches!(args.get(c), Some(TermRef::Wild)))
                }
                _ => false,
            },
            _ => false,
        };
        let mut worst = if n == Some(0) { "config" } else if one { "same-unit" } else if union { "union" } else { "lookup" };
        let bump = |c: &'static str, worst: &mut &'static str| {
            if rank(c) > rank(worst) {
                *worst = c;
            }
        };
        for (k, l) in lits.iter().enumerate() {
            match l.view() {
                Lit::Agg { var, over, atom, .. } if !one => {
                    let mut g = BTreeSet::new();
                    atom.args().for_each(|t| term_vars(t, &mut g));
                    g.remove(&var);
                    if let Some(o) = over {
                        g.remove(&o);
                    }
                    bump(if g.is_empty() { "total" } else { "grouped" }, &mut worst);
                }
                Lit::Atom(a) if !carriers(cross.rel_name(a.rel())).is_empty() && lit_vars(*l).is_disjoint(&others(k)) => bump("exists", &mut worst),
                _ => {}
            }
        }
        if recursive {
            if rank(worst) <= rank("same-unit") { "recursive-local" } else { "recursive" }
        } else {
            worst
        }
    };
    // Each relation's own class, then inherited through the relations it reads, in stratum order.
    let mut class: HashMap<String, (&'static str, &'static str)> = HashMap::new();
    for scc in sccs.iter() {
        let mut own_worst = "config";
        let mut inherited = "config";
        let mut looped = false;
        for rule in cross.rules().filter(|r| scc.contains(head(*r))) {
            let o = own(rule);
            looped |= o.starts_with("recursive");
            let o = if o == "recursive-local" { "same-unit" } else { o };
            if rank(o) > rank(own_worst) {
                own_worst = o;
            }
            for a in rule.reads() {
                if let Some((_, i)) = class.get(cross.rel_name(a.rel()))
                    && rank(i) > rank(inherited)
                {
                    inherited = i;
                }
            }
        }
        // A recursive stratum is local when every rule of it stays on one document.
        if looped {
            own_worst = if rank(own_worst) <= rank("same-unit") { "recursive-local" } else { "recursive" };
        }
        let inherited = if rank(own_worst) > rank(inherited) { own_worst } else { inherited };
        for rel in scc {
            class.insert(rel.to_string(), (own_worst, inherited));
        }
    }
    let mut out = String::new();
    for rule in cross.rules() {
        let rel = head(rule);
        let (o, i) = class.get(rel).copied().unwrap_or(("config", "config"));
        out.push_str(&format!("{rel}\t{o}\t{i}\t{}\t{}\n", if f.is_output(rel) { "output" } else { "-" }, cross.show_rule(rule).replace('\n', " ")));
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(out.as_bytes());
    }
}

/// The prepared programs kept in the process, by program key, given to `f`: a few of each, one per store whose atoms
/// it holds (`interned`), so a process serving two stores (a session's and another run's) does not prepare again on
/// each switch. A test's are its own thread's: tests run side by side, and one filling the cache clears it
/// (`PREPARED_KEPT`) under another that expects its program kept (`prepared::tests`).
pub fn with_prepared<R>(f: impl FnOnce(&mut HashMap<[u8; 32], Vec<Arc<Prepared>>>) -> R) -> R {
    #[cfg(not(any(test, feature = "test-hooks")))]
    {
        #[derive(Default)]
        struct PreparedCorpora(std::sync::Mutex<HashMap<[u8; 32], Vec<Arc<Prepared>>>>);
        f(&mut crate::code_rule_dsl::logic::profile::shared::<PreparedCorpora>().0.lock().expect("the prepared programs"))
    }
    #[cfg(any(test, feature = "test-hooks"))]
    {
        thread_local! {
            static PREPARED: std::cell::RefCell<HashMap<[u8; 32], Vec<Arc<Prepared>>>> = std::cell::RefCell::default();
        }
        PREPARED.with(|kept| f(&mut kept.borrow_mut()))
    }
}

/// How many programs the process keeps combined, prepared and planned (`combine_version`, `keep_prepared`,
/// `choices::keep`): every program a resident session's check runs (decision 0727), its phases' and its constants' runs
/// among them, so that a check after an edit combines, prepares and plans none again.
pub(in crate::code_rule_dsl) const PROGRAMS_KEPT: usize = 128;
/// And a few stores' of each.
const PREPARED_STORES: usize = 4;

/// Keeps `p`, prepared under `key`, first among that key's.
fn keep_prepared(key: [u8; 32], p: Arc<Prepared>) {
    with_prepared(|kept| {
        if !kept.contains_key(&key) && kept.len() >= PROGRAMS_KEPT {
            kept.clear();
        }
        let all = kept.entry(key).or_default();
        all.retain(|q| q.interned != p.interned);
        all.insert(0, p);
        all.truncate(PREPARED_STORES);
    });
}

/// `combine` of one program already read (`rr::read_file`): the program itself, as a run holds it, never printed and
/// read again (decision 0249).
pub fn combine_read_program(read: &Arc<crate::code_rule_dsl::logic::program_image::Version>) -> Result<Arc<crate::code_rule_dsl::logic::program_image::Version>> {
    combine_tail(&[""], &added::Added::default(), Some(read), None).map(|(v, _)| v)
}

/// The programs `programs` (`.rerail` text) combined, past the process's and the store's kept programs.
pub fn combine_texts(programs: &[&str]) -> Result<Arc<crate::code_rule_dsl::logic::program_image::Version>> {
    combine_tail(programs, &added::Added::default(), None, None).map(|(v, _)| v)
}

pub use guests::Late;

/// The cross part's new atoms (the names it made, `@cat`), to the writer as its rows are derived: a wave of their
/// own, written while the part's kept rows are framed (`retain`), not after them in the part's last wave (decision
/// 0296). None pending (a warm run's), nothing queued.
fn cross_atoms_ahead(store: &ContentStore) {
    if store.atoms_handle().pending() {
        store.queue_atoms_flush();
        crate::content_store::write_back::end_wave(crate::content_store::write_back::Boundary::CrossDerived);
    }
}

/// The store's collection (decision 0053), started once the run's manifest is written: `join` waits for it.
pub struct Collecting(std::thread::JoinHandle<Option<(usize, std::result::Result<String, String>)>>);

impl Collecting {
    /// The passes and their outcome, once the manifest is written and the passes ran; `None` when no pass was due.
    pub fn join(self) -> std::thread::Result<Option<(usize, std::result::Result<String, String>)>> {
        self.0.join()
    }
}

/// Tape value `key`'s entry (decision 0597 rule 8): its text by its digest, and a path of its own, `tape:<grammar>:<key>`
/// (a run admits each path's newest entry before its first wave, `admit_memo_entries`; the waves read them there and
/// in what the run queued, no statement). Its key is its text's (`GuestKeys`, decision 0391).
fn value_entry(_memo: memo::Memo<'_>, grammar: &str, text: &str, key: i64) -> (memo::Content, String) {
    use sha2::{Digest as _, Sha256};
    let digest: [u8; 32] = Sha256::digest(text.as_bytes()).into();
    // The memo is the store's (t33 step 3: a session's too), and the text is the value's own, kept by its digest.
    (memo::Content::Unstored(digest), format!("tape:{grammar}:{key}"))
}

/// `flat`'s rows, `width` values each, as a source (columns `c0`, …).
fn flat_source(width: usize, flat: &[i64]) -> Arc<dyn crate::code_rule_dsl::facts::vtab::Source> {
    let names: Vec<String> = (0..width).map(|c| format!("c{c}")).collect();
    let cols: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut relation = crate::code_rule_dsl::facts::vtab::Relation::new(&cols, rerail_blocks::order::Order::on(0, &[]));
    for row in flat.chunks(width.max(1)) {
        relation.push(row);
    }
    Arc::new(relation)
}

/// The entries of the tape values a chunk's passes made rows of (decision 0597 rule 8): each value whose root a
/// pass ran on (`rr_fresh_roots_<pass>`), with its roots there (`rr_kept_roots_<pass>`) and its rows of each frontier
/// relation (those whose document column, the first, is the value's). A value made no frontier row of has an entry
/// all the same: a later chunk is given its roots, and none of its rows.
///
/// An entry outlives the chunk, whose cells are its own (decision 0724 §9): a node is kept located (`Cells::located`),
/// and read back as the reading chunk's cell (`kept_of`, `kept_nodes`).
fn kept_rows(db: &Connection, v: &crate::code_rule_dsl::logic::program_image::Version, made: &guests::Guests) -> Vec<(i64, String, String, memo::Entry)> {
    let cells = crate::code_rule_dsl::facts::vtab::cells_of(db);
    let located = |x: i64| cells.as_ref().map_or(x, |c| c.located(x));
    // A relation the engine holds is read from it; one a SQL stratum derived, from its table (as a chunk's exports).
    let derived = |rel: &str| -> Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> {
        crate::code_rule_dsl::logic::native::component::derived(db, rel)
            .or_else(|| Rows::of(db, rel, &format!("temp.{}", crate::code_rule_dsl::logic::sql::ident(rel))).ok().map(|r| Arc::new(r) as Arc<dyn crate::code_rule_dsl::facts::vtab::Source>))
    };
    let inputs: Vec<&str> = v.inputs().map(|a| v.text(a)).filter(|r| guests::kept_input(r)).collect();
    let mut by: BTreeMap<i64, memo::Entry> = BTreeMap::new();
    for kept_roots in inputs.iter().filter(|r| r.contains(guests::KEPT_ROOTS)) {
        let Some(rows) = derived(&kept_roots.replace(guests::KEPT_ROOTS, guests::FRESH_ROOTS)) else { continue };
        for i in 0..rows.len() {
            let root = located(rows.value(i, 0));
            let key = rerail_blocks::located::Located::key_wide(root);
            if made.tape_text(key).is_none() {
                continue;
            }
            let e = by.entry(key).or_insert_with(|| memo::Entry { key, ..Default::default() });
            e.rows.entry((*kept_roots).to_owned()).or_insert_with(|| (1, Vector::new())).1.push(root);
        }
    }
    for kept in inputs.iter().filter(|r| r.ends_with(guests::KEPT)) {
        let rel = &kept[..kept.len() - guests::KEPT.len()];
        let Some(rows) = derived(&format!("{rel}{}", guests::TAPE)) else { continue };
        let width = rows.columns().len();
        let nodes = kept_nodes(v, kept, width);
        for i in 0..rows.len() {
            if let Some(e) = by.get_mut(&rows.value(i, 0)) {
                e.rows.entry(rel.to_owned()).or_insert_with(|| (width, Vector::new())).1.extend((0..width).map(|c| if nodes[c] { located(rows.value(i, c)) } else { rows.value(i, c) }));
            }
        }
    }
    by.into_iter()
        .filter_map(|(key, entry)| {
            let (grammar, text) = made.tape_text(key)?;
            Some((key, grammar.to_owned(), text.to_owned(), entry))
        })
        .collect()
}

/// Which of kept input `rel`'s `width` columns are nodes, by its declaration: a kept roots relation's one column is.
fn kept_nodes(v: &crate::code_rule_dsl::logic::program_image::Version, rel: &str, width: usize) -> Vec<bool> {
    let declared: Vec<bool> = v.columns_of(rel).map(|c| c.iter().map(|(_, t)| t == "node").collect()).unwrap_or_default();
    (0..width).map(|c| declared.get(c).copied().unwrap_or(rel.contains(guests::KEPT_ROOTS))).collect()
}

/// A tape value made of a string asked as `grammar` (`Got::New`), counted for rule 8's measure (`tape_texts`): a
/// program (a Vue piece, a file's own) is no tape value and is not counted.
fn tape_text_made(texts: &parking_lot::Mutex<BTreeMap<String, (usize, usize, std::collections::HashSet<[u8; 32]>)>>, grammar: &str, d: &syntax::Document) {
    if !d.guest.as_deref().is_some_and(|g| matches!(g.made, syntax::Made::Tape { .. })) {
        return;
    }
    let mut t = texts.lock();
    let e = t.entry(grammar.to_owned()).or_default();
    e.0 += 1;
    e.2.insert(d.digest);
}

/// An asked phase's held relations (decision 0705) in its file-local part `v`: the derived relations a rule that reads
/// one of the run's rounds' asks reads, itself reading none, with a location column (an entry holds a row by its
/// document), and none of the exports, which entries hold already. The asks are the handed relations `handed` names
/// of the phase under way (`{phase}__R`). A later round's partial hits read these from their entries (`wanted_cone`):
/// they derive the asks' rules alone, not the definitions and names those rules read.
///
/// And, apart, the exports such a rule reads: an entry holds an export's rows by file as it holds a held relation's,
/// so the cone stops at them too. (A rule the split relays to its located form reads what its relation read inlined:
/// py_names' `answer_at` reads `sig`, an export of the part, where `answer` read `named`, a held relation.)
fn asked_held<'a>(v: &crate::code_rule_dsl::logic::program_image::Version, handed: impl Iterator<Item = &'a str>, locations: &BTreeMap<String, Vector<usize>>, exports: &[String], base: &[String], view: &dyn Fn(&str) -> bool) -> (BTreeSet<String>, BTreeSet<String>) {
    let Some(phase) = phases::current() else { return Default::default() };
    let own = format!("{phase}{}", crate::code_rule_dsl::logic::plan::phased::SEP);
    let asks: BTreeSet<&str> = handed.filter(|r| r.starts_with(own.as_str())).collect();
    if asks.is_empty() {
        return Default::default();
    }
    // The relations that read an ask, through any rule.
    let mut asking: BTreeSet<String> = BTreeSet::new();
    loop {
        let before = asking.len();
        for r in v.rules() {
            let head = v.rel_name(r.head().rel());
            if !asking.contains(head) && r.reads().any(|a| { let n = v.rel_name(a.rel()); asks.contains(n) || asking.contains(n) }) {
                asking.insert(head.to_owned());
            }
        }
        if asking.len() == before {
            break;
        }
    }
    let outputs: BTreeSet<&str> = v.outputs().map(|o| v.text(o)).collect();
    // Never a base relation, an input or a view of the tape (`view`), whose rows are read in place (decision 0353),
    // not held in an entry.
    let inputs: BTreeSet<&str> = v.inputs().map(|a| v.text(a)).collect();
    // A relation whose one rule is a view of an input's columns (`node`'s, as `kind` is): held in place, never made.
    let input_view = |n: &str| v.rel(n).is_some_and(|id| {
        let mut rules = v.heads(id);
        matches!((rules.next(), rules.next()), (Some(r), None) if crate::code_rule_dsl::logic::plan::input_view_shape(v, r, |x| inputs.contains(x)).is_some())
    });
    let read: BTreeSet<&str> = v
        .rules()
        .filter(|r| asking.contains(v.rel_name(r.head().rel())))
        .flat_map(|r| r.reads().map(|a| v.rel_name(a.rel())).collect::<Vec<_>>())
        .filter(|n| !asking.contains(*n) && !asks.contains(n) && !inputs.contains(n) && !base.iter().any(|b| b == n) && !view(n) && !input_view(n))
        .filter(|n| v.rel(n).is_some_and(|id| v.heads(id).next().is_some()) && locations.get(*n).is_some_and(|l| !l.is_empty()))
        .collect();
    let exported = |n: &str| exports.iter().any(|e| e == n);
    let held = read.iter().filter(|n| !exported(n) && !outputs.contains(*n)).map(|n| (*n).to_owned()).collect();
    (held, read.iter().filter(|n| exported(n)).map(|n| (*n).to_owned()).collect())
}

/// `local` with only the rules `wanted` are derived from (decision 0225 §2): what a chunk of partial memo hits runs.
/// A part of `local`'s version by the cone's relations (decision 0244), found from the version's rules: no tree is
/// decoded or copied. `local` is a split's file-local part, never maintained, so it always has one. A relation of
/// `held` the cone reaches and does not want is an input of the part: its rows are the entries' (decision 0705).
fn wanted_cone(local: &lower::Lowered, wanted: &BTreeSet<String>, held: &BTreeSet<String>) -> lower::Lowered {
    wanted_cone_keeping(local, wanted, held, &BTreeSet::new())
}

/// `wanted_cone`, with `kept` (outputs at the boundary) inputs and outputs of the cone whether or not a rule in it reads them.
fn wanted_cone_keeping(local: &lower::Lowered, wanted: &BTreeSet<String>, held: &BTreeSet<String>, kept: &BTreeSet<String>) -> lower::Lowered {
    use crate::code_rule_dsl::logic::program_image::{Builder, Lit, PartFields};
    let boundary = |rel: &str| held.contains(rel) && !wanted.contains(rel);
    let closure = |reads: &dyn Fn(&BTreeSet<String>) -> BTreeSet<String>| {
        let mut cone = wanted.clone();
        loop {
            let more: BTreeSet<String> = reads(&cone).into_iter().filter(|r| !cone.contains(r)).collect();
            if more.is_empty() {
                return cone;
            }
            cone.extend(more);
        }
    };
    {
        let v = local.version.clone();
        // A produced relation reads its request (decision 0065 §2a, as `front::strata` counts it): a cone that reads
        // `parsed` holds the request that asks for it, and its context (decision 0431 §8).
        let about = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::logic::program_image::About>(&v).expect("a version's about rows are read");
        let requests: Vec<(String, String)> = about.answers.iter().map(|(req, by)| (v.rel_name(*by).to_owned(), v.rel_name(*req).to_owned())).collect();
        let cone = closure(&|cone| {
            v.rules()
                .filter(|r| { let head = v.rel_name(r.head().rel()); cone.contains(head) && !boundary(head) })
                .flat_map(|r| {
                    r.body()
                        .filter_map(|l| match l.view() {
                            Lit::Atom(a) | Lit::Agg { atom: a, .. } => Some(v.rel_name(a.rel()).to_owned()),
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                })
                .chain(requests.iter().filter(|(by, _)| cone.contains(by) && !boundary(by)).map(|(_, req)| req.clone()))
                .collect()
        });
        let inside = |rel: &str| cone.contains(rel) && !boundary(rel);
        let inputs: Vec<&str> = v.inputs().map(|a| v.text(a)).chain(cone.iter().map(String::as_str).filter(|r| boundary(r))).chain(kept.iter().map(String::as_str).filter(|r| !cone.contains(*r))).collect();
        let outputs: Vec<&str> = v.outputs().map(|a| v.text(a)).filter(|o| cone.contains(*o) || kept.contains(*o)).collect();
        let answers: BTreeMap<String, Vec<String>> = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::logic::program_image::About>(&v).expect("a version's about rows are read").answers.iter()
            .map(|(req, by)| (v.rel_name(*req).to_owned(), v.rel_name(*by).to_owned()))
            .fold(BTreeMap::new(), |mut m: BTreeMap<String, Vec<String>>, (req, by)| { m.entry(req).or_default().push(by); m });
        let kept: BTreeMap<String, Vec<String>> = answers.iter().filter(|(r, _)| cone.contains(r.as_str())).map(|(r, b)| (r.clone(), b.clone())).collect();
        let made = v.part(inside, &inputs, &outputs, PartFields { natives: &|_| true, lattice: &inside, gates: &inside }).ok().and_then(|p| {
            if kept.len() == answers.len() {
                return Some(p);
            }
            let mut b = Builder::on(&p);
            b.fields().set_answers(&kept);
            b.finish_overlay().ok()
        });
        let made = made.expect("a part of a version by its relations is made");
        local.with_version(made)
    }
}

/// The root's runs whose files' tapes a run reads before its first wave (Q22): its own last, and the phases' between.
const TAPE_RUNS: usize = 4;

/// Records the run's manifest and relations, then starts collection if a pass is due: queued behind the run's
/// writes (decision 0102), so the manifest names only what is written, and the lease on collection is let go
/// once it is.
#[allow(clippy::too_many_arguments)]
pub fn record_run(store: &ContentStore, root: &Path, sources: &[crate::content_store::SourceId], program: &[u8; 32], also: &[[u8; 32]], lane: Option<[u8; 32]>, set: Option<[u8; 32]>, relations: &[(String, String)], late: &Late, reading: Option<crate::content_store::CollectionLease>, outer: bool) -> Result<Option<Collecting>> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    let owner = ThreadStore::owner(root);
    let scope = owner.as_ref().map(|owner| owner.scope.clone())
        .or_else(|| crate::git_workspace::snapshot::analysis_scope(root))
        .or_else(|| (!phase0::active()).then(|| crate::content_store::analysis_scope::directory(root)));
    let (root, sources, also, relations) = (manifest_root(root), sources.to_vec(), also.to_vec(), relations.to_vec());
    let plan = memo::plan_digest(program);
    let batch = phases::batch_plans(&root, plan, &also);
    // A batch collects at its first run alone: the last batch's final manifest names all that batch's plans then. Later,
    // the root's protected manifests (its last two) are this batch's, and name only the policies run so far: the last
    // batch's plans of those still to run were dead, and collected under them (O-store-single-program).
    let first_of_batch = batch.as_ref().is_none_or(|v| v.is_empty());
    let also: Vector<[u8; 32]> = also.into_iter().chain(batch.into_iter().flatten()).collect();
    // A run inside another (a phase's, as phase 1's while the outer run lists its files; the constants') leaves
    // collection to the outer run, which collects after its last wave: here it would run beside the outer run's waves.
    let policy = crate::content_store::CorpusPolicy::of_run();
    let collect = policy.is_some() && outer && first_of_batch;
    // Every lane names a set (decision 0302 §4: a lane with none is an older binary's). A run inside another, or one
    // whose programs name none, is its lane's own set: never superseded, protected as before. A run inside another
    // would otherwise supersede the outer run's lane.
    let set = set.filter(|_| outer).or(lane);
    // The frames a keep decision leaves unreachable are a utility upkeep job's (decision 0227): one a process for the
    // store, finished at the outermost run's end (`upkeep::finish_soon`) if the scheduler has not run it.
    if collect {
        crate::content_store::upkeep::MemoSweep::register_once(store.database_path());
    }
    // A run an analysis run owns (decision 0547) is read under its owner's lease, which holds every collection off
    // until the owner finishes: the owner collects then (`AnalysisRun::finish`). Started here, each of ep2's runs
    // found the lease held and collected nothing, its store growing by every run's plans.
    let collect = collect && owner.is_none();
    // `also`: the outer run's names its nested runs' plans too (`Report::plans`).
    let policy = policy.unwrap_or_default();
    // The sources stored by writes queued before the manifest's, and the texts named meanwhile: the record's item
    // takes them as the writer applies it (`take_named_sources`), with these, named on the run's side.
    let mut sources = sources;
    sources.extend(late.lock().expect("the late sources").iter().copied());
    let publisher = owner.as_ref().map(|owner| owner.membership()).or(scope.as_deref()).unwrap_or_default();
    let key = manifest_key(&root, &plan, publisher);
    let manifest = Manifest {
        root,
        scope,
        owner,
        sources,
        grammar_version: crate::code_rule_dsl::build_ids::grammar_version(),
        tape_format: i64::from(crate::code_rule_dsl::tape::formats::stored_version()),
        plan,
        also,
        lane,
        set,
        now,
        relations,
    };
    // The run's record's item (decision 0306), after every write the run queued: the manifest names only what is
    // written, and the lease on collection is let go once it is (below).
    store.record("the run's manifest", vec![key], &manifest, None, apply_manifest);
    if !collect {
        // A run that collects nothing does not wait for its manifest: the writer lets its lease go once the run's
        // writes are applied. Waiting was phase 1's run waiting on every write it queued (0.23 s of an edit).
        if let Some(reading) = reading {
            store.keep_until_written(reading);
        }
        return Ok(None);
    }
    // Collection works behind the run, as the writer does: on its own connection, beside the waves, which read
    // nothing it writes and wait for none of it (decision 0053). It starts once the manifest is written, which it
    // reads, and the run's lease (which kept collection from what the manifest now names) is let go.
    let path = store.database_path().to_path_buf();
    let thread = rerail_accel::exec::service("rerail-collect", None, move || -> Option<(usize, std::result::Result<String, String>)> {
        crate::code_rule_dsl::logic::profile::behind_the_run();
        let store = match ContentStore::open(&path) {
            Ok(store) => store,
            Err(e) => return Some((0, Err(e.to_string()))),
        };
        store.settle(&key);
        drop(reading);
        match store.corpus_pass_wanted(&policy, now) {
            Ok(true) => {}
            Ok(false) => return None,
            Err(e) => return Some((0, Err(e.to_string()))),
        }
        drop(store);
        // The passes' budget is this thread's CPU time, the work behind the run: time spent waiting out another
        // writer (the memo sweep a decision starts, the run's writer) or for a core on a loaded machine is none of it.
        // On the wall clock, one pass that waited (10 s, a writer's busy deadline) spent it, and the pass after a
        // decision's work, which ends the pass's due state, never ran.
        let started = rerail_prof::thread_cpu();
        let mut passes = 0;
        let outcome = (|| -> std::result::Result<String, crate::content_store::StoreError> {
            let store = ContentStore::open(&path)?;
            let (mut idle, mut kept, mut plan_rows, mut tapes, mut sources) = (0, None, 0, 0, 0);
            let mut observer = None;
            while idle < 2 && rerail_prof::thread_cpu() - started < std::time::Duration::from_millis(200) {
                let pass = store.collect_corpus_pass(&policy, now)?;
                passes += 1;
                idle = if pass.did_work() { 0 } else { idle + 1 };
                kept = pass.kept.or(kept);
                observer = pass.observer.or(observer);
                (plan_rows, tapes, sources) = (plan_rows + pass.plan_rows, tapes + pass.collection.tapes, sources + pass.collection.sources);
            }
            // The observer's store, swept by the pass under the store's lease with what it left live (`observe::collect`).
            let swept = observer.map(|s| format!("; the observer's store: {} cursors, {} answers, {} records, {} output directories and {} rows of its own journal dropped", s.cursors, s.answers, s.records, s.outputs, s.changes)).unwrap_or_default();
            Ok(match kept {
                Some(k) => format!(
                    "{} manifests kept, {} evicted; history {:.1} MB (high water {} MB), protected {:.1} MB; {tapes} tapes, {sources} sources and {plan_rows} memo rows of dead plans deleted{}",
                    k.manifests,
                    k.evicted,
                    k.history_bytes as f64 / 1048576.0,
                    policy.high_water >> 20,
                    k.protected_bytes as f64 / 1048576.0,
                    if idle < 2 { "; more left for later passes" } else { "" }
                ) + &swept,
                None => format!("no decision due; {tapes} tapes, {sources} sources and {plan_rows} memo rows deleted{swept}"),
            })
        })()
        .map_err(|e| e.to_string());
        Some((passes, outcome))
    })
    .map_err(|e| Error::Plan(format!("a collection thread: {e}")))?;
    Ok(Some(Collecting(thread)))
}

/// The key a run's manifest's item is queued under: its root's and plan's.
fn manifest_key(root: &str, plan: &[u8; 32], scope: &str) -> crate::content_store::write_back::Key {
    crate::content_store::write_back::Key::of(&[b"the run's manifest", root.as_bytes(), plan, scope.as_bytes()])
}

/// A run's manifest, as its record holds it (decision 0306).
#[derive(serde::Serialize, serde::Deserialize)]
struct Manifest {
    root: String,
    #[serde(default)]
    scope: Option<String>,
    #[serde(default)]
    owner: Option<crate::content_store::analysis_scope::AnalysisOwner>,
    sources: Vec<crate::content_store::SourceId>,
    grammar_version: i64,
    tape_format: i64,
    plan: [u8; 32],
    also: Vector<[u8; 32]>,
    lane: Option<[u8; 32]>,
    /// The lane's policy set (decision 0302).
    set: Option<[u8; 32]>,
    now: i64,
    relations: Vec<(String, String)>,
}

/// Records a run's manifest and its relations, naming the sources the run's writes stored before it.
fn apply_manifest(cx: &crate::content_store::record::Apply<'_>, body: crate::content_store::record::codec::Body) -> crate::content_store::StoreResult<()> {
    let mut m: Manifest = crate::content_store::record::codec::from_body("the run's manifest", body)?;
    m.sources.extend(cx.store.take_named_sources());
    let new = cx.store.record_corpus_run_retaining(&m.root, &m.sources, m.grammar_version, m.tape_format, m.plan, &m.also, m.lane, m.set, m.now, m.scope.as_deref(), m.owner.as_ref())?;
    // A warm run may move an identical manifest's timestamps (`profile::WARM_WRITES_ALLOWED`), never record a new one.
    if new {
        crate::code_rule_dsl::logic::profile::warm_fault("a new manifest recorded", || format!("{}, {} sources", m.root, m.sources.len()));
    }
    cx.store.record_corpus_relations(m.plan, &m.relations)
}

/// A batch of runs (`tools::run_policies`) is one run for the file observer while it lives: each root is asked of
/// the journal once for the batch, one cookie's wait each, where every policy's run asked again. The batch's runs
/// read the tree as of the batch's first ask; what changes under it meanwhile is named to the next batch.
pub struct ObservedBatch(());

impl ObservedBatch {
    pub fn begin() -> ObservedBatch {
        observe(|o| o.begin());
        ObservedBatch(())
    }
}

impl Drop for ObservedBatch {
    fn drop(&mut self) {
        observe(|o| {
            o.flush();
            o.written();
        });
    }
}

/// Closes a run's connection beside the run (a job on the pool): its close frees what the process kept for it (the bound
/// sources, the engine's relations: `vtab::connection_scope`), which is no step's work. Idle, it holds no lock. Until
/// it is done its file stays open: a run that replaces that file waits for it first (`closes_done`). A connection of
/// no file (in memory) is closed beside and counted nowhere: no run replaces it.
fn close_beside(db: Connection) {
    let Some(file) = db.path().filter(|p| !p.is_empty()).map(|p| closing_key(Path::new(p))) else {
        rerail_accel::exec::drop_beside(db);
        return;
    };
    let closing = crate::code_rule_dsl::logic::profile::machine::<ClosingBeside>();
    *closing.0.0.lock().expect("the closes beside").entry(file.clone()).or_default() += 1;
    rerail_accel::exec::drop_beside(Closing(Some(db), closing, file));
}

/// A database file as the closes beside count it: its directory's real path and its name (SQLite names a
/// connection's file by its full path, a run by the path it was given).
fn closing_key(file: &Path) -> std::path::PathBuf {
    match (file.parent().and_then(|d| std::fs::canonicalize(d).ok()), file.file_name()) {
        (Some(dir), Some(name)) => dir.join(name),
        _ => file.to_path_buf(),
    }
}

/// The connections closing beside the machine's runs (`close_beside`), by their file, and their end (decision 0442:
/// the machine's, as the files they hold open are).
#[derive(Default)]
struct ClosingBeside((std::sync::Mutex<std::collections::HashMap<std::path::PathBuf, usize>>, std::sync::Condvar));

/// A connection closing beside the run: counted under its file until its close is done.
struct Closing(Option<Connection>, std::sync::Arc<ClosingBeside>, std::path::PathBuf);

impl Drop for Closing {
    fn drop(&mut self) {
        drop(self.0.take());
        let (n, done) = &self.1.0;
        let mut n = n.lock().expect("the closes beside");
        if let Some(k) = n.get_mut(&self.2) {
            *k -= 1;
            if *k == 0 {
                n.remove(&self.2);
            }
        }
        drop(n);
        done.notify_all();
    }
}

/// Waits until no connection closing beside a run holds one of `files`: then none of them is open. A file replaced
/// under a connection still closing would be its, and the connection's close deletes its write-ahead log by name: the
/// new store's. Only the files to be replaced are waited for: a wait on every close of the machine ran, on a pool's
/// thread, the other jobs meanwhile, which waited in turn, one stack frame upon another for every run (237 parses of
/// a parallel loop over pack programs overflowed a pool thread's stack). On a thread of the pool it runs the pool's
/// jobs meanwhile (a close may be one of them).
pub fn closes_done(files: &[&Path]) {
    let keys: Vec<std::path::PathBuf> = files.iter().map(|f| closing_key(f)).collect();
    if keys.is_empty() {
        return;
    }
    let held_ = crate::code_rule_dsl::logic::profile::machine::<ClosingBeside>();
    let (n, done) = &held_.0;
    let mut left = n.lock().expect("the closes beside");
    while keys.iter().any(|k| left.contains_key(k)) {
        if rerail_accel::exec::on_pool() {
            drop(left);
            // The pool's help, within the thread's stack (`help_once`): a job run here may wait and help in turn.
            if !rerail_accel::exec::help_once() {
                std::thread::yield_now();
            }
            left = n.lock().expect("the closes beside");
        } else {
            left = done.wait_timeout(left, std::time::Duration::from_millis(10)).expect("the closes beside").0;
        }
    }
}

/// An enclosing evaluation owns the publication decision for this root.
pub fn has_analysis_owner(root: &Path) -> bool {
    ThreadStore::owner(root).is_some()
}

/// Reads requested by this batch alone, even when later batches reuse its source view.
pub fn git_source_reads_complete() -> bool {
    ThreadStore::git_reads().is_none_or(|reads| reads.complete())
}

/// `run` with typing inputs and outputs (`typing`: declarations, dependency summaries, summarizing).
#[allow(clippy::too_many_arguments)]
pub fn run_typed(programs: &[&str], root: &Path, t_facts: Option<&Path>, out: &Path, modes: &str, binding: Binding, chunk_nodes: usize, typing: &Typing) -> Result<Report> {
    run_with_options(programs, root, t_facts, out, modes, binding, chunk_nodes, typing, &serde_json::Value::Null)
}

#[allow(clippy::too_many_arguments)]
/// The documents a run with no store reads from which its text tests' groups of automata are determinized: below,
/// they run on the lazy DFA, whose states are built as its strings reach them.
const DENSE_TEXT_DOCS: usize = 64;

/// The first chunk's nodes (`sizing::FIRST_NODES`), or `RERAIL_PROBE_NODES` (a measurement switch, 0419).
fn probe_nodes() -> usize {
    std::env::var("RERAIL_PROBE_NODES").ok().and_then(|v| v.parse().ok()).unwrap_or(sizing::FIRST_NODES)
}

/// `run_with_options` of a program already read (`tools::run_program`, which read the file): the run holds that
/// program, and is keyed by its digest (`read_key`), never by a print of it (decision 0249).
#[allow(clippy::too_many_arguments)]
pub fn run_read(
    read: &Arc<crate::code_rule_dsl::logic::program_image::Version>,
    root: &Path,
    out: &Path,
    modes: &str,
    binding: Binding,
    chunk_nodes: usize,
    typing: &Typing,
    options: &serde_json::Value,
) -> Result<Report> {
    run_read_handing(read, None, root, out, modes, binding, chunk_nodes, typing, options, None, Default::default())
}

/// Run a policy with in-memory evaluation tables and return its complete output image.
pub fn run_policy_image(program: &Arc<crate::code_rule_dsl::logic::program_image::Version>, root: &Path, binding: Binding, options: &serde_json::Value) -> Result<(Report, Vec<u8>)> {
    let mut image = Vec::new();
    let report = run_read_handing(program, None, root, Path::new(""), "program", binding, 1 << 18,
        &Typing::default(), options, Some(&mut image), Default::default())?;
    Ok((report, image))
}

/// Where the program's columns of a relation the stage held lie among the stage's (decision 0734): `Some(None)` where
/// they are the same, `Some(Some(at))` where the program's preparation kept some of them under the relation's name (each
/// by its name and type, in the program's order), None where any is not the stage's.
fn projection_of(stage: Option<&[(String, String)]>, here: Option<&[(String, String)]>) -> Option<Option<Vec<usize>>> {
    let (stage, here) = (stage?, here?);
    if stage == here {
        return Some(None);
    }
    here.iter().map(|c| stage.iter().position(|s| s == c)).collect::<Option<Vec<usize>>>().map(Some)
}

/// Rows `width` wide, each cut to the columns at `pick`: a row the cut makes again is kept once, a relation's rows being
/// a set.
fn project_rows(width: usize, values: &[i64], pick: &[usize]) -> Vector<i64> {
    let cut: Vec<i64> = values.chunks_exact(width).flat_map(|r| pick.iter().map(move |&c| r[c])).collect();
    let mut distinct: rustc_hash::FxHashSet<&[i64]> = Default::default();
    let mut out = Vector::with_capacity(cut.len());
    for r in cut.chunks_exact(pick.len().max(1)).filter(|r| distinct.insert(*r)) {
        out.extend(r.iter().copied());
    }
    out
}

/// Decision 0431 R9: a finding placed at a node no file holds (a tape value's: a string a rule parsed) has no place,
/// so the run is refused, naming the clauses (`rr_unplaced`, the findings' lowering), not dropped.
fn refuse_unplaced(out: &Path) -> Result<()> {
    let Ok(rows) = output::shown(out, crate::code_rule_dsl::logic::rr::UNPLACED) else { return Ok(()) };
    if rows.is_empty() {
        return Ok(());
    }
    let clauses: Vec<&str> = rows.iter().filter_map(|r| r.first().map(String::as_str)).collect();
    Err(Error::Plan(format!(
        "findings of {} are placed at a tape value's node, which no file holds (decision 0431): place them through the string (`guest_place`, or at the string)",
        clauses.join(", ")
    )))
}

#[allow(clippy::too_many_arguments)]
/// The runner the language's root and phase 0 call (`base::Runner`, `RUNNER`): this root's own runs. The program's
/// composition registers it (boot), as this crate's test binary does.
pub struct Corpus;

impl Runner for Corpus {
    fn run_handed(&self, programs: &[&str], parsed: &[crate::code_rule_dsl::logic::settings::Parsed], read: Option<&Arc<crate::code_rule_dsl::logic::program_image::Version>>, sources: Option<&texts::Sources>, root: &Path, t_facts: Option<&Path>, out: &Path, modes: &str, binding: Binding, chunk_nodes: usize, typing: &Typing, options: &serde_json::Value, image: Option<&mut Vec<u8>>, phase: FactPhase<'_>) -> Result<Report> {
        run_handed(programs, parsed, read, sources, root, t_facts, out, modes, binding, chunk_nodes, typing, options, image, phase)
    }
}

pub fn run_handed(
    programs: &[&str],
    parsed: &[crate::code_rule_dsl::logic::settings::Parsed],
    read: Option<&Arc<crate::code_rule_dsl::logic::program_image::Version>>,
    sources: Option<&texts::Sources>,
    root: &Path,
    t_facts: Option<&Path>,
    out: &Path,
    modes: &str,
    binding: Binding,
    chunk_nodes: usize,
    typing: &Typing,
    options: &serde_json::Value,
    mut image: Option<&mut Vec<u8>>,
    phase: FactPhase<'_>,
) -> Result<Report> {
    // The corpus root by one name, its canonical one, as each part keyed by it names it (the observer's roots, a
    // `World`'s, the run's reuse and constants keys): a root named by an alias (`/tmp`, `/var` on macOS) was read
    // by the alias and watched by both names, and the run after a cold one wrote the alias's first cursor
    // (`RERAIL_WARM`), the cold run having watched the directory above it, the store's own.
    let root = &dunce::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    // The `RERAIL_*` switches stay as they are until the run ends: a test sets them only while no run reads them.
    let _switches = switches::reading();
    let _images = crate::code_rule_dsl::logic::rr::HoldImages::enter();
    let git_batch = crate::git_workspace::snapshot::StorageBatch::begin(root).map_err(|error| Error::Plan(error.to_string()))?;
    // Upkeep yields to the run (decision 0190 §8): this process's, and other processes' over its store and the cost
    // statistics, stop at their next check, their work left due, until the run ends.
    let store_file = tape_cache_path();
    let costs_file = crate::code_rule_dsl::logic::costs::file();
    let files: Vec<&Path> = store_file.iter().chain(&costs_file).map(std::path::PathBuf::as_path).collect();
    let stopping = crate::code_rule_dsl::logic::profile::span(|| "upkeep stops for the run (the store's collection)".into());
    let mut under_way = Some(rerail_accel::upkeep::run_begins(&files));
    drop(stopping);
    let lifecycle_start = usage();
    // Library and test callers do not pass through the CLI's or Node's setup: the one block policy, before the run's
    // first block.
    crate::threads::configure();
    // Whether the native strata may be placed on the device (`plan::placement`, decision 0095), for this run.
    let _device = super::placement::set_device(binding == Binding::Metal);
    // The corpus root and the rule library are watched (decision 0105): what the journal says is unchanged under
    // them is not statted.
    let library = crate::code_rule_dsl::logic::rr::library();
    let library = dunce::canonicalize(&library).unwrap_or(library);
    // Phase 0's root is an empty placeholder (`phase0`): asked up front, the journal waited for a cookie of a busy
    // temporary directory every run (2 s when the event came late). A read under it is watched as it comes
    // (`watch_above`).
    let watched: Vec<std::path::PathBuf> = if phase0::active() { vec![library] } else { vec![root.to_path_buf(), library] };
    let watching = crate::code_rule_dsl::logic::profile::span(|| "watch the corpus and the library".into());
    let before = observe(|o| {
        o.begin();
        o.watch(&watched);
        o.counts
    });
    drop(watching);
    let lifecycle_observed = usage();
    // Phase 0 first: each text's include graph, from `bootstrap.rerail`'s run, before anything reads a text (the later
    // reads keep it while its files hold).
    // Resolve `components.rerail` only when the program or one of its modules can use
    // it, before the main run takes its execution lock.
    let seeding = crate::code_rule_dsl::logic::profile::span(|| "phase 0: the texts' include graphs".into());
    // Each text read once here (`Texts`): its seed and its graph, its names when the cutoff asks.
    let texts = match read {
        Some(read) => Texts::of_read(programs, read),
        None => Texts::of_parsed(programs, parsed)?,
    };
    let texts = Texts {
        sources,
        phase,
        ..texts
    };
    let mut component_seeded = false;
    if !phase0::active() {
        let graphs = &texts.derived;
        // Includes alone do not imply component demand. Inspect each observed
        // module once; comments can conservatively request preparation. Missing
        // or malformed modules remain the parser's error, not a proof of no demand.
        let uses_components = |text: &str| text.contains("rr_cx_");
        let modules: BTreeSet<_> = graphs.iter().flat_map(|g| g.digests.keys()).collect();
        // A handed program, by its own settings and relations: its key is no text to search.
        let read_uses = |v: &Arc<crate::code_rule_dsl::logic::program_image::Version>| {
            v.declared_names().iter().any(|r| r.starts_with("rr_cx_"))
                || v.rules().any(|r| r.body().filter_map(|l| l.atom()).any(|a| v.rel_name(a.rel()).starts_with("rr_cx_")))
        };
        component_seeded = read.map_or_else(|| programs.iter().any(|t| uses_components(t)), read_uses) || modules.into_iter().any(|path| {
            observe(|o| o.read(path)).is_none_or(|(bytes, _)| {
                std::str::from_utf8(&bytes).map_or(true, uses_components)
            })
        });
        if component_seeded
            && let Ok(components) = crate::code_rule_dsl::logic::rr::library().join("components.rerail").canonical() {
                phase0::graph(&phase0::Seed::File(components))?;
            }
    }
    drop(seeding);
    let lifecycle_seeded = usage();
    // Phase 0's cutoff (`reuse`): a run whose every read is as it was writes the outputs it wrote.
    let reuse = reuse::wanted(options, typing, t_facts);
    let frame_key = if reuse { Some(reuse::key_of(&texts, root, options, modes, typing)?) } else { None };
    let kept = match &frame_key { Some(key) => reuse::reused(&texts, key, root, out, typing, options, image.as_deref_mut()).map(|r| r.map(|r| Report { frame: Some(*key), ..r })), None => Ok(None) };
    let report = match kept {
        // A profiled run that the cutoff answered writes its profile too: the lifecycle below appends to it.
        Ok(Some(report)) if crate::code_rule_dsl::logic::profile::on() && !phase0::active() && runs_under_way() == 0 => {
            // A long-lived process may still have observations from its last evaluation.
            // A cutoff performs no join work on this snapshot.
            let _sources = crate::code_rule_dsl::logic::profile::author_joins::Sources::enter(Default::default());
            match crate::code_rule_dsl::logic::profile::directory() {
                Some(dir) => crate::code_rule_dsl::logic::profile::report::write(&dir, "Profile of a corpus run the whole-run cutoff answered: every read as the last run left it, its outputs written again\nThe engine reused the findings without evaluating joins. This run has no new join measurements.\n")
                    .map_err(|e| Error::Plan(format!("profile: {e}")))
                    .map(|()| report),
                None => Ok(report),
            }
        }
        Ok(Some(report)) => Ok(report),
        Err(e) => Err(e),
        Ok(None) => {
            // The run's manifest names its frame (`reuse::Naming`), kept once it ends.
            let _naming = frame_key.map(reuse::Naming::enter);
            run_observed(&texts, root, t_facts, out, modes, binding, chunk_nodes, typing, options, image.as_deref_mut()).and_then(|mut report| {
                refuse_unplaced(out)?;
                // The outputs as written, moved to the frame.
                let written = report.outputs_image.take();
                if let Some(key) = &frame_key {
                    reuse::record(&texts, key, root, out, options, &report, image.as_deref().map(|b| b.as_slice().into()).or(written.map(Into::into)))?;
                    return Ok(Report { frame: Some(*key), ..report });
                }
                Ok(report)
            })
        }
    };
    let lifecycle_executed = usage();
    // Phase 0's observations, written once the run has read everything (they may lag the run, never lead it).
    let did = {
        let _s = crate::code_rule_dsl::logic::profile::span(|| "phase 0's observations written".into());
        let did = observe(|o| {
            o.flush();
            // Flush queues the final observations. Waiting before it leaves a cold
            // observer store when the process exits immediately after this run.
            if !phase0::active() { o.written(); }
            o.counts.since(&before)
        });
        // The outermost run's last writes, its whole-run record (`reuse::record`) and this flush, are queued after
        // `run_observed` waited for the observer: wait for them too, or the process ends with them queued, and the
        // next run finds no record (every warm run evaluated again).
        if !phase0::active() && runs_under_way() == 0 {
            frame::wait_pending();
            crate::content_store::observe::written();
        }
        did
    };
    // `RERAIL_OBSERVED`: what the run's observer did, on stderr (the profile is written before this).
    if std::env::var_os("RERAIL_OBSERVED").is_some() {
        eprintln!("rerail: files observed: {did}");
    }
    let lifecycle_written = usage();
    crate::code_rule_dsl::logic::profile::decision("run lifecycle CPU", || {
        let cpu = |a: (f64,f64,f64), b: (f64,f64,f64)| b.0 + b.1 - a.0 - a.1;
        serde_json::json!({"root":root,"componentGraphRequested":component_seeded,"observer":cpu(lifecycle_start,lifecycle_observed),
            "phase0":cpu(lifecycle_observed,lifecycle_seeded),"execution":cpu(lifecycle_seeded,lifecycle_executed),
            "observerFlush":cpu(lifecycle_executed,lifecycle_written)}).to_string()
    });
    // Read in place: the batch's binding (`StorageBatch`) drops with the run's other guards, in their reverse order.
    if report.is_ok() && let Some(batch) = &git_batch && !batch.is_current() {
        return Err(Error::Plan("Git pack storage changed during rule evaluation".into()));
    }
    // The run is over: upkeep may go on. What the outermost run left due as utility work (the frames its keep
    // decision left unreachable, decision 0227) is done before it returns, unless another run has begun.
    drop(under_way.take());
    if !phase0::active() && runs_under_way() == 0 && store_file.is_some() {
        let _s = crate::code_rule_dsl::logic::profile::span(|| "the run's utility upkeep (decision 0227)".into());
        crate::code_rule_dsl::logic::profile::behind(rerail_accel::upkeep::finish_soon);
    }
    if report.is_ok() && crate::code_rule_dsl::logic::profile::on() && !phase0::active()
        && runs_under_way() == 0
        && let Some(dir) = crate::code_rule_dsl::logic::profile::directory()
    {
        use std::io::Write as _;
        let cpu = |a: (f64,f64,f64), b: (f64,f64,f64)| b.0 + b.1 - a.0 - a.1;
        // A run the whole-run cutoff answered derived nothing and wrote no report of its own: its spans are the report.
        if !dir.join("profile.txt").exists() {
            std::fs::create_dir_all(&dir).map_err(|e| Error::Plan(format!("profile lifecycle: {e}")))?;
            crate::code_rule_dsl::logic::profile::report::write(&dir, "Profile of a corpus run that derived nothing (the whole-run cutoff answered it)\n\n").map_err(|e| Error::Plan(format!("profile lifecycle: {e}")))?;
        }
        let mut file = std::fs::OpenOptions::new().append(true).open(dir.join("profile.txt")).map_err(|e| Error::Plan(format!("profile lifecycle: {e}")))?;
        writeln!(file, "\n== Whole run lifecycle (process CPU, including workers)\nobserver {:.6} s; include graphs {:.6} s; execution {:.6} s; final observations {:.6} s\nThese intervals partition the run; do not add them to nested span totals.",
            cpu(lifecycle_start,lifecycle_observed),cpu(lifecycle_observed,lifecycle_seeded),
            cpu(lifecycle_seeded,lifecycle_executed),cpu(lifecycle_executed,lifecycle_written))
            .map_err(|e| Error::Plan(format!("profile lifecycle: {e}")))?;
    }
    report.map(|mut r| {
        r.files_observed = did;
        r
    })
}

/// The run's message templates, by (policy, clause): its texts' (`rr::message_templates`), which a program read from
/// the store may predate; then the program's own `.message` settings, by clause, for a finding no text declares.
fn message_templates(programs: &[&str], files: &[Option<Arc<crate::code_rule_dsl::logic::rr::from_tape::RrFile>>], settings: &[(String, String)]) -> HashMap<(String, String), String> {
    let mut templates: HashMap<(String, String), String> = HashMap::new();
    for (_, text) in settings.iter().filter(|(k, _)| k == crate::code_rule_dsl::logic::rr::lower::findings::MESSAGE) {
        if let Some((clause, template)) = crate::code_rule_dsl::logic::rr::setting_template(text) {
            templates.entry((String::new(), clause)).or_insert(template);
        }
    }
    // Off each text's parse, the run's (`Texts::files`).
    for (i, text) in programs.iter().enumerate() {
        for (policy, clause, template) in crate::code_rule_dsl::logic::rr::message_templates_of(text, files.get(i).and_then(Option::as_ref)) {
            templates.insert((policy, clause), template);
        }
    }
    templates
}

/// `part`'s rows of a finding's relation (`rr::lower`'s `diagnostic_rule`) with their message made from their policy's
/// and clause's template and their last holes' values (`findings::HOLE`), each as the message shows it (`shown_value`,
/// the program's own texts `literals`; a `_text` hole holds a node's text, `findings::TEXT_HOLE`), and those columns
/// dropped: the message's words are the writer's, not the program's (decision 0225 §3).
///
/// A hole of a node path (`findings::PATH_HOLE`: `kinds[j]` is its suffix, `_path`, `_path_file` or `_path_line`)
/// holds the path's text, and `paths` reads it in its document's tape: spelled, its file, or its line.
/// A run of one dialect of a language of several writes no finding in another dialect's file, which it read as text
/// and that dialect's run reports (`lane::reporter`, decision 0337).
fn compose_messages(part: &output::Rows, kinds: &[&str], templates: &HashMap<(String, String), String>, paths: &dyn Fn(&str, &str) -> String, literals: &RuleLiterals) -> output::Rows {
    use crate::code_rule_dsl::logic::rr::lower::findings::{message_of, MESSAGE_COLUMN, PATH_COLUMN};
    let w = part.width();
    let kept = w.saturating_sub(kinds.len());
    let text = |i: usize, c: usize| match part.cell(i, c) {
        output::Cell::Text(t) => t.to_owned(),
        output::Cell::Int(v) => v.to_string(),
    };
    let reported = lane::reporter();
    let mut composed = output::Rows::new(part.types()[..kept].to_vec());
    for i in (0..part.len()).filter(|&i| reported(&text(i, PATH_COLUMN))) {
        let values: Vec<String> = (kept..w)
            .zip(kinds)
            .map(|(c, kind)| {
                if kind.starts_with("_path") {
                    paths(&text(i, c), kind)
                } else {
                    shown_value(&text(i, c), *kind == "_text", literals)
                }
            })
            .collect();
        let (policy, clause) = (text(i, 0), text(i, 1));
        let message = match templates.get(&(policy, clause.clone())).or_else(|| templates.get(&(String::new(), clause))) {
            Some(t) => message_of(t, &values),
            None => values.concat(),
        };
        let cells: Vec<output::Cell<'_>> = (0..kept).map(|c| if c == MESSAGE_COLUMN { output::Cell::Text(&message) } else { part.cell(i, c) }).collect();
        composed.push(&cells);
    }
    composed
}

/// What a run's program states itself, as a finding's message reads it (`shown_value`). `long`: its texts that a
/// message's length cut would shorten (longer than `MESSAGE_CAPTURE_CHARS`). `sentences`: each sentence a rule
/// composes with `cat`, as its pieces: its texts, and a slot for each other value (nested `cat`s written in). Texts
/// are the strings of its rules (its own file's, the files beside it and the libraries it includes) and of the facts
/// it writes out; not those of rows the run reads from outside the program: a repository file an `.input` names, the
/// run's settings (`env`, which `rerail.env` gives), its tool calls, typing's declarations, and what an earlier phase
/// handed on (`<phase>__<export>`). Made once for a run's program (`run_observed`).
struct RuleLiterals {
    long: std::collections::HashSet<String>,
    sentences: Vec<Sentence>,
}

/// A sentence a rule composes with `cat`: its pieces, `Some` a text of the program and `None` a slot, and its regex,
/// compiled at the first value that may be one (`Sentence::matches`).
struct Sentence {
    pieces: Vec<Option<String>>,
    regex: std::cell::OnceCell<Option<regex::Regex>>,
}

/// How many sentences `shown_value` tries a value against, at most: those whose texts the value holds, in the
/// program's order. A value none of them is is cut.
const SENTENCES_TRIED: usize = 32;

impl Sentence {
    /// Whether `value` is this sentence whole, each slot holding at most `MESSAGE_CAPTURE_CHARS` characters of one line
    /// or one of the program's long texts whole (`long`, as a regex's alternatives). The regex is anchored at both
    /// ends and each slot bounded, so the checkout's text a slot holds runs no further than a capture does, however
    /// often it repeats the sentence's own texts; the regex crate matches in linear time.
    fn matches(&self, value: &str, long: &str) -> bool {
        let candidate = self.pieces.iter().flatten().all(|text| value.contains(text.as_str()))
            && self.pieces.first().is_none_or(|p| p.as_deref().is_none_or(|text| value.starts_with(text)))
            && self.pieces.last().is_none_or(|p| p.as_deref().is_none_or(|text| value.ends_with(text)));
        if !candidate {
            return false;
        }
        let regex = self.regex.get_or_init(|| {
            let slot = format!("(?:[^\\n]{{0,{}}}{long})", crate::code_rule_dsl::lines::MESSAGE_CAPTURE_CHARS);
            let body: String = self.pieces.iter().map(|p| p.as_deref().map_or_else(|| slot.clone(), regex::escape)).collect();
            regex::Regex::new(&format!(r"\A{body}\z")).ok()
        });
        regex.as_ref().is_some_and(|r| r.is_match(value))
    }
}

impl RuleLiterals {
    fn of(v: &crate::code_rule_dsl::logic::program_image::Version) -> RuleLiterals {
        use crate::code_rule_dsl::logic::program_image::{Cell, Lit, TermRef};
        fn pieces(v: &crate::code_rule_dsl::logic::program_image::Version, t: TermRef<'_>, out: &mut Vec<Option<String>>) {
            match t {
                TermRef::Call(f, args) if v.text(f) == "concat" => args.for_each(|a| pieces(v, a, out)),
                TermRef::Str(a) => {
                    let s = v.text(a);
                    match out.last_mut() {
                        Some(Some(text)) => text.push_str(s),
                        _ => out.push(Some(s.to_owned())),
                    }
                }
                _ => out.push(None),
            }
        }
        fn term(v: &crate::code_rule_dsl::logic::program_image::Version, t: TermRef<'_>, texts: &mut BTreeSet<String>, sentences: &mut BTreeSet<Vec<Option<String>>>) {
            match t {
                TermRef::Str(a) => {
                    texts.insert(v.text(a).to_owned());
                }
                TermRef::Call(f, args) => {
                    if v.text(f) == "concat" {
                        let mut out = Vec::new();
                        pieces(v, t, &mut out);
                        if out.iter().flatten().any(|text| !text.is_empty()) {
                            sentences.insert(out);
                        }
                    }
                    args.for_each(|a| term(v, a, texts, sentences));
                }
                _ => {}
            }
        }
        let (mut texts, mut sentences) = (BTreeSet::new(), BTreeSet::new());
        for rule in v.rules() {
            rule.head().args().for_each(|t| term(v, t, &mut texts, &mut sentences));
            for literal in rule.body() {
                match literal.view() {
                    Lit::Atom(a) | Lit::Agg { atom: a, .. } => a.args().for_each(|t| term(v, t, &mut texts, &mut sentences)),
                    Lit::Cmp { l, r, .. } => [l, r].into_iter().for_each(|t| term(v, t, &mut texts, &mut sentences)),
                    Lit::Nearest { .. } | Lit::Ast { .. } => {}
                }
            }
        }
        let read: BTreeSet<String> = v
            .setting_values("input")
            .into_iter()
            .filter_map(|s| s.split_once('(').map(|(rel, _)| rel.trim().to_owned()))
            .chain(["input_error", "env", "declared_ret"].map(str::to_owned))
            .chain(crate::code_rule_dsl::logic::rr::lower::TOOL_CALLS.map(str::to_owned))
            .collect();
        for rel in v.fact_names().into_iter().filter(|rel| !read.contains(rel.as_str()) && !rel.contains("__")) {
            let Some(facts) = v.find(&rel).and_then(|a| v.facts(a)) else { continue };
            for row in facts.rows() {
                for cell in row {
                    if let Cell::Str(a) = cell {
                        texts.insert(v.text(a).to_owned());
                    }
                }
            }
        }
        let long = |s: &String| s.chars().count() > crate::code_rule_dsl::lines::MESSAGE_CAPTURE_CHARS;
        RuleLiterals {
            long: texts.into_iter().filter(long).collect(),
            sentences: sentences.into_iter().map(|pieces| Sentence { pieces, regex: std::cell::OnceCell::new() }).collect(),
        }
    }

    /// Whether `value` is the program's own words: one of its long texts whole, or a sentence a rule composes of its
    /// texts around slots of at most `MESSAGE_CAPTURE_CHARS` characters of one line each (`Sentence::matches`), the
    /// first `SENTENCES_TRIED` whose texts it holds tried.
    fn states(&self, value: &str) -> bool {
        if self.long.contains(value) {
            return true;
        }
        let long: String = self.long.iter().filter(|text| !text.contains('\n') && value.contains(text.as_str())).map(|text| format!("|{}", regex::escape(text))).collect();
        self.sentences
            .iter()
            .filter(|s| s.pieces.iter().flatten().all(|text| value.contains(text.as_str())))
            .take(SENTENCES_TRIED)
            .any(|s| if long.is_empty() { s.matches(value, "") } else { Sentence { pieces: s.pieces.clone(), regex: std::cell::OnceCell::new() }.matches(value, &long) })
    }
}

/// A hole's value as a finding's message shows it: its first line, at most `MESSAGE_CAPTURE_CHARS` characters, as a
/// JSON rule's message shows a capture (`lines::message_capture`), so text the rule took from the checkout (a node's,
/// a comment bound to a symbol, a file's line) adds no line of its own and runs on no further. A value that is the
/// program's own words (`RuleLiterals::states`: a rule's advice whole, or a sentence a rule composes around short
/// values of the checkout) shows its first line however long (`lines::message_line`).
fn shown_value(value: &str, node_text: bool, literals: &RuleLiterals) -> String {
    use crate::code_rule_dsl::lines::{message_capture, message_line, MESSAGE_CAPTURE_CHARS};
    if !node_text && value.chars().count() > MESSAGE_CAPTURE_CHARS && literals.states(value) {
        return message_line(value).into_owned();
    }
    message_capture(value).into_owned()
}

/// The documents the writer made to spell node paths (`path_hole`), by file and whether split into its programs: each
/// file's source and documents, made once a run.
type TapesRead = std::sync::Mutex<HashMap<(String, bool), Option<(Arc<str>, Arc<Vec<syntax::Document>>)>>>;

/// A message's node path hole (`compose_messages`): the path, shown as its text (`path_tables::path_text`), read in
/// its document's tape (decision 0722 §7): `_path` its spelling, `_path_file` its file, `_path_line` its node's line.
/// The file is read from the run's snapshot and made into documents as the run makes them (`make`: its tree, or split
/// into its programs where the path's root names a guest's key), once a run (`tapes`). A path its tape no longer has
/// (the file changed, or is no file of the corpus) is shown as it is, with why.
fn path_hole(root: &Path, tapes: &TapesRead, make: &dyn Fn(&str, String, bool) -> Option<Vec<syntax::Document>>, shown: &str, kind: &str) -> String {
    use crate::code_rule_dsl::facts::vtab::syntax::paths;
    let Some(file) = paths::file_of_text(shown) else { return shown.to_owned() };
    if kind == "_path_file" {
        return file.to_owned();
    }
    let base = shown.rsplit_once("\t/").map_or(shown, |(b, _)| b);
    let root_text = paths::root_of(base).unwrap_or(file);
    // A tape value (decision 0431) is parsed again from its grammar and text, its root; it is no file's, so it has
    // no line.
    if let Some((grammar, text)) = paths::tape_of_root(root_text) {
        if kind == "_path_line" {
            return String::new();
        }
        let Some((facts, guest)) = guests::tape_value_again(grammar, &text) else { return format!("{shown} (no tape of {grammar})") };
        let lines = Arc::clone(&facts.lines);
        return paths::spell_text(&facts, Some((&guest, lines)), root_text, shown).map_or_else(|| format!("{shown} (not in its tape)"), |(s, _)| s);
    }
    let guest = root_text.split_once("\t#").and_then(|(_, k)| u32::from_str_radix(k, 16).ok());
    let read = tapes.lock().unwrap_or_else(std::sync::PoisonError::into_inner).entry((file.to_owned(), guest.is_some())).or_insert_with(|| {
        let source = crate::git_workspace::snapshot::read_to_string(root.join(file)).ok()?;
        let docs = make(file, source.clone(), guest.is_some())?;
        Some((Arc::from(source.as_str()), Arc::new(docs)))
    }).clone();
    let Some((source, docs)) = read else { return format!("{shown} (no tape of {file})") };
    let doc = match guest {
        Some(k) => docs.iter().find(|d| d.key == k),
        None => docs.iter().find(|d| d.guest.is_none() && core::facts_tag(&d.facts) != core::TEXT).or_else(|| docs.first()),
    };
    let Some(doc) = doc else {
        let made: Vec<String> = docs.iter().map(|d| format!("{:08x}", d.key)).collect();
        return format!("{shown} (no document of it in {file}: made {})", made.join(", "));
    };
    // A guest is placed in its file through its host's lines, as the batch places it (`made::Docs::whole`).
    let placed = doc.guest.as_deref().map(|g| (g, docs.iter().find(|d| d.key == g.host).map_or_else(|| Arc::clone(&doc.facts.lines), |h| Arc::clone(&h.facts.lines))));
    let Some((spelled, start)) = paths::spell_text(&doc.facts, placed, root_text, shown) else { return format!("{shown} (not in {file}'s tape)") };
    match kind {
        "_path_line" => (source.as_bytes()[..(start as usize).min(source.len())].iter().filter(|&&b| b == b'\n').count() + 1).to_string(),
        _ => spelled,
    }
}

#[allow(clippy::too_many_arguments)]
/// The file name whose chunk's projection fails, in a build for tests: a test of a run whose chunk fails (Q224).
#[cfg(any(test, feature = "test-hooks"))]
pub const FAILS_ITS_CHUNK: &str = "rerail_test_fails_its_chunk.pyi";

fn run_observed(
    given: &Texts<'_>,
    root: &Path,
    t_facts: Option<&Path>,
    out: &Path,
    modes: &str,
    binding: Binding,
    chunk_nodes: usize,
    typing: &Typing,
    options: &serde_json::Value,
    mut captured: Option<&mut Vec<u8>>,
) -> Result<Report> {
    // The run's own state (decision 0441): the caller's run's if one is under way here, else this run's own, returned
    // in its report.
    let own = crate::code_rule_dsl::logic::run::scope(crate::code_rule_dsl::logic::native::width::Settings::from_env);
    // A program whose deferred joins put a document-backed answer in the cross-file part is prepared again with the
    // next deferral (`preparation::Deferral::after_placement`): each try changes one, so the tries are few.
    let replans = preparation::Replans(Some(Default::default()));
    let _replans = crate::code_rule_dsl::logic::profile::bind(replans.clone());
    let mut report = loop {
        let before = replans.0.as_ref().map(|r| r.lock().clone());
        match run_observed_within(given, root, t_facts, out, modes, binding, chunk_nodes, typing, options, captured.as_deref_mut()) {
            Err(Error::Plan(e)) if e.starts_with(REPLAN) && replans.0.as_ref().map(|r| r.lock().clone()) != before => continue,
            r => break r?,
        }
    };
    report.run = own.finish();
    Ok(report)
}

/// The start of the error a preparation returns to be prepared again (`Replans`).
const REPLAN: &str = "prepare again: ";

/// What the profile calls a run (its per-file memo use, its cross part): its phase (`sources`), else the policies its
/// program declares (`policy a, b`), else "the program" (an embedded program, such as Git's inventory). A scan runs
/// several programs; each one's lines are told apart by it. Read only while profiling.
fn run_label(given: &Texts<'_>) -> String {
    if let Some(phase) = phases::current() {
        return phase;
    }
    let ids: Vec<String> = match given.read {
        Some(program) => crate::code_rule_dsl::logic::rr::metadata(&**program)
            .ok()
            .and_then(|m| m["policies"].as_array().map(|ps| ps.iter().filter_map(|p| p["id"].as_str().map(str::to_owned)).collect()))
            .unwrap_or_default(),
        None => given.programs.iter().flat_map(|text| crate::code_rule_dsl::logic::rr::declared_policies(text)).collect(),
    };
    if ids.is_empty() { "the program".to_owned() } else { format!("policy {}", ids.join(", ")) }
}

/// `run_observed`, within the run's own state (`run::scope`).
#[allow(clippy::too_many_arguments)]
fn run_observed_within(
    given: &Texts<'_>,
    root: &Path,
    t_facts: Option<&Path>,
    out: &Path,
    modes: &str,
    binding: Binding,
    chunk_nodes: usize,
    typing: &Typing,
    options: &serde_json::Value,
    captured: Option<&mut Vec<u8>>,
) -> Result<Report> {
    let capturing = captured.is_some();
    let in_memory = capturing || ThreadStore::ephemeral();
    // The run's writes are waves of its own (decision 0259): each sealed at a boundary of the run (`end_wave`), the
    // last as the run ends, and the store takes each in one transaction.
    let _waves = crate::content_store::write_back::run_waves();
    // A run inside another (phase 0's answers, the constants' run): its writes left queued, as a phase's are, for the
    // outer run's end to wait for (its waves are sealed as it ends, `run_waves`).
    let programs = given.programs;
    let process_cpu = || { let u = usage(); u.0 + u.1 };
    let process_started = process_cpu();
    // The store's writer held from the run's start to its end (decision 0102): the handles the run opens and closes on
    // the way (the combined program's) queue their writes and go, and the run's end waits for every one. Declared
    // first, so dropped last.
    let _writer = if keeps_store() { tape_cache_path().map(|p| crate::content_store::write_back::hold(&p)) } else { None };
    // The run's settings, as `env` facts (t21 E4): `<root>/rerail.env`, then the `env` option's `key=value`s (the
    // command line's `--env`).
    let setting = crate::code_rule_dsl::logic::profile::span(|| "the run's settings".into());
    let read = given.read;
    // The texts as the run's keys read them, messages masked (`texts_digest`, decision 0225 §3), each masked once.
    let masked_texts = masked_of(programs, &given.files);
    let masked: &[&str] = &masked_texts.iter().map(|t| t.as_ref()).collect::<Vec<_>>();
    let (settings, _metadata_without_env, mut git_plans) = run_settings(programs, masked, &given.graphs, read, root, options)?;
    let mut added = added::Added::of(&settings, options);
    drop(setting);
    // What the run is of, whichever build runs it: its manifest's lane (`record_corpus_run_lane`).
    let lane: [u8; 32] = {
        use sha2::Digest as _;
        let mut h = sha2::Sha256::new();
        h.update(b"rerail.corpus-lane/v2\0");
        for p in programs {
            h.update((p.len() as u64).to_le_bytes());
            h.update(p.as_bytes());
        }
        added.hash(&mut h);
        h.finalize().into()
    };
    // The lane's policy set (decision 0302): the programs' policies by name (`.policy "<name>"`: an edit of a body
    // keeps them) and the run's options (its dialect, settings, phase marks). A run of the set's programs edited,
    // under the same options, supersedes the set's older lanes over the root, whoever runs it (the command line, a
    // session, a batch). Programs that name no policy name no set: the run's lane is its own (`record_run`).
    let policy: Option<[u8; 32]> = {
        let header = read.map(|read| crate::code_rule_dsl::logic::rr::metadata(&**read)).transpose()?;
        let names: BTreeSet<&str> = match &header {
            Some(header) => header["policies"].as_array().into_iter().flatten().filter_map(|policy| policy["id"].as_str()).collect(),
            None => programs.iter()
                .flat_map(|t| t.lines().filter_map(|l| l.trim_start().strip_prefix(".policy")?.trim_start().strip_prefix('"')?.split('"').next()))
                .collect(),
        };
        (!names.is_empty()).then(|| {
            use sha2::Digest as _;
            let mut h = sha2::Sha256::new();
            h.update(b"rerail.corpus-policy/v2\0");
            for n in &names {
                h.update((n.len() as u64).to_le_bytes());
                h.update(n.as_bytes());
            }
            h.update(options.to_string().as_bytes());
            h.finalize().into()
        })
    };
    // The main thread's own CPU (the chunk builder's jobs' is theirs, below; the jobs the main thread runs for the
    // pool while it waits are not its own, `exec::helped`) and the process's peak RSS.
    let main_usage = || { let (u, s) = thread_usage(); (u - rerail_accel::exec::helped(), s, usage().2) };
    // When the run began: the first phase counts combining.
    let began = main_usage();
    let mut process_last = process_cpu();
    let mut process_phases = vec![("settings", process_last - process_started)];
    let mut phases: Vec<(&'static str, f64, f64, f64, usize)> = Vec::new();
    let mut phase_instructions: Vec<(&'static str, u64)> = Vec::new();
    let mut last = began;
    let mut last_instructions = crate::code_rule_dsl::logic::settings::process_counters().map_or(0, |c| c.0);
    let mut counted = 0;
    let timeline = std::env::var_os("RERAIL_TIMELINE").is_some();
    // A timeline (dev, `RERAIL_TIMELINE`): the run's start, and each section's end as it ends, with the process's CPU
    // it took and the process's instructions retired so far (`i=`, G).
    if timeline {
        eprintln!("RERAIL_TIMELINE {} start: @{:.3} i={:.3}", phases::current().unwrap_or_else(|| "main".into()), crate::code_rule_dsl::logic::profile::timeline_clock(), last_instructions as f64 / 1e9);
    }
    // Decision 0288: each phase's clocks at its bounds; and, for the run that holds the profile, its thread's time by span.
    let mut phase_clock: Vec<(&'static str, crate::code_rule_dsl::logic::profile::PhaseClock)> = Vec::new();
    let mut clock_last = crate::code_rule_dsl::logic::profile::snapshot();
    // The command's time before its run (reading its rules and settings), taken by the command's first run.
    if runs_under_way() == 0 && !phase0::active() && let Some(start) = crate::code_rule_dsl::logic::profile::take_command_start() {
        phase_clock.push(("before", crate::code_rule_dsl::logic::profile::PhaseClock::between(&start, &clock_last)));
    }
    let tracking = std::cell::Cell::new(false);
    let mut phase = |name: &'static str, statements: usize| {
        let process_now = process_cpu();
        let clock_now = crate::code_rule_dsl::logic::profile::snapshot();
        let c = crate::code_rule_dsl::logic::profile::PhaseClock::between(&clock_last, &clock_now);
        clock_last = clock_now;
        match phase_clock.iter_mut().find(|p| p.0 == name) {
            Some(p) => p.1.add(&c),
            None => phase_clock.push((name, c)),
        }
        if tracking.get() {
            crate::code_rule_dsl::logic::profile::run_thread_phase(name);
        }
        // The timeline's line for this section's end (above).
        if timeline {
            eprintln!("RERAIL_TIMELINE {} {name}: {:.3} s CPU @{:.3} i={:.3} mb={}/{}", phases::current().unwrap_or_else(|| "main".into()), process_now - process_last, crate::code_rule_dsl::logic::profile::timeline_clock(), crate::code_rule_dsl::logic::profile::retired_instructions() as f64 / 1e9, crate::code_rule_dsl::prof::footprint_mb(), crate::code_rule_dsl::prof::max_footprint_mb());
        }
        process_phases.push((name, process_now - process_last));
        process_last = process_now;
        let now = main_usage();
        let instructions = crate::code_rule_dsl::logic::settings::process_counters().map_or(0, |c| c.0);
        match phase_instructions.iter_mut().find(|p| p.0 == name) {
            Some(p) => p.1 += instructions - last_instructions,
            None => phase_instructions.push((name, instructions - last_instructions)),
        }
        last_instructions = instructions;
        let n = statements - counted;
        counted = statements;
        match phases.iter_mut().find(|p| p.0 == name) {
            Some(p) => {
                p.1 += now.0 - last.0;
                p.2 += now.1 - last.1;
                p.3 = now.2;
                p.4 += n;
            }
            None => phases.push((name, now.0 - last.0, now.1 - last.1, now.2, n)),
        }
        last = now;
    };
    // A profiled corpus run holds its run's profile (`profile::hold_records`; decision 0442: the records are the run's).
    // A corpus run nested in another on this thread (phase 0's, a phase's, the constants', a bridged program's) and
    // phase 0's own run hold it only when no corpus run of the run does: nested, the profile is the outer one's, and
    // such a run neither resets nor writes it. So does a run behind the run on another thread (`profile::behind`:
    // the test store's template).
    let nested = runs_under_way() > 0 || crate::code_rule_dsl::logic::profile::is_behind();
    let _under_way = UnderWay::enter();
    let _stage = crate::code_rule_dsl::logic::profile::run_begins();
    let _profile = if crate::code_rule_dsl::logic::profile::on() { crate::code_rule_dsl::logic::profile::hold_records() } else { None };
    let profiling = _profile.is_some();
    if profiling {
        crate::code_rule_dsl::logic::profile::reset();
    }
    // The run's thread charged to its spans (decision 0288): the run that holds the profile, not one nested in it.
    if profiling && !nested && !phase0::active() {
        // Tracked from the command's start (`command_begins`): what came before the run is its phase `before`.
        if crate::code_rule_dsl::logic::profile::tracked() {
            crate::code_rule_dsl::logic::profile::run_thread_phase("before");
        } else {
            crate::code_rule_dsl::logic::profile::track_run_thread();
        }
        tracking.set(true);
    }
    let combining = crate::code_rule_dsl::logic::profile::span(|| "parse the program".into());
    // The combined program as a version (decision 0281's path, step 7a): the readers before preparation read its
    // fields where they are (`fields`), and its rules' shape (`shape::Shape`); an edit of them is a version's edit.
    let (mut v, mut texts) = combine_version(programs, masked, &given.graphs, &added, read)?;
    let mut shape = crate::code_rule_dsl::logic::program_image::manager::analysis::<shape::Shape>(&v).unwrap_or_else(|_| Arc::new(shape::Shape::of(&v)));
    // The phases' programs read beside the stages' cut, kept for the plan of the run's phases (below).
    let phases_read = (!nested).then(|| phases::read_ahead(&v, &shape, options)).flatten();
    let git_metadata_only = crate::git_workspace::snapshot::contains(root) && git::metadata_only(&v);
    drop(combining);
    // The cross-file relations of names its per-file rules read are staged (decision 0709): a phase cut from the
    // program, run first with the phases, whose exports the program left reads as placeless inputs.
    // The keys its phases declare are bound first (decision 0705): the stage then probes no export read as a setting.
    let reader_keys = phases::reader_keys(&v, options);
    let reader_keys_digest: [u8; 32] = <sha2::Sha256 as sha2::Digest>::digest(format!("{reader_keys:?}").as_bytes()).into();
    let _reader_keys = crate::code_rule_dsl::logic::plan::phased::bind_keys(reader_keys);
    // Declarations and dependency summaries, as `declared_ret` facts (`corpus::typing`), read from the run's files
    // (`declaration_files`), and the program combined again with them, before it is cut into its stages: a stage reads
    // them (workload.rerail's `gives`, below the staged `gives_at`). Combined again after the cut, the run read the
    // program whole, its staged relations made in its cross part.
    let mut typed = TypingReport::default();
    let mut declared = BTreeMap::new();
    if v.declares("declared_ret") && (!typing.declarations.is_empty() || typing.site.is_some()) {
        let files = declaration_files(&v, root, t_facts, typing, options, git_metadata_only)?;
        let (facts, d) = typing::facts(typing, root, &files, &mut typed)?;
        if !facts.is_empty() {
            added = added.with("declared_ret", facts.into_iter().map(|(q, t)| vec![front::Value::Str(q.into()), front::Value::Str(t.into())]));
            (v, texts) = combine_version(programs, masked, &given.graphs, &added, read)?;
        }
        declared = d;
    }
    // The cone baseline lab's capture: this run's own (`setfix::cone_capture::run`), until it returns.
    let _capture = crate::code_rule_dsl::logic::native::setfix::cone_capture::run();
    cones_report(&v, programs)?;
    // A stage's layers and the relations they share with the program (`cut_stages`).
    let (_stages, _shared) = cut_stages(&mut v, options, &texts, &reader_keys_digest)?;
    shape = crate::code_rule_dsl::logic::program_image::manager::analysis::<shape::Shape>(&v).unwrap_or_else(|_| Arc::new(shape::Shape::of(&v)));
    // Earlier phases' exports it reads (`phases`, decision 0083 §1): each phase runs first, in its own fact space.
    // The constants' own run runs no phase: a constant reads no input (`constants::foldable`), and a phase export is
    // one. Run here, a phase took the constants' option for its own, and wrote none of its exports.
    // Phase 1 (`sources.rerail`, decision 0104) runs first: it loads the source files and the libraries their imports
    // reach, to the imports' fixed point. Its documents are this run's, and every later phase's run inside it: a phase's
    // own run, phase 0's (another tree) and the constants' (no documents) list none of theirs from it. A run given its
    // files (`inputFiles`, T's facts) has no phase 1.
    let language = v.setting_values("language").into_iter().next().map(|value| value.trim_matches('"').to_owned());
    let mut listing: Option<(Vec<String>, &'static str)> = None;
    let mut phase_one_run = None;
    let mut source_checks = Vec::new();
    let mut package_markers = HashMap::new();
    // The source texts the digests read (decision 0300): this run's builder takes them, and phase 1's, handed them,
    // borrows them.
    let own_sources = texts::Sources::default();
    let source_texts = texts::Given { own: &own_sources, handed: given.sources };
    // Phase 1's waves read the store: no run reading ahead writes beside them (`phases::read_ahead`).
    drop(phases_read);
    let phase_one = (|| {
        let prog: &crate::code_rule_dsl::logic::program_image::Version = &v;
        Ok::<_, Error>(if t_facts.is_none()
            && !git_metadata_only
            && options.get("inputFiles").is_none()
            && phases::declared(prog).is_none()
            && !phases::in_phase()
            && !phase0::active()
            && options.get(constants::OWN).is_none()
            && std::env::var("RERAIL_SOURCES_PHASE").map_or(true, |v| v != "off")
        {
            let found = corpus_documents(root, prog, options)?;
            let label = corpus_language(language.as_deref(), typing, &found);
            let mut of_label = found.by_label.get(label).cloned().unwrap_or_default();
            let mut files = found.of(label);
            git_plans.extend(git::verify_sources(root, &mut files, &mut source_checks)?);
            of_label.retain(|path| files.binary_search(path).is_ok());
            // The observer's facts: each source file of the run's grammar, its module, and its content's digest (read
            // only where the observer cannot vouch for it).
            // A Python file's module is the name its package root gives it (`package_root_modules`), as imports name it.
            let (renamed, _) = package_root_modules(root, &files, &mut package_markers);
            // The run's one read of each (decision 0300): the bytes are held for phase 1's and this run's builders.
            let digests = world::bytes_digests_held(&of_label.iter().map(|p| root.join(p)).collect::<Vec<_>>(), Some(&own_sources));
            let stated: Vec<(String, String, String, String)> = of_label
                .into_iter()
                .zip(digests)
                .filter(|(_, c)| !c.is_empty())
                .map(|(p, c)| {
                    let module = renamed.get(&p).cloned().unwrap_or_else(|| crate::code_rule_dsl::facts::vtab::syntax::module(&p));
                    (p, module, label.to_owned(), c)
                })
                .collect();
            listing = Some((files, label));
            if stated.is_empty() {
                None
            } else {
                let _s = crate::code_rule_dsl::logic::profile::span(|| "phase 1: the source files".into());
                let (one, run) = phases::sources(&stated, &own_sources, label, root, modes, binding, chunk_nodes, typing, options)?;
                let (made, libraries) = (one.documents.len(), one.libraries.len());
                crate::code_rule_dsl::logic::profile::decision("phase 1 (sources.rerail)", || {
                    format!("{made} of {} source files are its documents; {libraries} library documents the imports reached", stated.len())
                });
                phase_one_run = Some(run);
                Some(phases::PhaseOneHeld::enter(one))
            }
        } else {
            None
        })
    })();
    let _phase_one = phase_one?;
    // The run's phases run on a thread of their own while this one folds the run's constants and prepares its program
    // (`phases::start`): preparing reads the names of the phases' exports and how they are keyed, which their plan
    // says, never their rows (decision 0738). Their rows and runs are taken where the run first reads them
    // (`under_phased`, below). The program waited for every phase, then prepared alone: on the 50-file data layer, 1.2 s
    // of the main thread after the phases' 3.5 s.
    // A phase's preparation ahead runs none of its stages: it takes what they hand it from their plan, as the run does
    // here (`phases::planned_ahead`), and ends once prepared, before any row is read.
    let started = if options.get(constants::OWN).is_some() { None } else { phases::start(&v, &shape, root, modes, binding, chunk_nodes, typing, options)? };
    let planned_ahead = phases::planned_ahead(&v, &shape, options)?;
    let (mut phased, mut phase_runs, phases_under_way, planned_keys) = match (started, planned_ahead) {
        _ if options.get(constants::OWN).is_some() => (Default::default(), Vec::new(), None, None),
        (Some((under_way, names, keys)), _) => (names.into_iter().map(|rel| (rel, Vec::new())).collect(), Vec::new(), Some(under_way), Some(keys)),
        (None, Some((names, keys))) => (names.into_iter().map(|rel| (rel, Vec::new())).collect(), Vec::new(), None, Some(keys)),
        (None, None) => {
            let (facts, runs) = phases::facts(&*v, &shape, root, modes, binding, chunk_nodes, typing, options)?;
            (facts, runs, None, None)
        }
    };
    // How the phases' exports are keyed in the per-file memo, as they declare it (decision 0705), for the rest of the
    // run: `file_local::setting_by_path` and `setting_by_folder` read them. A phase's own run keeps its reader's.
    let _declared_keys = match &planned_keys {
        Some(keys) => Some(crate::code_rule_dsl::logic::plan::phased::bind_keys(keys.clone())),
        None => (!phase_runs.is_empty()).then(|| crate::code_rule_dsl::logic::plan::phased::bind_keys(phase_runs.iter().flat_map(|r| r.keys.iter().cloned()).collect::<Vec<_>>())),
    };
    // The inputs the run adds beside the phases' (Git's, the analysis history's, the source languages'): over a phase's
    // relation of the same name, as before, when the phases' rows are taken.
    let mut beside_phases: BTreeSet<String> = BTreeSet::new();
    let git_rows = git::inputs(&*v, root, options, &mut source_checks);
    beside_phases.extend(git_rows.keys().cloned());
    phased.extend(git_rows);
    if let Some(history) = analysis_history::Read::needed(&v) {
        let (rows, digest) = history.records()?;
        beside_phases.extend(rows.keys().cloned());
        phased.extend(rows);
        source_checks.push((analysis_history::INPUT.to_owned(), history.key().to_owned(), digest));
    }
    let language_rows = source_languages::inputs(&*v, root, options, &mut source_checks);
    beside_phases.extend(language_rows.keys().cloned());
    phased.extend(language_rows);
    let mut phase_one_run = phase_one_run;
    // A phase's exports are the run's inputs, not its facts: their rows are bound as relations once the program is
    // prepared, so an edit that changes them leaves the program, its prepared plans and its keys as they were.
    // The split takes them as constants of the run (`file_local::run_constant`).
    let add_phased = |prog: &mut Edit<'_>| {
        for rel in phased.keys() {
            prog.b.fields().add_input(rel);
        }
    };
    edit_fields(&mut v, |p| {
        add_phased(p);
        Ok(())
    })?;
    // The Git functors answer from the repository holding this run's root (`strings::git`), for this run only.
    let _git = crate::code_rule_dsl::logic::strings::git::scope(root);
    // The run's constants (`constants`): derived first, over no documents, and given as facts. In the constants' own
    // run, its outputs are those relations.
    // Each fold's frame (`constants`, t33 K4), for the run's manifest to name.
    let constants_frames: std::cell::RefCell<Vec<[u8; 32]>> = Default::default();
    // The components the last fold's own run solved natively, the run's (`Report::native`).
    let constants_native: std::cell::Cell<usize> = Default::default();
    let fold_constants = |v: &mut Arc<crate::code_rule_dsl::logic::program_image::Version>, added: &added::Added| -> Result<(Vec<(String, String, String)>, Vector<[u8; 32]>)> {
        // The run's options, stated first (decision 0665), in the constants' own run too: a test of them is decided
        // before the run.
        let mut rows = crate::code_rule_dsl::facts::repository::Rows::default();
        crate::code_rule_dsl::facts::repository::options(&crate::code_rule_dsl::facts::repository::with_declared(&ProgramFields::settings(&**v), options), &mut rows);
        constants::state_options(v, &rows.option, &rows.option_item)?;
        constants::state_references(v)?;
        cone_capture_setting(v)?;
        state_cones(v)?;
        match options.get(constants::OWN).and_then(|v| v.as_array()) {
            Some(wanted) => {
                let wanted: Vec<String> = wanted.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect();
                *v = constants::as_outputs_of(v, &wanted)?;
                Ok(Default::default())
            }
            None => {
                let (consulted, plans, frame, solved) = constants::fold(v, programs, read, added, root, modes, binding, chunk_nodes, typing, options)?;
                constants_frames.borrow_mut().extend(frame);
                constants_native.set(solved);
                Ok((consulted, plans))
            }
        }
    };
    phase("combine", 0);
    let (folded, constants_plans) = fold_constants(&mut v, &added)?;
    shape = crate::code_rule_dsl::logic::program_image::manager::analysis::<shape::Shape>(&v).unwrap_or_else(|_| Arc::new(shape::Shape::of(&v)));
    phase("constants", 0);
    let t = t_facts.map(|t_facts| Connection::open_with_flags(t_facts, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)).transpose()?;
    // The program's `.language` (above) picks the corpus's files: `.rerail` files only when it names `rr` (decision 0061).
    // The library documents phase 1's imports reached, for a program that reads them (`sources__library`), or those
    // read from their source, for one that reads those (`sources__source_library`): each a loaded document of this
    // run, `(canonical path, module)`.
    let mut libraries: Vec<(String, String)> = Vec::new();
    let (docs, first, label): (Vec<(i64, String)>, HashMap<i64, i64>, &'static str) = match &t {
        Some(t) => {
            let docs: Vec<(i64, String)> = t.prepare("SELECT d, path FROM doc ORDER BY d")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
            let first = t.prepare("SELECT d, min(n) FROM node GROUP BY d")?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
            let label = if docs.first().is_some_and(|(_, p)| p.ends_with(".rs")) { "rust" } else { "python" };
            (docs, first, label)
        }
        None => {
            let already_checked = listing.is_some();
            let (files, label) = if git_metadata_only {
                (Vec::new(), language.as_deref().and_then(crate::code_rule_dsl::language::label_named).unwrap_or("python"))
            } else if let Some(supplied) = options.get("inputFiles") {
                supplied_documents(supplied, root, &*v, language.as_deref(), options)?
            } else {
                let (files, label) = match listing.take() {
                    Some(listed) => listed,
                    None => {
                        let found = corpus_documents(root, &*v, options)?;
                        let label = corpus_language(language.as_deref(), typing, &found);
                        (found.of(label), label)
                    }
                };
                // Phase 1's documents are this run's (above); the constants' own run reads none.
                let one = options.get(constants::OWN).is_none().then(|| phases::phase_one(root, label)).flatten();
                let files = match one {
                    Some(one) => {
                        let made: std::collections::HashSet<&str> = one.documents.iter().map(|(p, _, _)| p.as_str()).collect();
                        // A file phase 1 made no document of (it did not load or parse, or is of no grammar: `.scope
                        // text`) is listed as before, so that the run reports it.
                        let mut listed: Vec<String> = one.documents.iter().map(|(p, _, _)| p.clone()).collect();
                        listed.extend(files.iter().filter(|p| !made.contains(p.as_str())).cloned());
                        listed.sort();
                        if v.declares("sources__library") {
                            libraries = one.libraries.iter().map(|(p, m, _, _)| (p.clone(), m.clone())).collect();
                        } else if v.declares("sources__source_library") {
                            // A program that types bodies takes the libraries read from their source, and no other.
                            libraries = one.libraries.iter().filter(|(p, ..)| one.source_libraries.contains(p)).map(|(p, m, _, _)| (p.clone(), m.clone())).collect();
                        }
                        listed
                    }
                    None => files,
                };
                (files, label)
            };
            // Keyed once the store is open (`doc_keys`, below).
            let mut files = files;
            if !already_checked {
                git_plans.extend(git::verify_sources(root, &mut files, &mut source_checks)?);
            }
            files.extend(libraries.iter().map(|(p, _)| p.clone()));
            (files.into_iter().map(|f| (0, f)).collect(), HashMap::new(), label)
        }
    };
    // A library document is of the grammar phase 1 loaded it in, the run's (`sources.rerail`'s `library`): a C run's
    // header (`.h`, C++'s by its suffix) is parsed as C, not read as text.
    let library_paths: std::collections::HashSet<&str> = libraries.iter().map(|(p, _)| p.as_str()).collect();
    let text_document = |root: &Path, path: &str, label: &str| text_document(root, path, label) && !library_paths.contains(path);
    // A file the run reads for the programs it holds (`.embedded on`, decision 0470 step 2): parsed in its own grammar,
    // its tree a guest of its text's document (decision 0512), so the run's rules see the file and its programs in
    // their language and none of its own nodes.
    let embedded = embedded_on(&*v);
    let host = |path: &str| embedded && embeds_label(path, label);
    // Taken once the files are listed: phase 1, run while they are, is a run of its own, with its session and plans.
    // Plans are kept across this run's chunks (decision 0038); across runs, a session's as any, by the store.
    let _plans = super::KeepPlans::start();
    // And the values derived from them (`logic::derived`): each chunk's join specs.
    let _derived = crate::code_rule_dsl::logic::derived::Keep::start();
    // A session's run takes its session after its phases, which run beside its preparation (`phases::start`): they
    // are the session's runs too, each holding it in turn, and their run waits for them. Held first, the run waited
    // for its phases at their rows (below) while they waited for it: a slower cut (`RERAIL_CUT_CHECK`) or a loaded
    // machine let the preparation reach here first. Its phases holding it first, it waited here all the same.
    let mut phases_taken = None;
    let phases_under_way = match phases_under_way {
        Some(under_way) if session::would_hold() => {
            phases_taken = Some(under_way.wait()?);
            None
        }
        under_way => under_way,
    };
    // A session's run (`session`, decision 0063): its store and its memo, held for the run.
    let held = session::current();
    let mut docs = docs;
    // What the run consults (`Report::consulted`): first the workspace documents, when they are files under `root`.
    let mut consulted: Vec<(String, String, String)> =
        if t.is_none() {
            let _span = crate::code_rule_dsl::logic::profile::span(|| "observe document digests".into());
            let digests = world::bytes_digests(&docs.iter().map(|(_, p)| root.join(p)).collect::<Vec<_>>());
            docs.iter().zip(digests).map(|((_, p), d)| ("doc".to_owned(), p.clone(), d)).collect()
        } else { Vec::new() };
    consulted.extend(source_checks);
    // The library documents phase 1 handed on are loaded documents of this run, named by their modules.
    let mut given_modules: HashMap<String, Arc<str>> = libraries.iter().map(|(p, m)| (p.clone(), Arc::from(m.as_str()))).collect();
    // And the tree's Python files named by their package roots, not their paths (`package_root_modules`): `doc` and
    // `pkg` then agree with the imports that name them. A file's memoised rows hold its `doc` row, so the memo is
    // keyed by these names too (below).
    // The Python files no regular package holds (core.rerail's `unpackaged`), which memoised `doc` rows key on too.
    let (renamed_modules, unpackaged): (BTreeMap<String, String>, BTreeSet<String>) = if t.is_none() {
        let tree: Vec<String> = docs.iter().map(|(_, p)| p.clone()).filter(|p| !given_modules.contains_key(p)).collect();
        package_root_modules(root, &tree, &mut package_markers)
    } else {
        (BTreeMap::new(), BTreeSet::new())
    };
    // The memo keys fold the folders in for a program that reads them only (`memo::with_unpackaged`).
    let reads_unpackaged = v.declares("unpackaged");
    given_modules.extend(renamed_modules.iter().map(|(p, m)| (p.clone(), Arc::from(m.as_str()))));
    consulted.extend(folded);
    // Typing may rebuild the combined program. Publish external facts after that rebuild.
    edit_fields(&mut v, |p| external_inputs(p, &shape, root, options))?;
    // Withholding rules (`inputs::withhold`) changes what they make.
    shape = crate::code_rule_dsl::logic::program_image::manager::analysis::<shape::Shape>(&v).unwrap_or_else(|_| Arc::new(shape::Shape::of(&v)));
    // The repository files, artifacts and base revision the readers read are consulted too (`inputs::still`).
    let read = inputs::take_consulted();
    if t.is_none() {
        consulted.extend(read);
    }
    // Guest requests (decision 0055) and the file system's (decision 0065 §2a) are outputs, so the program keeps the
    // rules that make them.
    let world_requests: Vec<&str> = WORLD.iter().map(|(_, req)| *req).chain([world::LOAD]).collect();
    // Only when a rule the outputs need reads a guest: a library's `parsed(…)` in rules nothing reads asks for no
    // parse (lazy-architecture's included name rules asked for every string annotation of the corpus).
    let roots: Vec<crate::code_rule_dsl::logic::program_image::RelId> = v.output_names().iter().filter(|o| !guests::REQUESTS.contains(&o.as_str())).filter_map(|o| v.rel(o)).collect();
    let need = crate::code_rule_dsl::logic::program_image::analyses::needed(&v, &crate::code_rule_dsl::logic::program_image::About::of(&v), roots);
    let reads_guests = v.rules().any(|r| need[r.head().rel().index()] && r.reads().any(|a| guests::READS.contains(&v.rel_name(a.rel()))));
    crate::code_rule_dsl::logic::profile::decision("guest requests", || {
        if reads_guests { "made: a rule the outputs need reads guests".into() } else { "none: no rule the outputs need reads a guest".into() }
    });
    let requests: Vec<&str> = guests::DEMANDS.into_iter().filter(|_| reads_guests).chain(world_requests).collect();
    edit_fields(&mut v, |p| {
        for &rel in requests.iter().filter(|rel| shape.made.contains(**rel)) {
            p.b.fields().add_output(rel);
        }
        Ok(())
    })?;
    let dialect = crate::code_rule_dsl::language::dialect_by_label(label).ok_or_else(|| Error::Plan(format!("no dialect {label}")))?;
    if !dialect.built() {
        return Err(Error::Plan(format!("{label} is not in this build (its `lang-{label}` feature is off)")));
    }
    if !capturing {
        crate::content_store::prepare_cache_directory(out).map_err(|e| Error::Plan(format!("{}: {e}", out.display())))?;
    }
    // The outputs are rerail's own: outside the file observer, for this process and the next (decision 0284).
    if !capturing {
        observe(|o| o.own_output(out));
    }
    // A long-lived process (the browser's engine, `session`) keeps its store open and its connections from run to
    // run (t33 step 3): its runs are the store's (`Handle::bind` selects it, `ThreadStore`), as a new process's are,
    // their kept facts read where the store keeps them; an edit evaluates the files it changed and maintains the
    // cross-file part from its kept rows. Not a T run's, nor a thread's ephemeral store's.
    let in_session = held.is_some() && !ThreadStore::ephemeral() && t.is_none();
    // The run's connections, set up by their owner and passed through (`connections`): a session's are kept from run
    // to run, readied here, before the scratch files are made again; a run of its own opens its own. (A run that
    // fails leaves its session new ones to open.)
    let kept_connections = held.connections().filter(|_| in_session);
    let handed = {
        let _span = crate::code_rule_dsl::logic::profile::span(|| "prepare connections".into());
        connections::Handed::take(kept_connections)?
    };
    let (path, cross_path): (std::path::PathBuf, std::path::PathBuf) =
        if in_memory { (":memory:".into(), ":memory:".into()) } else { (out.join("store.sqlite"), out.join("cross.sqlite")) };
    // The run's scratch, made again by every run. A failed run leaves its write-ahead log beside it; reopening a new
    // one over it reads stale pages.
    let scratch: Vec<&std::path::PathBuf> = [&path, &cross_path].into_iter().filter(|p| p.as_os_str() != ":memory:").collect();
    // An earlier run's connections may be closing still (`close_beside`): not on the files replaced here.
    closes_done(&scratch.iter().map(|p| p.as_path()).collect::<Vec<_>>());
    for p in scratch.into_iter().flat_map(|p| ["", "-wal", "-shm"].map(|s| std::path::PathBuf::from(format!("{}{s}", p.display())))) {
        if p.exists() {
            std::fs::remove_file(&p).map_err(|e| Error::Plan(e.to_string()))?;
        }
    }
    // The persistent store: tapes kept across runs, keyed by content (`RERAIL_TAPE_CACHE` names it, `off` parses
    // every file), and the run's atoms and each file's memoised rows (decision 0052): atoms are never given out again,
    // so a memoised row's symbols mean the same in every run. The run's SQL works in `store.sqlite`, on the same
    // atoms. Without the store, or reproducing T, the atoms are the run's own; in a session, the session's store's.
    // Without the `tape-cache` feature (the browser build) a run keeps no store unless its caller selected one (a
    // session's, `keeps_store`): `tapes` is `None`, and every file is parsed and evaluated.
    let tapes = if keeps_store() {
        let _span = crate::code_rule_dsl::logic::profile::span(|| "open tape store".into());
        handed.tapes()?
    } else { &None };
    // Hold before any source/stat lookup, through parsing, memo publication and the run manifest. This shared lock is
    // the run's one hold on collection (O108): every collector takes it exclusively first (`try_collect`), and a run
    // that dies releases it with its process.
    let reading = tapes.as_ref().map(|cache| cache.hold_collection()).transpose()?;
    let own_store;
    let store: &ContentStore = match &tapes {
        Some(cache) if t.is_none() => {
            // The file first: the arena is found by the database's canonical path, which a missing file has not.
            if !in_memory {
                std::fs::File::create(&path).map_err(|e| Error::Plan(format!("{}: {e}", path.display())))?;
                cache.share_atoms_with(&path);
            }
            cache
        }
        _ if in_memory => {
            own_store = ContentStore::open_ephemeral().map_err(|e| Error::Plan(e.to_string()))?;
            &own_store
        }
        _ => {
            own_store = ContentStore::open(&path).map_err(|e| Error::Plan(e.to_string()))?;
            &own_store
        }
    };
    // The run's documents' and guests' keys (AD-017, decision 0391): the store's, read before the files are keyed and
    // before the first wave, which find and claim them in memory; without a store, the run's own, shared by its chunks.
    let guest_keys = match tapes.as_ref() {
        Some(cache) => cache.guest_keys().map_err(|e| Error::Plan(e.to_string()))?,
        None => crate::content_store::guest_keys::GuestKeys::in_memory(),
    };
    // The files' keys (AD-017): each its path's in the store's registry, the same in every run (decision 0052), so a
    // memoised row's node ids stay valid; numbered densely, so a key column takes as few bits as the store has paths.
    if t.is_none() {
        let keys = memo::doc_keys(&guest_keys, &docs.iter().map(|(_, p)| p.clone()).collect::<Vec<_>>());
        for ((k, _), key) in docs.iter_mut().zip(keys) {
            *k = key;
        }
    }
    let mut paths: HashMap<i64, String> = docs.iter().cloned().collect();
    // The documents requests loaded (decision 0065 §2a), whose rows are not the run's findings: their keys. The library
    // documents phase 1 handed on are loaded documents of this run.
    let mut loaded_keys: std::collections::HashSet<i64> = std::collections::HashSet::new();
    loaded_keys.extend(docs.iter().filter(|(_, p)| library_paths.contains(p.as_str())).map(|(d, _)| *d));
    // A file the run reads for its programs keeps its own key, as every file: it is its text's document, shown, and
    // its tree a guest of it under a hidden key (`guests::file_and_tree`, decision 0512).
    // `shortlex_min<>` orders the run's symbols by their text: the store's atoms (decision 0108).
    crate::code_rule_dsl::logic::native::declare("shortlex_min", Arc::new(crate::code_rule_dsl::logic::native::ShortlexMin(store.atoms_handle())));
    let db = {
        let _span = crate::code_rule_dsl::logic::profile::span(|| "open run connection".into());
        handed.run(&path, in_memory.then(|| store.atoms_handle()))?
    };
    // The run's databases are scratch, made again by every run (removed above): a commit need not reach the disk. Set
    // when SQL first runs on it (`vtab::setup_now`).
    crate::code_rule_dsl::facts::vtab::defer_setup(db, "PRAGMA synchronous=OFF;");
    super::ready_native(db)?;
    // The cost statistics kept and written; read when the run first has work to price (decision 0104, 0285).
    crate::code_rule_dsl::logic::costs::start();
    let statements = Statements::on(db);
    // The program's preparation (kept or read, split, its parts' plans), until the files are parsed.
    statements.enter("prepare");
    // The program as this run prepares it, kept for the process (`Prepared`): a session or a test running one program
    // over many roots prepares it once. The key is what preparing reads besides the store's atoms, which are asked
    // again below.
    // The copies hiding made for guests in the run's own language are folded where the program is prepared (decision
    // 0058, `FoldOwn`): a function of the combined program and the run's language, which the prepared key names, so a
    // program read prepared is not folded first.
    // A stage is prepared as the program it is cut from (`phases::STAGE_OF_LOADING`).
    let loading_run = { let _s = crate::code_rule_dsl::logic::profile::span(|| "whether the run loads".into()); world::wanted(&*v, &shape) || !v.setting_values(phases::STAGE_OF_LOADING).is_empty() };
    // A program that reads the import closure's relations (`rr_cx_reach`: a closure-local lookup) has its rules
    // (`import_closure`, `components.rerail`).
    let reads_components = shape.read.iter().any(|rel| rel.starts_with("rr_cx_"));
    if reads_components && label != "python" {
        return Err(Error::Plan(format!("the import components' relations (`rr_cx_*`) are Python's; this run's documents are {label}")));
    }
    if reads_components {
        v = import_closure::add_to(&v)?;
    }
    // A run that reads the file system answers a load with the loaded documents' rows of each export its cone of
    // requests reads, found by the export's location column (decision 0065 §2a). Factorizing changes which relations
    // are exports: a reader of a factorized export can itself become file-local and exported with no location (phase
    // 0's `p0_file_t_shape(f) :- p0_file(f), p0_declares_doc(_, f)`, by a path), which no load can answer. Such a
    // run hands its exports on whole.
    let factorizing = crate::code_rule_dsl::typing::file_local::factorize_on(options) && !loading_run;
    let mut section: Option<crate::code_rule_dsl::logic::profile::Span> = None;
    drop(section.take()); section = Some(crate::code_rule_dsl::logic::profile::span(|| "the program's key".into()));
    let prepared_key: [u8; 32] = {
        use sha2::Digest as _;
        let mut hash = sha2::Sha256::new();
        hash.update(b"rerail.prepared/v2\0");
        hash.update(b"deferred-binary-joins-v1\0");
        // The split's covered views of values are kept (`prepared_view`): the cross part derives those it reads.
        hash.update(b"split-views-v1\0");
        // The linked program as the run prepares it (0276 §2): its version's identity, which holds its rules (in
        // order), declarations, facts, inputs and outputs. Its messages are not in it (the combine is kept under the
        // masked texts, decision 0225 §3), so an edit of a message's words finds it prepared.
        hash.update(crate::code_rule_dsl::logic::program_image::manager::identity(&v));
        hash.update(label.as_bytes());
        // Whether exports are handed on factorized (decision 0099): another choice is another prepared program, and
        // another file-local part, so another per-file memo key.
        if !factorizing {
            hash.update(b"\0factorize:off");
        }
        // The switches that change what is prepared: a program prepared under one value is not another's. Only
        // these: the key also keys a session's kept frames, so a diagnostic switch turned on mid-session must not
        // make the next run cold.
        for switch in PREPARING {
            hash.update(format!("\0{switch}={}", crate::code_rule_dsl::logic::profile::var(switch).unwrap_or_default()).as_bytes());
        }
        // Its inputs' declared keys (decision 0705): which are settings, and how each keys a file's entry, as the
        // library and the phases declare them. An edit of a declaration is another prepared program.
        for rel in crate::code_rule_dsl::logic::program_image::fields::ProgramFields::input_names(&*v) {
            if let Some(keyed) = crate::code_rule_dsl::logic::plan::phased::declared_key(&rel) {
                hash.update(format!("\0keyed {rel} {keyed:?}").as_bytes());
            }
        }
        hash.finalize().into()
    };
    // The lowered program's atoms are the store's: the same strings must still be the same atoms.
    let holds = |p: &Prepared| {
        p.interned.iter().all(|(strings, atoms)| {
            let strings: Vec<&str> = strings.iter().map(String::as_str).collect();
            store.intern_atoms(&strings).is_ok_and(|got| got.iter().copied().eq(atoms.iter().copied()))
        })
    };
    drop(section.take()); section = Some(crate::code_rule_dsl::logic::profile::span(|| "the prepared program, kept or stored".into()));
    // A phase's program prepared ahead, while the phases it reads ran (decision 0734): waited for, if under way.
    // Where that one's preparation found it (`origin`, the report's): kept by this process, read from the store, or
    // prepared.
    let ahead = phases::Ahead::take(&prepared_key, holds);
    let ahead_from: Option<&'static str> = ahead.as_ref().map(|(_, from)| *from);
    let kept = ahead.map(|(p, _)| p).or_else(|| with_prepared(|kept| kept.get(&prepared_key).and_then(|all| all.iter().find(|p| holds(p)).cloned())));
    // Kept across processes in the persistent store, under the programs' text (decision 0073); T's run keeps it in
    // memory only.
    // `Some(None)`: kept, under a source the store does not hold yet, which the store's writer stores with the
    // prepared program (decision 0104: a run's own threads only read).
    // The texts with their messages masked, as the key is (`texts_digest`, decision 0225 §3: a message's edit finds
    // the program stored), and the rows the run added (as their digest: a key, never read as a program).
    let durable_text = (tapes.is_some() && t.is_none()).then(|| {
        let mut text = masked.join("\0");
        if !added.is_empty() {
            text.push_str(&format!("\0added {}", crate::content_store::observe::hex(&added.digest())));
        }
        text
    });
    let durable: Option<Option<crate::content_store::SourceId>> = match &durable_text {
        Some(text) => Some(memo::stored_source(store, text).map_err(|e| Error::Plan(e.to_string()))?),
        None => None,
    };
    // The sources the stored program lives under: the program text's, its facts document's and its groups of automata
    // (decisions 0073 to 0075). No file roots them, so the run's manifest names them, and collection keeps them while
    // it keeps the run.
    let mut program_sources: Vec<crate::content_store::SourceId> = durable.flatten().into_iter().collect();
    // Those a queued write stores (the prepared program's documents, decision 0102): known once it is written, and
    // read by the manifest, which is queued after it.
    let late_sources: Late = Default::default();
    // And the plans it is stored under, which the manifest names too: an earlier build's go once no kept run names them.
    let mut program_plans: Vector<[u8; 32]> = if durable.is_some() { prepared::plans(&prepared_key) } else { rerail_blocks::vector::Vector::new() };
    // And the keys its maintained parts keep their frames under (the strata's and the cone's, `prepared_key`; the
    // cross part's and the rounds', `part_keys`, as they are made): a part's frames are kept while a kept manifest
    // names its key (decision 0227, `collect_unreachable_memo`), not by the runs that used them.
    if durable.is_some() {
        program_plans.push(prepared_key);
    }
    // What the program asks and puts of each kept space, recorded there under its key (decision 0401 step 8): a
    // space's entries no live program's record names are collection's. A phase's run binds its own.
    let readers = durable.is_some().then(|| Arc::new(crate::content_store::kept_facts::ReaderLog::new(prepared_key)));
    let _readers = readers.clone().map(|log| crate::code_rule_dsl::logic::profile::bind(crate::content_store::kept_facts::KeptReader(Some(log))));
    let part_keys: std::sync::Mutex<Vector<[u8; 32]>> = Default::default();
    // The pipelines' runs the run keeps (decision 0333): the manifest names them, and the next run finds them so.
    let kept_runs: std::sync::Mutex<Vector<[u8; 32]>> = Default::default();
    // The last run's, found through the root's newest manifest, which named them.
    // Under the root the manifests are recorded under (`manifest_root`): a Git view's are its fact root's.
    let last_named: Vector<[u8; 32]> = if durable.is_some() {
        store.corpus_run_also(&manifest_root(root)).map_err(|e| Error::Plan(e.to_string()))?.into_iter().collect()
    } else {
        rerail_blocks::vector::Vector::new()
    };
    let last_run = |name: &'static str| -> Option<crate::code_rule_dsl::logic::program_image::manager::Run> {
        use crate::code_rule_dsl::logic::program_image::manager::Runs as _;
        let _opening = crate::code_rule_dsl::logic::profile::span(|| format!("the last run of {name} (decision 0333)"));
        last_named.iter().find_map(|d| crate::code_rule_dsl::logic::program_text::StoredRuns(store).open(&preparation::run_key(name, d), name).ok().flatten())
    };
    // The combined program's entry (`combined`), when the store keeps it: the manifest names it too.
    // Their sources found (or stored) by the store's writer: the manifest, queued after, reads them.
    // The pins the combine made (`combined::record_version`), released once the run's manifest names the entry.
    let _combined_pins = durable.is_some().then(|| combined::Pins::new(store, &texts));
    // And the rule files' entries read before the run (`rr::read_file`, decision 0275), by the outermost run: a nested
    // one (phase 0's) did not read them.
    let mut rule_files = if durable.is_some() && !nested && !phase0::active() { combined::take_read_before() } else { rerail_blocks::vector::Vector::new() };
    if durable.is_some()
        && let Some(entry) = given.phase.program_entry
    {
        entry.record(store);
        rule_files.push(entry.key);
    }
    let _rule_file_pins: Vec<combined::Pins> = rule_files.iter().map(|k| combined::Pins::new(store, k)).collect();
    if durable.is_some() {
        for key in std::iter::once(&texts).chain(&rule_files) {
            let (text, plan) = combined::named(key);
            memo::named_source(store, text, false, Some(&combined::queued(key)), &late_sources);
            // And its program's text (decision 0155), a source of its own.
            combined::name_program(store, key, &late_sources);
            if !program_plans.contains(&plan) {
                program_plans.push(plan);
            }
        }
    }
    // The plans' whole-program choices (inline or store, demand), kept under the prepared program across processes
    // (`plan::choices`, decision 0090 §5); the manifest names their entries too.
    let _choices = durable.and(tape_cache_path()).map(|path| super::choices::Durable::start(&path, prepared_key, Arc::clone(&late_sources)));
    if durable.is_some() {
        let (text, plan) = super::choices::named(&prepared_key);
        memo::named_source(store, text, true, None, &late_sources);
        program_plans.push(plan);
    }
    // Phase 1's frame, the constants' and the run's (`frame`, t33 K4): phase 1's kept where this run made it, behind
    // the run, and each named in the manifest, so collection keeps it while it keeps the run. The constants' is kept
    // as they are folded, the run's as the run ends (`reuse::record`).
    if durable.is_some() {
        for key in reuse::naming().into_iter().chain(constants_frames.take()) {
            let (text, plan) = frame::named(&key);
            memo::named_source(store, text, true, None, &late_sources);
            if !program_plans.contains(&plan) {
                program_plans.push(plan);
            }
        }
    }
    // Keeps `prepared` in the store (decision 0073): made into facts and encoded here, written by the store's writer
    // in the run's record (decisions 0102, 0306), which names its documents' sources. A later run of this process that
    // holds it in memory asks the store for them once (`documents_in`, below).
    let keep_durably = |prepared: &Arc<Prepared>| {
        let (Some(stored), Some(text)) = (durable, durable_text.clone()) else { return };
        let _keep = crate::code_rule_dsl::logic::profile::span(|| "keep the prepared program in the store (decision 0073), queued".into());
        prepared::record(store, stored, text, &prepared_key, prepared);
    };
    let (kept, from) = match (kept, durable) {
        (Some(p), durable) => {
            // Its texts' sources, which a run that read it from the store names: known where this process wrote or
            // read it in this store; else (its write still queued, or another store's) settled and asked of the
            // store, with no program read. Left out, the manifest of a process's second run differed from its first.
            if let Some(Some(_)) = durable {
                let documents = match p.documents_in(store.database_path()) {
                    Some(d) => d,
                    None => {
                        store.settle(&prepared::queued(&prepared_key));
                        match p.documents_in(store.database_path()) {
                            Some(d) => d,
                            None => {
                                let d = prepared::documents(store, &prepared_key).map_err(|e| Error::Plan(e.to_string()))?;
                                p.keep_documents(store.database_path(), &d);
                                d
                            }
                        }
                    }
                };
                program_sources.extend(documents);
            } else if let (Some(None), Some(text)) = (durable, durable_text.clone()) {
                // Its text not stored yet: this process's write of it is queued (an asked phase's round 2, behind
                // round 1's). Named behind that write, as the next process, reading it from the store, names them.
                prepared::named_late(store, text, &prepared_key);
            }
            (Some(p), "memory")
        }
        // The store's, under the programs' text; or, where the store has none, the one the engine ships (decision 0264).
        (None, Some(source)) => {
            let _lookup = crate::code_rule_dsl::logic::profile::span(|| "the prepared program, from the store (decision 0073)".into());
            // One this process queued is read once written (`settle`; it is kept in memory, so this is rare).
            store.settle(&prepared::queued(&prepared_key));
            let found = prepared::lookup(store, source, dialect, &prepared_key).map_err(|e| Error::Plan(e.to_string()))?;
            if std::env::var_os("RERAIL_PREPARED_TRACE").is_some() {
                eprintln!("RERAIL_PREPARED_TRACE ({}) {} {label}: {}", phases::current().unwrap_or_else(|| "main".into()), rerail_prof::code_rule_dsl::prof::lower_hex(&prepared_key[..6]), match &found { None => "not in the store", Some((p, ..)) if !holds(p) => "in the store, its atoms not the store's", Some((_, _, prepared::Found::Moved)) => "read, its atoms moved to the store's", Some(_) => "read" });
            }
            let found = found.filter(|(p, ..)| holds(p));
            (found.map(|(p, documents, how)| {
                p.keep_documents(store.database_path(), &documents);
                program_sources.extend(documents);
                let p = Arc::new(p);
                // Moved to this store's atoms: kept here, so the next run reads it as it is.
                if how == prepared::Found::Moved {
                    keep_durably(&p);
                }
                p
            }), "store")
        }
        (None, _) => (None, ""),
    };
    // Neither held for this store's atoms nor in the store: one this process prepared for another store (a run of the
    // same program over another store) is moved to this store's atoms (`prepared::moved`), not prepared again; kept
    // in the store as a prepared one is.
    let (kept, from) = match kept {
        Some(p) => (Some(p), from),
        None => match with_prepared(|kept| kept.get(&prepared_key).and_then(|all| all.first().cloned())).and_then(|p| prepared::moved(store, &p, dialect)) {
            Some(p) => {
                let p = Arc::new(p);
                keep_durably(&p);
                keep_prepared(prepared_key, Arc::clone(&p));
                (Some(p), "memory")
            }
            None => (None, from),
        },
    };
    drop(section.take());
    let reused = kept.is_some();
    let prepared = match kept {
        Some(p) => {
            crate::code_rule_dsl::prof::count("corpus.prepared_reused", 1);
            // The combined program is the prepared one's source only: the run reads the prepared forms from here on,
            // so it is not held through the run (a prepared run moves it into its `Prepared`).
            drop(v);
            if from == "store" {
                keep_prepared(prepared_key, Arc::clone(&p));
            }
            crate::code_rule_dsl::logic::profile::reused(if from == "store" { "store" } else { "memory" }, &p.decided);
            // The pipelines' runs the run that prepared it kept (decision 0333): this run prepares nothing, so it names
            // the last runs of its lane, as that run's manifest named them. Named by the preparing run alone, they made
            // the next run's record differ (Q101), and a manifest recorded without them lost them to the run after.
            if durable.is_some() {
                let mut also: Vec<[u8; 32]> = p.runs.iter().map(|r| r.named).collect();
                for d in store.corpus_lane_also(&manifest_root(root), &lane).map_err(|e| Error::Plan(e.to_string()))? {
                    if !also.contains(&d) {
                        also.push(d);
                    }
                }
                for d in also {
                    let sources = |name: &'static str| crate::code_rule_dsl::logic::program_text::run_sources(store, &preparation::run_key(name, &d)).map_err(Error::Plan);
                    if let (Some(front), Some(prepared)) = (sources(preparation::FRONT)?, sources(preparation::PREPARATION)?) {
                        kept_runs.lock().expect("the kept runs").push(d);
                        program_sources.extend(front.into_iter().chain(prepared));
                    } else if let Some(runs) = p.runs.as_ref().filter(|r| r.named == d) {
                        // Gone from this store (collected): kept again, from this process's.
                        runs.record(store);
                        kept_runs.lock().expect("the kept runs").push(d);
                    }
                }
            }
            p
        }
        None => {
            // What preparing decides is the prepared program's, kept with it (decision 0269).
            let deciding = crate::code_rule_dsl::logic::profile::Deciding::open();
            let mut interned: Vec<(Vec<String>, Vector<u32>)> = Vec::new();
            // The prepared program's one image (decision 0281's path, step 6): made here, from the program as the rule
            // texts give it; every pass after it runs on the manager over the version (the functors only CPython gives,
            // the base inputs, the prunes and `simplify`, the reach form, the demand, the text passes, steps 6c–6e; the
            // program lowered for the dialect, `nearest` read from the transducer, the bound check, the file-local joins
            // pushed, the exports factorized and cut to their demand, the rows located, the merges, the inputs the rules
            // read, the rule order), and the run's readers read the version (`Lowered::placed`), the split's parts views
            // of it. A program the image cannot hold is an error, not a run read from the tree.
            let version = v;
            // The functors only CPython gives, the base relations as inputs, the prunes and `simplify` (decision 0038);
            // transitive closures held as each start's bitmap, not as rows (decision 0119); tests a rule negates of the
            // nodes it has bound computed for those nodes only (magic sets); the program's own demand (`.pragma
            // "magic-transform" "r, …"`, decision 0145; `RERAIL_DEMAND=off` computes the listed relations in full); a
            // closure the demand put in a cycle of other relations rows again; the `ast` atoms as the matchers'
            // relations, text tests as the vocabulary's (step 6c).
            let preparing = crate::code_rule_dsl::logic::profile::span(|| "prune, simplify, reach, demand, text".into());
            // By parts (decision 0345, `RERAIL_PREPARE=parts`): each part prepared alone against its interface, kept
            // under its own key, and the parts linked; no pipeline run is kept (0333's P is the other answer to Q18).
            // How the deferred joins pass runs for this program: the run's earlier tries may have changed it (`Replans`).
            let deferral = preparation::Deferral::of(loading_run, &prepared_key);
            let by_parts = preparation::parts::on();
            let (version, preparation::Front { reaches: (reaches, throughs), demanded, demand, undone, matchers, vocabulary, cached }, front_run) = if by_parts {
                let (v, f, kept) = preparation::parts::front(version, dialect, store, durable.is_some()).map_err(Error::Plan)?;
                program_sources.extend(kept);
                (v, f, None)
            } else {
                let (v, f, run) = preparation::front(version, dialect, &deferral, last_run(preparation::FRONT)).map_err(Error::Plan)?;
                (v, f, Some(run))
            };
            drop(preparing);
            // A measurement aid: `RERAIL_FRONT_DUMP=<dir>` writes the program as the passes before lowering leave it,
            // one file per phase and mode (`<phase>.whole`, `<phase>.parts`), to compare the two (decision 0345).
            if let Some(dir) = std::env::var_os("RERAIL_FRONT_DUMP") {
                let name = format!("{}.{}", phases::current().unwrap_or_else(|| if phase0::active() { "phase0".into() } else { "main".into() }), if by_parts { "parts" } else { "whole" });
                let mut rules: Vec<String> = version.rules().map(|r| format!("{}\n", version.show_rule(r))).collect();
                rules.sort();
                let sorted = |l: &[String]| {
                    let mut l = l.to_vec();
                    l.sort();
                    l.join(" ")
                };
                let mut decls: Vec<String> = version.declared_names().into_iter().map(|r| format!("{r} {:?}", version.columns_of(&r).unwrap_or_default())).collect();
                decls.sort();
                rules.push(format!("~inputs {}\n~outputs {}\n~decls {}\n", sorted(&version.input_names()), sorted(&version.output_names()), decls.join(" | ")));
                let mut matched: Vec<String> = matchers.iter().map(|m| format!("{m:?}")).collect();
                matched.sort();
                let demand_shown = demand.as_ref().map(|(l, o)| (sorted(l), o.as_ref().map(|t| (t.magic_rules, sorted(&t.full), t.adornments.len()))));
                rules.push(format!("~reaches {reaches} {throughs}\n~demanded {}\n~undone {}\n~matchers {}\n~demand {demand_shown:?}\n", sorted(&demanded), sorted(&undone), matched.join(" | ")));
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::fs::write(std::path::Path::new(&dir).join(name), rules.concat());
            }
            if reaches + throughs > 0 {
                crate::code_rule_dsl::logic::profile::decision("reach index (decision 0119)", || format!("{reaches} closures and {throughs} relations through them held as bitmaps"));
            }
            if let Some((listed, outcome)) = &demand {
                let listed = listed.join(", ");
                match outcome {
                    Ok(r) => {
                        crate::code_rule_dsl::logic::profile::decision("the program's demand (decision 0145)", || format!("{listed}: adornments {}; computed in full where demand would not hold: {}; {} magic rules; {} changed to keep the program's components", r.adornments.join(", "), if r.full_for_negation.is_empty() { "none".to_owned() } else { r.full_for_negation.join(", ") }, r.magic_rules, r.reasons.len()));
                        // Each split, or relations computed in full: the cycle demand would have made, rule by rule.
                        for why in &r.reasons {
                            crate::code_rule_dsl::logic::profile::decision(crate::code_rule_dsl::logic::plan::corpus::preparation::magic::REASON_TOPIC, || why.clone());
                        }
                        for why in &r.free_readers {
                            crate::code_rule_dsl::logic::profile::decision("the program's demand: computed in full, asked with nothing bound (decision 0145)", || why.clone());
                        }
                    }
                    Err(e) => crate::code_rule_dsl::logic::profile::decision("the program's demand (decision 0145)", || format!("{listed}: not applied ({e}); computed in full")),
                }
            }
            if !undone.is_empty() {
                crate::code_rule_dsl::logic::profile::decision("reach index (decision 0119)", || format!("{} made rows again after demand, in cycles: {}", undone.len(), undone.join(", ")));
            }
            let lowering = crate::code_rule_dsl::logic::profile::span(|| "lower the program".into());
            // One base, the run's and the store's: the text passes leave an overlay.
            let source = if version.base_bytes().is_some() { version.clone() } else { version.fold().map_err(Error::Plan)? };
            let (version, _, ops) = lower::lower_version(version, dialect, &mut |s| {
                let atoms: Vector<u32> = store.intern_atoms(s).map_err(|e| Error::Plan(e.to_string()))?.into_iter().collect();
                interned.push((s.iter().map(|x| (*x).to_owned()).collect(), atoms.clone()));
                Ok(atoms)
            })?;
            drop(lowering);
            // Every pass since lowering carries the request record (`Program::set_rules_from`): a relation whose rules
            // no longer match it is ungated in `prune`, which then takes every reader's request.
            for (req, readers, rules) in version.asked_against_rules().into_iter().filter(|(_, r, n)| r != n) {
                crate::code_rule_dsl::logic::profile::decision("the request record (decision 0331)", || format!("{req}: {readers} rules recorded, {rules} rules: ungated"));
            }
            let _step = crate::code_rule_dsl::logic::profile::span(|| "the prepared program's passes".into());
            // By parts (decision 0345 stage 2): the rewriting passes per part against its interface, kept per part.
            let (version, found, prepared_run) = if by_parts {
                let (v, f, kept) = preparation::parts::run(version, factorizing, dialect, store, durable.is_some(), bound).map_err(Error::Plan)?;
                program_sources.extend(kept);
                (v, f, None)
            } else {
                let (v, f, run) = preparation::run(version, factorizing, last_run(preparation::PREPARATION), bound).map_err(Error::Plan)?;
                (v, f, Some(run))
            };
            let mut preparation_runs = None;
            // Both runs kept behind the run, under one digest of this one's, which its manifest names (decision 0333).
            if durable.is_some()
                && let Some(front_run) = front_run
                && let Some(prepared_run) = prepared_run
            {
                let named = preparation::runs_digest(&front_run);
                kept_runs.lock().expect("the kept runs").push(named);
                // Encoded here, written by the store's writer as data (decision 0306).
                let runs = PreparationRuns { named, front: front_run, prepared: prepared_run };
                runs.record(store);
                preparation_runs = Some(Arc::new(runs));
            }
            let sets = found.sets.clone();
            let factorized = found.factorized.clone();
            let pushed = found.pushed.clone();
            let merged = (found.merged, found.shared);
            let located = found.located.clone();
            drop(_step);
            // The domains of the program as it now is: those `lower` found are of the program before the rewrites above
            // (pushed joins, factorized and demanded exports, merged rules), which rename and combine relations
            // (`fl256_P`). Every part takes them from here: the split's, the frames' and the memo's symbol columns
            // (`lower::atom_columns`, decision 0170).
            // Callable relations (the "Callable Per-file Relations" spike): a callable's rules leave the program, and
            // each reader asks for it (`preparation::callable`); the run answers the asks in their files (`calls`).
            // `RERAIL_ASKS` (a measurement aid): each exported relation's asks recorded, reader by reader.
            let version = if preparation::asks::on() {
                let pre = crate::code_rule_dsl::typing::file_local::programs_of(version.clone()).map_err(Error::Plan)?;
                let got = preparation::asks::recorded(&version, &pre.file_local, &pre.locations).map_err(Error::Plan)?;
                if !got.unlocated.is_empty() {
                    eprintln!("RERAIL_ASKS: asked by key, naming no file: {}", got.unlocated.iter().cloned().collect::<Vec<_>>().join(", "));
                }
                // How each probe names its file (`asks-located.tsv` beside the profile): a row a probe's tag.
                if let Some(dir) = crate::code_rule_dsl::logic::profile::directory() {
                    use std::io::Write as _;
                    let rows: String = got.located.iter().map(|(tag, how)| format!("{tag}\t{how}\n")).collect();
                    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("asks-located.tsv")) {
                        let _ = f.write_all(rows.as_bytes());
                    }
                }
                got.version.unwrap_or(version)
            } else {
                version
            };
            let mut requests: Vec<(String, Option<String>)> = Vec::new();
            let version = match preparation::callable::split(&version).map_err(|e| Error::Plan(format!("the program's callables: {e} (a program of {} rules, outputs {})", version.rules().count(), version.outputs().take(4).map(|o| version.text(o).to_owned()).collect::<Vec<_>>().join(", "))))? {
                Some(split) => {
                    crate::code_rule_dsl::logic::profile::decision("callable relations", || split.callees.iter().map(|c| format!("{} {}", c.callable.rel, c.callable.pattern())).collect::<Vec<_>>().join(", "));
                    requests = split.callees.iter().map(|c| (c.callable.request.clone(), c.callable.by.as_ref().map(|(h, _)| h.clone()))).collect();
                    split.caller
                }
                None => version,
            };
            let domains = lower::domains_of(&version)?;
            let _step = crate::code_rule_dsl::logic::profile::span(|| "split the file-local and cross-file parts".into());
            let split = crate::code_rule_dsl::typing::file_local::programs_of(version.clone()).map_err(Error::Plan)?;
            // A callable's requests are the cross part's to make: made in each file, they never reach a call, and the
            // file's own rows (a router's table of its own module alone) route them.
            if let Some((req, by)) = requests.iter().find(|(r, _)| split.file_local.contains(r)) {
                return Err(Error::Plan(match by {
                    Some(h) => format!("{req} is made in each file: router {h} reads one file's rows there; declare it `cross_file`, as it reads every file's"),
                    None => format!("{req} is made in each file: its readers' bodies read one file's rows; a call is asked from the cross-file part"),
                }));
            }
            // The run's program: the image alone; no tree is kept.
            let lowered = lower::Lowered::of_placed(super::body::Placed::whole(version), domains, ops, dialect);
            drop(_step);
            // An attribute's answer by a function of the node's document runs where the documents are (decision 0174
            // §6, `answers_where_documents_are`): in the cross-file part it answers nothing, without an error.
            {
                use crate::code_rule_dsl::logic::rr::lower::{Answer, ON_REQUEST};
                let v = &lowered.version;
                let answered = |rel: &str| v.rules().any(|r| v.rel_name(r.head().rel()) == rel);
                if let Some(a) = ON_REQUEST.iter().flat_map(|r| r.iter()).find(|a| matches!(a.answer, Answer::Function(_)) && answered(a.rel) && !split.file_local.contains(a.rel)) {
                    // The deferred joins can draw it there (a pair cache's guard, a factor read across files), and so can the
                    // program's own demand (RUF034 alone): the run prepares the program again with the next deferral
                    // (`run_observed`), once per change, its round eager where no other change keeps it local.
                    if let Some(next) = deferral.after_placement(a.rel, &cached).or_else(|| deferral.with_round_undone(a.rel))
                        && let Some(replans) = crate::code_rule_dsl::logic::profile::bound::<preparation::Replans>().0
                    {
                        super::joins::log(|| format!("replan: `{}` drawn into the cross-file part; pair caches {cached:?}; from {deferral:?} to {next:?}", a.rel));
                        replans.lock().insert(prepared_key, next);
                        return Err(Error::Plan(format!("{REPLAN}`{}` drawn into the cross-file part", a.rel)));
                    }
                    return Err(Error::Plan(format!("`{}` is answered on request in the cross-file part, which holds no documents to read it from (decision 0174 §6)", a.rel)));
                }
            }
            if let Some(path) = std::env::var_os("RERAIL_SPLIT_DUMP") {
                dump_split(std::path::Path::new(&path), &split);
            }
            // The per-file memo's strata of the file-local part, kept with the prepared program (decision 0246 §4):
            // made before the store's writer is handed it.
            let memo_strata = std::sync::OnceLock::new();
            {
                let _s = crate::code_rule_dsl::logic::profile::span(|| "the per-file memo's strata".into());
                // The local part's version: every split has one (0281 step 4).
                let v = Arc::clone(&split.versions.local);
                let rels: BTreeSet<String> = split.exports.iter().cloned().chain(v.outputs().map(|o| v.text(o).to_owned())).collect();
                let strata = memo::strata(&super::body::Placed::whole(Arc::clone(&v)), &rels).map_err(Error::Plan)?;
                let _ = memo_strata.set((memo::program_digest(&v), strata));
            }
            // One prepared program, shared by the process's cache, the store's writer and this run (each a copy before:
            // three of a 16 k-rule program's four forms at once, about 0.4 GB of the Python pack's peak).
            let decided = deciding.close();
            let prepared = Arc::new(Prepared { source, vocabulary: Arc::new(vocabulary), lowered, sets, matchers, demanded, pushed, factorized, located, merged, split, interned, documents: Default::default(), runs: preparation_runs, cone: Default::default(), maintained: Default::default(), parts: Default::default(), decided, memo_strata });
            if std::env::var_os("RERAIL_PREPARED_TRACE").is_some() {
                eprintln!("RERAIL_PREPARED_TRACE ({}) {} {label}: prepared, durable {:?}", phases::current().unwrap_or_else(|| "main".into()), rerail_prof::code_rule_dsl::prof::lower_hex(&prepared_key[..6]), durable.map(|d| d.is_some()));
            }
            keep_prepared(prepared_key, Arc::clone(&prepared));
            keep_durably(&prepared);
            prepared
        }
    };
    // A preparation ahead (decision 0734) ends here: its phase's run takes the program (`Ahead::take`). Not the
    // constants' run its preparation folds (`constants::derive`, under the preparation's binding): its rows are the
    // facts the program is prepared with. Ended here too, it wrote none, and the stage was prepared, and its constants
    // kept, with none: a stage reading `py_names`' exports (so prepared ahead) held `lscope` empty, no scope climbed
    // from a class, and `subclass` was empty.
    if phases::Ahead::only() && options.get(constants::OWN).is_none() {
        phases::Ahead::prepared(prepared_key, Arc::clone(&prepared), if reused { from } else { "prepared" });
        return Ok(Report::default());
    }
    let origin = ahead_from.unwrap_or(if reused { from } else { "prepared" });
    crate::code_rule_dsl::logic::profile::decision("program prepared", || match (reused, from) {
        (true, "store") => "read from the store: an earlier process prepared the same program and additions (decision 0073)".to_owned(),
        (true, _) => "reused: this process prepared the same program and additions before".to_owned(),
        (false, _) if durable.is_some() => "prepared, and stored for later processes (decision 0073)".to_owned(),
        (false, _) => "prepared".to_owned(),
    });
    let Prepared { source, vocabulary, lowered, sets, matchers, demanded, pushed, factorized, located, merged: (remerged, reshared), split: shared_split, interned: _, documents: _, runs: _, cone: shared_cone, maintained: shared_maintained, parts: shared_parts, decided: _, memo_strata: shared_strata } = &*prepared;
    let (remerged, reshared) = (*remerged, *reshared);
    // The prepared program's fields besides its rules, read from its source's version (decision 0276 §3).
    let head: &crate::code_rule_dsl::logic::program_image::Version = source;
    let head_outputs = head.output_names();
    let head_inputs = head.input_names();
    let head_settings = ProgramFields::settings(head);
    // The run takes the split's programs apart (`part` below): its own copy, the kept one shared.
    let mut split = { let _s = crate::code_rule_dsl::logic::profile::span(|| "the split, the run's copy".into()); shared_split.clone() };
    // Native request answers are inputs of the cone and cross-file part. No document
    // batch binds them, even when the program declares them as inputs in core.rerail.
    split.base.retain(|rel| !WORLD.iter().any(|(answer, _)| answer == rel));
    // The prepared program's fields, read from its version (decision 0281's path, step 4): no reader below reads its
    // tree's declarations.
    let prepared_placed = { let _s = crate::code_rule_dsl::logic::profile::span(|| "the prepared program, placed".into()); lowered.placed()? };
    let pf = { let _s = crate::code_rule_dsl::logic::profile::span(|| "the prepared program's fields".into()); prepared_placed.fields()? };
    // `RERAIL_DUMP_MATCHERS=<file>`: the rules reading a matcher's relation, and each matcher (a debugging aid), from the prepared program, made or kept.
    if let Ok(path) = std::env::var("RERAIL_DUMP_MATCHERS") {
        let mut text = String::new();
        for rule in source.rules().filter(|r| r.body().any(|l| l.atom().is_some_and(|a| source.rel_name(a.rel()).starts_with(matchers::PREFIX)))) {
            text.push_str(&format!("{}\n", source.show_rule(rule)));
        }
        for (rel, matcher, captures) in matchers.iter() {
            text.push_str(&format!("{rel}\t{captures:?}\t{matcher}\n"));
        }
        let _ = std::fs::write(path, text);
    }
    // A program none of whose rules reads a document runs over none: its file-local rules make only constants (which
    // both parts derive: `file_local::FileLocal::constants`), and the cross-file part reads no base relation but the
    // run's constants (an earlier phase's exports, the options). A later phase reading only an earlier one's exports
    // is such a program: an edit costs it what the exports' delta does, not a pass over every file.
    // The parts' versions (decision 0244), each dropped where the run edits its tree (the cross memo's split, the cone
    // of requests, the run's constants): that part's run makes its image of the tree, as before (t36 item 7 step 9).
    let (local_version, mut cross_version) = (split.versions.local.clone(), split.versions.cross.clone());
    // The parts as the split made them, which the memo's and the components' keys are digests of (decision 0173 §7).
    let local_v = Arc::clone(&local_version);
    crate::code_rule_dsl::logic::profile::decision("the file-local part's made passes, by what their relations read (decision 0597 rule 8)", || {
        let by = crate::code_rule_dsl::logic::contexts::tape_local(&local_v);
        if by.is_empty() {
            return format!("none ({} passes made)", crate::code_rule_dsl::logic::passes_made::made(&local_v).len());
        }
        by.iter().map(|(pass, (own, hosted))| format!("{pass}: {} read their tape alone [{}], {} a host's [{}]", own.len(), own.iter().cloned().collect::<Vec<_>>().join(" "), hosted.len(), hosted.iter().cloned().collect::<Vec<_>>().join(" "))).collect::<Vec<_>>().join("; ")
    });
    // The file-local part's fields, as the split made it: the run reads the part's rules and fields from its version.
    let local_placed = super::body::Placed::whole(Arc::clone(&local_v));
    let local_f = { let _s = crate::code_rule_dsl::logic::profile::span(|| "the file-local part's fields".into()); local_placed.fields()? };
    // The base relations' layouts (core.rerail's, decision 0361 item 5): the columns they answer are not counted when a
    // chunk's base relations are measured (`sampled_statistics_unanswered`), but for a relation whose facts the run's
    // rows broke (step 6, `Shapes::for_run` at each measure).
    let base_shapes = { let _s = crate::code_rule_dsl::logic::profile::span(|| "the base relations' shapes".into()); super::kept_analyses::shapes(&local_v) };
    let constants_only = {
        // The split's (`Programs::constants`): empty where no document is read, and then so is the file-local part.
        let constant = &split.constants;
        local_v.rules().all(|r| constant.contains(local_v.rel_name(r.head().rel())))
    };
    if t.is_none() && constants_only && split.base.iter().all(|r| crate::code_rule_dsl::typing::file_local::run_constant(head, r)) && !docs.is_empty() {
        crate::code_rule_dsl::logic::profile::decision("documents", || format!("none read: no rule reads a document, so the run is over none of the {} files", docs.len()));
        docs.clear();
    }
    // The text tests' plans compiled once for the process (decision 0075), their groups of automata images (0264):
    // read from the engine's bundle or its build's image store when it or an earlier process determinized them.
    // A group is determinized where that pays: kept in the image store for later runs, or for a run over many
    // documents. A small run with no store searches few strings, and runs a group on the lazy DFA
    // (O-vocabulary-dfa-reuse).
    // Compiled at the run's first string tested, from the images of its groups read here, before the first wave
    // (`rr::HeldDfas`): a run that tests none (every file a memo hit, every stratum clean) lowers and compiles none.
    // Which groups they are is a function of the tests, kept with the program.
    let group_keys = {
        let _s = crate::code_rule_dsl::logic::profile::span(|| "the text tests' groups of automata".into());
        super::kept_analyses::kept_value(source, "text tests' groups", 1, &[], || vocabulary.group_keys(), |keys| keys.iter().map(|k| vec![crate::code_rule_dsl::logic::front::Value::Str(k.as_str().into())]).collect(), |rows| rows.iter().map(|r| match r.first() { Some(crate::code_rule_dsl::logic::front::Value::Str(k)) => Some(k.to_string()), _ => None }).collect())
    };
    let groups = { let _s = crate::code_rule_dsl::logic::profile::span(|| "the groups' images, read".into()); Arc::new(crate::code_rule_dsl::logic::rr::HeldDfas::read(crate::code_rule_dsl::logic::rr::ImageDfas(crate::code_rule_dsl::logic::rr::image_store()), &group_keys)) };
    let dense = groups.stored() || docs.len() >= DENSE_TEXT_DOCS;
    // The run's text tests, each string tested once: the batches' and every program the run evaluates (`Hooks::texts`),
    // compiled at the first string tested.
    let vocabulary = { let _s = crate::code_rule_dsl::logic::profile::span(|| "the text tests, again for the run".into()); Arc::new(vocabulary.again().compiling_with(groups, dense)) };
    if !demanded.is_empty() {
        crate::code_rule_dsl::logic::profile::decision("demand (magic sets)", || format!("{} negated tests computed only for the nodes their readers bind: {}", demanded.len(), demanded.join(", ")));
    }

    if !pushed.is_empty() {
        crate::code_rule_dsl::logic::profile::decision("file-local joins pushed into the chunks", || format!("{} cross-file rules read a join made per chunk instead of its base relations (first: {})", pushed.len(), pushed.iter().take(6).cloned().collect::<Vec<_>>().join(", ")));
    }
    if !factorizing {
        crate::code_rule_dsl::logic::profile::decision("factorized store (decision 0099)", || {
            if loading_run { "off: a run that reads the file system answers its loads by the exports' locations".to_owned() } else { "off (RERAIL_FACTORIZE=off or the run's `factorize: off`): every export handed on whole".to_owned() }
        });
    }
    for line in factorized.iter() {
        crate::code_rule_dsl::logic::profile::decision("factorized store (decision 0099)", || line.clone());
    }
    if remerged > 0 {
        crate::code_rule_dsl::logic::profile::decision("merged after the joins were pushed", || format!("{remerged} relations merged into an identical one ({reshared} classes shared across programs)"));
    }
    // A probe the split places nowhere keys nothing (its export is read whole, `memo::StageDigests`): it leaves the
    // memo on. So does an output of the run's values alone (`views`, the split's `run_values`: a stage's allowlist read
    // from a file, `er_io_entry`): no file's rows, the cross part writes it once.
    let unlocated: Vec<&str> = split.exports.iter().map(String::as_str).chain(local_f.outputs().filter(|r| !phases::is_probe(r))).filter(|r| !split.views.contains(*r) && split.locations.get(*r).is_none_or(|v| v.is_empty())).collect();
    // A file-local part reading the run's options (`file_local::option_input`) is memoised under them too.
    drop(section.take()); section = Some(crate::code_rule_dsl::logic::profile::span(|| "the memo's program and the components' plan".into()));
    // A digest under the rows of the phases' exports among `reads`, which are not in the program's text. Those read as
    // settings (`file_local::setting_input`, `tsx_names`'s) key each file's entry by the rows it can read of them
    // instead (`memo::settings_scopes`), not every file's by all of them. So do a stage's or an earlier phase's exports
    // read by probes (`phased::is_probed`, decision 0709 §3): an entry's identity digests their rows at its probes, or
    // all of them where it reads one whole (`memo::StageDigests`). Folded into the plan, every row of one keyed every
    // entry: `calls_p3`'s `types__owner`, read per file, made a definition moved to a module of its own a new plan,
    // and the program's part, finding no documents' table under it (0458), took every document as changed.
    // The phases' rows and runs, where the run first reads them: run beside its preparation (`phases::start`).
    let taken = match phases_under_way {
        Some(under_way) => Some(under_way.wait()?),
        None => phases_taken,
    };
    if let Some((facts, runs)) = taken {
        debug_assert_eq!(
            planned_keys.iter().flatten().cloned().collect::<BTreeSet<_>>(),
            runs.iter().flat_map(|r| r.keys.iter().cloned()).collect::<BTreeSet<_>>(),
            "the phases' keys as planned are their runs'"
        );
        for (rel, rows) in facts {
            if !beside_phases.contains(&rel) {
                phased.insert(rel, rows);
            }
        }
        phase_runs = runs;
    }
    phase_runs.splice(0..0, phase_one_run.take());
    // The plans of the runs nested in this one (`Report::plans`): its phases', its constants', Git's helper runs and phase 0's.
    let nested_plans: Vector<[u8; 32]> = {
        let mut p: Vector<[u8; 32]> = phase_runs.iter().flat_map(|r| r.report.plans.iter().copied())
            .chain(constants_plans)
            .chain(git_plans)
            .chain(given.derived.iter().flat_map(|g| g.plans.iter().copied()))
            .collect();
        p.sort();
        p.dedup();
        p
    };
    // The phases' frames (`frame`, t33 K4), named in the manifest after the constants' and phase 1's (above).
    if durable.is_some() {
        for run in &phase_runs {
            let Some((key, kept)) = &run.frame else { continue };
            if let Some(kept) = kept {
                if let Some(arc_store) = phases::reading_store() {
                    frame::put_async(arc_store, *key, kept.clone());
                } else {
                    frame::put(store, key, kept);
                }
            }
            let (text, plan) = frame::named(key);
            memo::named_source(store, text, true, None, &late_sources);
            if !program_plans.contains(&plan) {
                program_plans.push(plan);
            }
        }
    }
    let under_phased = |digest: [u8; 32], reads: &BTreeSet<&str>| -> [u8; 32] {
        let by_rows: BTreeSet<&str> = reads
            .iter()
            .copied()
            .filter(|r| phased.contains_key(*r) && !crate::code_rule_dsl::typing::file_local::setting_input_in(head, r) && !crate::code_rule_dsl::logic::plan::phased::is_probed(r))
            .collect();
        if by_rows.is_empty() { digest } else { memo::with_rows(digest, by_rows.iter().map(|r| (*r, &phased[*r]))) }
    };
    let memo_local = { let _s = crate::code_rule_dsl::logic::profile::span(|| "the file-local program's digest".into()); memo::program_digest(&local_v) };
    let memo_program = {
        let digest = memo_local;
        let reads_options = local_v.rules().flat_map(|r| r.reads()).any(|a| crate::code_rule_dsl::typing::file_local::option_input(local_v.rel_name(a.rel())));
        let digest = if reads_options { memo::with_options(digest, options) } else { digest };
        // The text tests the part reads, by what they test: their relations' rows are the batch's, made from the run's
        // vocabulary, which the program's digest does not hold (`strtest_0` is whichever pattern the program's first
        // test has).
        let patterns: BTreeSet<(&str, String)> = local_v.rules().flat_map(|r| r.reads()).map(|a| local_v.rel_name(a.rel())).filter_map(|r| Some((r, vocabulary.pattern_of(r)?))).collect();
        let digest = if patterns.is_empty() { digest } else { memo::with_patterns(digest, patterns.iter().map(|(r, p)| (*r, p.as_str()))) };
        // Under the earlier phases' rows only those rules read that a memoised row depends on (an export's or an
        // output's): a constant the per-file part derives for nothing it keeps (phase 1's keys) does not change a
        // file's entry. Nor does a constant the cross-file part reads (phase 1's `py_own`): its rows name no document,
        // and a file's entry holds none of them; one a per-file rule reads is reached through that rule.
        // The constants are the split's (`Programs::constants`): on the file-local part's relations, the part's own
        // (its rules read no cross-file relation).
        // (Checked against the part's own in a debug build, where the split is made: `file_local::assemble`.)
        let constant = &split.constants;
        // Not a probe (decision 0709 §3): its rows key its reader's entry by the exports' rows at them, and are keyed so
        // themselves (`memo::StageDigests`). Its reader, where a kept relation reads it, reaches the same exports. A
        // probe of a rule nothing kept reads (`names.rerail`'s `class_anc`, in a policy over imports) folded every
        // row of `py_names`'s exports into the plan: each edit was a new plan, and the cross part, finding no
        // documents' table under it (0458), derived every reader of a base relation again.
        let mut kept: BTreeSet<&str> = split
            .exports
            .iter()
            .map(String::as_str)
            .chain(local_v.outputs().map(|a| local_v.text(a)))
            .filter(|r| !constant.contains(*r) && !phases::is_probe(r))
            .collect();
        // What the rules of every kept relation read, reached from the kept ones.
        let mut todo: Vec<&str> = kept.iter().copied().collect();
        let mut reaching: BTreeSet<&str> = BTreeSet::new();
        while let Some(rel) = todo.pop() {
            let Some(id) = local_v.rel(rel) else { continue };
            for rule in local_v.heads(id) {
                for a in rule.reads() {
                    let read = local_v.rel_name(a.rel());
                    reaching.insert(read);
                    if kept.insert(read) {
                        todo.push(read);
                    }
                }
            }
        }
        under_phased(digest, &reaching)
    };
    // Each relation a file's entry holds, by its identity (decision 0225 §2): a rule's edit misses only the relations
    // derived from it, in every file; the others are read from the entry.
    // The tree's projection: `core.rerail`'s for a program that includes it, T's for one that declares its base relations
    // itself (decision 0046); relations no rule reads are not made. Made before the memo's identities: an entry's
    // rows are its relations' only under the projection they were made under (`Projection::rows_digest`).
    let read: BTreeSet<String> = { let _s = crate::code_rule_dsl::logic::profile::span(|| "the relations read".into()); prepared_placed.v.rules().flat_map(|r| r.reads().map(|a| prepared_placed.v.rel_name(a.rel()).to_owned()).collect::<Vec<_>>()).collect() };
    let projection = {
        let _s = crate::code_rule_dsl::logic::profile::span(|| "the tree's projection".into());
        // The text kinds demanded, a function of the program and its matchers, kept by them (t33 K4).
        let demand = {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "the text kinds demanded".into());
            let mut given: Vec<u8> = Vec::new();
            for (rel, text, names) in matchers.iter() {
                for part in std::iter::once(rel).chain(std::iter::once(text)).chain(names) {
                    given.extend_from_slice(part.as_bytes());
                    given.push(0);
                }
                given.push(1);
            }
            super::kept_analyses::kept_value(source, "text kinds demanded", 3, &[&given], || super::text_demand::text_kind_demand(source, matchers), super::text_demand::demand_rows, super::text_demand::demand_of_rows)
        };
        // The spans whose text a rule reads as rows, a function of the split's parts, kept with them as the text kinds
        // are (t33 K4): of the parts, where a `source` or `src_line` span's `text` a file-local rule binds is read off
        // the source (`@rr_node_text_any`, decision 0353 row 7), so no row of its text is made for it.
        let spans = {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "the spans whose text is read".into());
            let of = |v: &crate::code_rule_dsl::logic::program_image::Version| super::kept_analyses::kept_value(v, "spans whose text is read", 2, &[], || super::text_demand::span_text_demand(v), super::text_demand::span_rows, super::text_demand::span_of_rows);
            let ((mut spans, mut tokens), (cross, cross_tokens)) = (of(&local_v), of(&cross_version));
            spans.extend(cross);
            tokens |= cross_tokens;
            (spans, tokens)
        };
        super::text_demand::projection_with(source, read.clone(), matchers, demand, spans)
    };
    let base_rows = { let _s = crate::code_rule_dsl::logic::profile::span(|| "the projection's digest".into()); projection.rows_digest() };
    // An asked phase's held relations (decision 0705): those its rules that read a round's asks read, the asks not
    // among their own reads. An entry holds their rows, so a later round's partial hit derives the asks' rules alone.
    // Callable relations (the spike): their callees, from the prepared program's source (the prepared program is the
    // caller alone, as the store keeps it), lowered as the run's program is.
    // Every callee's rules are one program (`Split::program`), lowered once.
    let (callees, callee_program): (Vec<preparation::callable::Callee>, Option<Arc<crate::code_rule_dsl::logic::program_image::Version>>) = match preparation::callable::split(source).map_err(|e| Error::Plan(format!("the prepared program's callees: {e}")))? {
        None => (Vec::new(), None),
        Some(s) => {
            let (v, _, _) = lower::lower_version(s.program.clone(), dialect, &mut |s| Ok(store.intern_atoms(s).map_err(|e| Error::Plan(e.to_string()))?.into_iter().collect()))?;
            (s.callees, Some(v))
        }
    };
    // What the callees read of a file: held to the cross part's end, each chunk's where its engine made it (`calls::Held`),
    // and in the entries as an asked phase's held relations are (decision 0705), for a file the memo gives.
    let call_reads: BTreeSet<String> = callees.iter().flat_map(|c| c.reads.iter().cloned()).collect();
    let unheld = |r: &str| !split.file_local.contains(r) || split.locations.get(r).is_none_or(|l| l.is_empty());
    let refused: Vec<String> = callees
        .iter()
        .filter_map(|c| {
            let bad: Vec<&str> = c.reads.iter().map(String::as_str).filter(|r| unheld(r)).collect();
            (!bad.is_empty()).then(|| format!("{} reads {}", c.callable.rel, bad.join(", ")))
        })
        .collect();
    if !refused.is_empty() {
        return Err(Error::Plan(format!("a callable reads what is not a file's relation with a location column (a call reads its file's relations): {}", refused.join("; "))));
    }
    let (mut asked_held_rels, asked_exports) = asked_held(&local_v, phased.keys().map(String::as_str), &split.locations, &split.exports, &split.base, &|r| syntax::has_view(projection.shape, r));
    asked_held_rels.extend(call_reads.iter().cloned());
    // Decision 0734: the stage's run holds the per-file relations the program derives and reads too; the program's run
    // takes them as inputs, each chunk's read from its files' entries. The stage's run is the one of its phase that is
    // no constants' run and has not held them yet (a run nested in it, its constants', is neither); the program's is
    // the run that reads the stage's exports.
    let shareds = crate::code_rule_dsl::logic::profile::bound::<calls::SharedBound>().0;
    // This run's role in each: the stage's run of at most one, and a reader of every other whose stage's exports it reads.
    let stage_shared: Option<Arc<calls::Shared>> = shareds.iter().find(|sh| phases::current().as_deref() == Some(sh.stage.as_str()) && options.get(constants::OWN).is_none() && !sh.inner.lock().started).cloned();
    let read_shared: Vec<Arc<calls::Shared>> = shareds.iter().filter(|sh| {
        let prefix = format!("{}{}", sh.stage, crate::code_rule_dsl::logic::plan::phased::SEP);
        !stage_shared.as_ref().is_some_and(|st| Arc::ptr_eq(st, sh)) && local_version.inputs().any(|a| local_version.text(a).starts_with(&prefix))
    }).cloned().collect();
    let per_file = |r: &str| split.file_local.contains(r) && split.locations.get(r).is_some_and(|l| !l.is_empty());
    // A relation's rows are the program's as the stage's run derives them where its ids are the same in both runs: a
    // node's and a token's id is its tape position (`NodeIds::Tape`, decision 0724 §1) and a line's its number, whatever
    // the projection; a match's or a place's span takes a slot of the spans its run's projection makes, so a relation
    // holding one is the program's own. An export of the stage is not either: its rows are cut to what the stage's cross
    // part asks of it (`DemandExports`, `FactorizeExports`).
    let tape_ids = crate::code_rule_dsl::facts::vtab::syntax::node_ids() == crate::code_rule_dsl::facts::vtab::syntax::NodeIds::Tape;
    let same_ids = |r: &str| tape_ids && local_v.columns_of(r).is_some_and(|c| c.iter().all(|(_, t)| !matches!(t.as_str(), "match" | "place")));
    // The stage names the relations below it as the rule files do, before preparation; this run's version may hold
    // one keyed by its document (`doc_key`: `def` is `def_rr_dk`), the name both runs then derive and read.
    let prepared_name = |r: &str| -> String {
        let keyed = preparation::doc_key::keyed_name(r);
        if local_v.columns_of(&keyed).is_some() { keyed } else { r.to_owned() }
    };
    // The relations this run takes from each share it reads (the first share naming one gives it): those the stage
    // held that this run's split puts per file, where the stage's run left every file's entry. None otherwise: the
    // run derives them, as without a stage.
    let taken_from: Vec<BTreeSet<String>> = {
        let mut seen: BTreeSet<String> = BTreeSet::new();
        read_shared.iter().map(|sh| {
            let inner = sh.inner.lock();
            let got: BTreeSet<String> = match inner.complete && inner.plan.is_some() {
                true => inner.held.iter().filter(|(r, cols)| per_file(r) && same_ids(r) && projection_of(cols.as_deref(), local_v.columns_of(r).as_deref()).is_some() && !seen.contains(*r)).map(|(r, _)| r.clone()).collect(),
                false => BTreeSet::new(),
            };
            seen.extend(got.iter().cloned());
            got
        }).collect()
    };
    let shared_taken: BTreeSet<String> = taken_from.iter().flatten().cloned().collect();
    // Every relation a stage held is the reading run's to take (the first share naming one gives it): one left to
    // derive again is the second build of every document 0734 exists to remove, so it is a failure, never a quiet
    // fallback. Derived by a rule of either part: one neither derives (a context's relation the program's demand
    // dropped) is not derived again.
    {
        let derives = |r: &str| [&local_version, &cross_version].iter().any(|v| v.rules().any(|q| v.rel_name(q.head().rel()) == r));
        let mut left: Vec<String> = Vec::new();
        for sh in &read_shared {
            let inner = sh.inner.lock();
            left.extend(inner.held.iter().filter(|(r, _)| !shared_taken.contains(*r) && derives(r)).map(|(r, cols)| {
                let why = if !split.file_local.contains(r) { "not file-local here".to_owned() } else if !per_file(r) { "no location here".to_owned() } else if !same_ids(r) { "ids of its run".to_owned() } else if projection_of(cols.as_deref(), local_v.columns_of(r).as_deref()).is_none() { format!("columns not the stage's: the stage's {cols:?}, here {:?}", local_v.columns_of(r)) } else { format!("the stage's run left files without their entries: {}", inner.why.iter().cloned().collect::<Vec<_>>().join("; ")) };
                format!("{r} ({}: {why})", sh.stage)
            }));
        }
        assert!(left.is_empty(), "decision 0734: the run refuses its stages' held relations, so it would derive them and build their documents again: {}", left.join(", "));
    }
    // As a stage's run: only what its part still derives and takes from no earlier stage. Its preparation's demand may
    // cut a relation the program reads (the data layer's `pt_callee`), which the stage's run then never holds, and the
    // program derives it.
    // A relation its run's demand restricts holds the rows its own readers asked for alone, under its name: the data
    // layer's form `unparen` (`unparen(a, b) :- magic_unparen_bf(a), …`) held so by the first of two stages made the
    // program's `p40_PLP` 22 rows where 15 hold. So too each relation that reads one. Not held.
    let partial: BTreeSet<&str> = {
        use crate::code_rule_dsl::logic::plan::body::{PRODUCT_DEMAND, READER_DEMAND};
        let demand = |r: &str| r.starts_with("magic_") || r.starts_with("demand_") || r.starts_with(READER_DEMAND) || r.starts_with(PRODUCT_DEMAND);
        let mut partial: BTreeSet<&str> = local_v.rules().flat_map(|q| q.reads().map(|a| local_v.rel_name(a.rel())).collect::<Vec<_>>()).filter(|r| demand(r)).collect();
        loop {
            let more: Vec<&str> = local_v.rules().filter(|q| !partial.contains(local_v.rel_name(q.head().rel())) && q.reads().any(|a| partial.contains(local_v.rel_name(a.rel())))).map(|q| local_v.rel_name(q.head().rel())).collect();
            if more.is_empty() { break partial; }
            partial.extend(more);
        }
    };
    // Whether this run may keep its files' entries, as `memoised` below decides it from what is known here: a stage's
    // run that keeps none holds nothing (its readers find no entry), and holding made each relation whole in it (the
    // data layer's `staged_5422c9467f01`, whose valued probes name no document: 206 relations held, none read).
    let may_memoise = tapes.is_some() && t.is_none() && unlocated.is_empty() && std::env::var("RERAIL_CORPUS_MEMO").map_or(true, |v| v != "off") && options.get("memo").and_then(|v| v.as_str()) != Some("off");
    // The relations held for the program, kept whole by this run's demand (`demand::kept_whole`).
    let mut _kept_whole = None;
    if let Some(sh) = &stage_shared {
        let derives: BTreeSet<&str> = local_v.rules().map(|q| local_v.rel_name(q.head().rel())).collect();
        let here: BTreeSet<String> = if !may_memoise { BTreeSet::new() } else { sh.rels.iter().map(|r| prepared_name(r)).filter(|r| per_file(r) && same_ids(r) && !split.exports.contains(r) && derives.contains(r.as_str()) && !shared_taken.contains(r) && !partial.contains(r.as_str())).collect() };
        asked_held_rels.extend(here.iter().cloned());
        _kept_whole = Some(super::demand::kept_whole(here.clone()));
        let mut inner = sh.inner.lock();
        inner.held = here.iter().map(|r| (r.clone(), local_v.columns_of(r))).collect();
        inner.started = true;
        inner.complete = true;
    }
    crate::code_rule_dsl::logic::profile::decision("relations the stage derives for the program (decision 0734)", || {
        let mut said: Vec<String> = Vec::new();
        if let Some(sh) = &stage_shared {
            // Each relation below the stage it does not hold, and why.
            let derives: BTreeSet<&str> = local_v.rules().map(|q| local_v.rel_name(q.head().rel())).collect();
            let held = sh.inner.lock().held.keys().cloned().collect::<BTreeSet<_>>();
            let left: Vec<String> = sh.rels.iter().map(|r| prepared_name(r)).filter(|r| !held.contains(r)).map(|r| {
                let r = &r;
                let why = if !split.file_local.contains(r) { "not file-local here" } else if !per_file(r) { "no location here" } else if !same_ids(r) { "ids of its run" } else if split.exports.contains(r) { "an export" } else if !derives.contains(r.as_str()) { "not derived here" } else if shared_taken.contains(r) { "taken from an earlier stage" } else if partial.contains(r.as_str()) { "its run's demand restricts it" } else { "?" };
                format!("{r} ({why})")
            }).collect();
            if !may_memoise {
                said.push(format!("{}: holds none of the {} below it the program reads: its run keeps no entries", sh.stage, sh.rels.len()));
            } else {
                said.push(format!("{}: holds {} of the {} below it the program reads; not held: {}", sh.stage, held.len(), sh.rels.len(), left.join(", ")));
            }
        }
        for (sh, taken) in read_shared.iter().zip(&taken_from) {
            let (complete, memoised) = { let i = sh.inner.lock(); (i.complete, i.plan.is_some()) };
            // Each held relation this run does not take, and why: its split puts it elsewhere, or its ids are its run's.
            let left: Vec<String> = sh.inner.lock().held.iter().filter(|(r, _)| !taken.contains(*r)).map(|(r, cols)| {
                let why = if shared_taken.contains(r) { "taken from another stage" } else if !split.file_local.contains(r) { "not file-local here" } else if !per_file(r) { "no location here" } else if !same_ids(r) { "ids of its run" } else if projection_of(cols.as_deref(), local_v.columns_of(r).as_deref()).is_none() { "other columns here" } else if !memoised { "the stage's run kept no entries" } else if !complete { "the stage's run left a file without its entry" } else { "?" };
                if why == "other columns here" {
                    return format!("{r} (other columns: the stage's {:?}, here {:?})", cols, local_v.columns_of(r));
                }
                format!("{r} ({why})")
            }).collect();
            said.push(format!("the program reads {} from {}'s entries: {}; not taken: {}", taken.len(), sh.stage, taken.iter().cloned().collect::<Vec<_>>().join(", "), left.join(", ")));
        }
        if said.is_empty() { "none".to_owned() } else { said.join("; ") }
    });
    let asked_held_rels: Arc<BTreeSet<String>> = Arc::new(asked_held_rels);
    // Where a later round's cone stops: the held relations and the exports the asks' rules read, each an entry's rows.
    let asked_bounds: Arc<BTreeSet<String>> = Arc::new(asked_held_rels.iter().chain(&asked_exports).cloned().collect());
    let call_held = std::cell::RefCell::new(calls::Held::default());
    if !asked_held_rels.is_empty() {
        crate::code_rule_dsl::logic::profile::decision("an asked phase's held relations (decision 0705)", || asked_held_rels.iter().cloned().collect::<Vec<_>>().join(", "));
    }
    let memo_ids = {
        let rels: BTreeSet<String> = split.exports.iter().cloned().chain(local_v.outputs().map(|o| local_v.text(o).to_owned())).chain(asked_held_rels.iter().cloned()).collect();
        // The strata are the prepared program's, for its file-local part: made once, kept with it.
        let kept = shared_strata.get().filter(|(digest, _)| *digest == memo_local).map(|(_, s)| s);
        let made;
        let strata = match kept {
            Some(s) => {
                crate::code_rule_dsl::prof::count("corpus.memo_strata_kept", 1);
                s
            }
            None => {
                crate::code_rule_dsl::prof::count(if shared_strata.get().is_some() { "corpus.memo_strata_other_part" } else { "corpus.memo_strata_made" }, 1);
                made = { let _s = crate::code_rule_dsl::logic::profile::span(|| "the memo's strata, made".into()); memo::strata(&local_placed, &rels).map_err(Error::Plan)? };
                let _ = shared_strata.set((memo_local, made.clone()));
                &made
            }
        };
        debug_assert!(phased.keys().all(|r| local_v.rel(r).is_none_or(|id| local_v.heads(id).next().is_none())), "an earlier phase's export the file-local part derives");
        let _s = crate::code_rule_dsl::logic::profile::span(|| "the memo's identities".into());
        // The stages' exports (decision 0709) key a file's entry by the rows of them its probes read.
        let (probes, whole) = phases::stage_probes();
        let local_probe = |p: &str| local_v.outputs().any(|o| local_v.text(o) == p) && split.locations.get(p).is_some_and(|l| !l.is_empty());
        // A probe of values alone (`phases`' `_v`, a reader binding no location) is a relation of values to the
        // split, which locates it (decision 0680): the file-local part outputs its located twin, a location and the
        // probe's columns, as a located probe is, and the cross part reads the probe back from it. The twin is an
        // export of the part, so the entry holds its rows among its exported rows, of the store's atoms: the entry
        // keys by them (`memo::StageDigests`' twins).
        let mut twins: BTreeSet<String> = BTreeSet::new();
        let probes: Vec<(String, String, Vec<usize>)> = probes
            .into_iter()
            .map(|(p, e, cols)| {
                if local_probe(&p) {
                    return (p, e, cols);
                }
                let cross = &split.versions.cross;
                let twin = cross.rel(&p).and_then(|id| cross.heads(id).flat_map(|r| r.reads().map(|a| cross.rel_name(a.rel()).to_owned()).collect::<Vec<_>>()).find(|q| local_probe(q)));
                match twin {
                    Some(t) => {
                        twins.insert(t.clone());
                        (t, e, cols)
                    }
                    None => (p, e, cols),
                }
            })
            .collect();
        let atoms = |texts: &[&str]| store.intern_atoms(texts).ok().map(|ids| ids.iter().map(|&a| i64::from(a)).collect::<Vec<i64>>());
        (strata.identities_with(options, &phased, &base_rows, &|r| vocabulary.pattern_of(r), &|r| crate::code_rule_dsl::typing::file_local::setting_input_in(head, r)), memo::StageDigests::of(&phased, &probes, &whole, strata, &local_probe, &twins, &atoms))
    };
    let (memo_ids, stage_digests) = memo_ids;
    let memo_space = {
        let _s = crate::code_rule_dsl::logic::profile::span(|| "the memo's space".into());
        memo::space_digest(&memo_ids, &local_placed, phases::current().as_deref())
    };
    // The file-local outputs, whose memo entries hold lines (recorded for a SQL session below).
    let local_outputs: Vec<String> = local_f.outputs().map(str::to_owned).collect();
    // `declared_ret` rows come from outside the memo's key (`corpus::typing`): a program whose per-file rules still read
    // them after pruning is not memoised (a round of `world` does not read them). The memo holds the per-file part's
    // entries alone; the cross part reads the rows as an input of each run. Asked of the whole program, a stage whose
    // cross part read them (`gives` in `typing/programs/workload.rerail`) kept no entry, and the program refused its
    // held relations (decision 0734).
    let reads_declared = { let _s = crate::code_rule_dsl::logic::profile::span(|| "whether declared_ret is read".into()); local_v.rules().any(|r| r.body().filter_map(|l| l.atom()).any(|a| local_v.rel_name(a.rel()) == "declared_ret")) };
    // The memo: the tape cache's (decision 0052), a session's too.
    let memo = match &tapes {
        Some(cache) if t.is_none() => Some(memo::Memo::Stored(cache)),
        _ => None,
    };
    let memoised = memo.is_some() && t.is_none() && unlocated.is_empty() && !reads_declared && std::env::var("RERAIL_CORPUS_MEMO").map_or(true, |v| v != "off") && options.get("memo").and_then(|v| v.as_str()) != Some("off");
    // W's reference graph, for a program that reads it from W's Rust (`python/references_w.rerail`): its Python files
    // summarized as their documents are built, linked once they all are, and bound for the cross-file part
    // (`w_references`). Not memoised: the graph needs every file's tape, which a memo hit does not build.
    let w_graph = if label == "python" {
        let paths: Vec<String> = docs.iter().map(|(_, p)| p.clone()).filter(|p| !text_document(root, p, label)).collect();
        w_references::Files::new(&head_settings, &read, &paths, &package_markers)?
    } else {
        None
    };
    // Its entries are still written: the program's run reads the stage's (decision 0734), and a stage reading W's graph
    // otherwise left the program to derive every relation and build every document again. It reads none: W's graph
    // needs every file's tape, which a hit does not build, so every file is evaluated.
    let memo_reads = w_graph.is_none();
    crate::code_rule_dsl::logic::profile::decision("per-file memo", || match (&located, memoised) {
        (_, true) => format!("each file's file-local rows are memoised under its content, path and the run's plan; {} relations given a document column", located.as_ref().map_or(0, Vec::len)),
        (Err(blocked), _) => format!("{}: off: rows of {blocked:?} name no document", phases::current().as_deref().unwrap_or("the program")),
        _ => format!("{}: off ({})", phases::current().as_deref().unwrap_or("the program"), if memo.is_none() { "no persistent store" } else if t.is_some() { "T's facts" } else if unlocated.is_empty() { "typing, RERAIL_CORPUS_MEMO=off or the run's `memo: off`" } else { return format!("{}: off (relations without a location column: {unlocated:?})", phases::current().as_deref().unwrap_or("the program")) }),
    });
    // A revision's module names read its package markers (`package_root_modules`): each consulted one is an input.
    if crate::git_workspace::snapshot::contains(root) {
        consulted.extend(package_markers.iter().map(|(directory, present)| {
            ("package_marker".to_owned(), directory.clone(), present.to_string())
        }));
    }
    let part_of = |version| lowered.with_version(version);
    crate::code_rule_dsl::logic::profile::decision("file-local split", || {
        format!(
            "{} rules run per chunk over its files (file-local); {} rules run once over all files (cross-file); {} relations exported to the cross part, {} base relations kept for it; exports and file-local outputs without a location column: {:?}",
            local_v.rules().count(),
            cross_version.rules().count(),
            split.exports.len(),
            split.base.len(),
            split.exports.iter().map(String::as_str).chain(local_f.outputs().filter(|o| !split.exports.iter().any(|x| x == o))).filter(|e| split.locations.get(*e).is_none_or(|v| v.is_empty())).collect::<BTreeSet<_>>()
        )
    });
    crate::code_rule_dsl::logic::profile::decision("cross-file causes", || {
        // Root causes only: a relation cross-file because it reads another is listed under that one.
        let causes = &split.causes;
        let mut roots: Vec<String> = causes.iter().filter(|(_, why)| !why.starts_with("reads cross-file ")).map(|(rel, why)| format!("{rel}: {why}")).collect();
        let total = roots.len();
        roots.truncate(60);
        format!("{total} relations cross-file of their own ({} by reading them): {}", causes.len() - total, roots.join("; "))
    });
    crate::code_rule_dsl::logic::profile::decision("nearest ancestors", || {
        let names: Vec<&str> = sets.iter().map(|(n, _)| n.as_str()).collect();
        format!("{} sets, each made per looked-up node, or for the batch by the transducer's file-local FIX (bound {binding:?}) where the planner expects more lookups than that costs (decision 0143): {}", sets.len(), names.join(", "))
    });
    // Requests answered inside the fixpoint (decision 0065 §2a): the cross-file part's cone of requests runs first,
    // pausing for answers. A load's answer is the loaded document's rows of every per-file relation the cone reads,
    // made by the chunk path as any file's are; the rest of the cross-file part reads the cone's rows as inputs.
    drop(section.take()); section = Some(crate::code_rule_dsl::logic::profile::span(|| "the cone of requests".into()));
    // A program whose every file read its preparation decided away (decision 0665: a read of a setting the run does
    // not give, `env("python.venv", e)`) loads nothing.
    // A program with callable relations asks for them in its cross-file part itself (the spike, `calls`), as a
    // stratum of their answers above their request, when no request reads an answer and the cone of the file reads
    // (decision 0065 §2a) reads neither: the part runs once, each callable asked in bulk when its request is whole, and
    // an edit maintains the part by delta as it does a part without calls. Else (or with `RERAIL_CALLS_IN_CONE=on`)
    // the cone asks for them.
    let whole_cross = super::body::Placed::whole(shared_split.versions.cross.clone());
    let world_requests = world::answers(&whole_cross.fields()?);
    let world_reads = loading_run && !world_requests.is_empty();
    let files_cone = if world_reads { crate::code_rule_dsl::logic::answers::cone(&whole_cross, world_requests.keys().map(String::as_str)) } else { BTreeSet::new() };
    let calls_why: Option<String> = if callees.is_empty() {
        None
    } else if std::env::var("RERAIL_CALLS_IN_CONE").is_ok_and(|v| v == "on") {
        Some("RERAIL_CALLS_IN_CONE=on".to_owned())
    } else {
        callees
            .iter()
            .find(|c| crate::code_rule_dsl::logic::answers::cone(&whole_cross, std::iter::once(c.callable.request.as_str())).contains(c.callable.rel.as_str()))
            .map(|c| format!("a request reads its answers ({}'s)", c.callable.rel))
            .or_else(|| callees.iter().find(|c| files_cone.contains(c.callable.rel.as_str()) || files_cone.contains(c.callable.request.as_str())).map(|c| format!("the file reads' cone reads a call ({})", c.callable.rel)))
    };
    let calls_in_part = !callees.is_empty() && calls_why.is_none();
    crate::code_rule_dsl::logic::profile::decision("callable relations asked (the spike)", || match (callees.is_empty(), calls_why) {
        (true, _) => "none".to_owned(),
        (false, None) => format!("{} callables asked in the cross-file part, in bulk once each request is whole", callees.len()),
        (false, Some(why)) => format!("{} callables asked in the cone of requests ({why})", callees.len()),
    });
    let still_reads_world = world_reads || (!callees.is_empty() && !calls_in_part);
    let loading: Option<(Arc<crate::code_rule_dsl::logic::program_image::Version>, BTreeSet<String>)> = if still_reads_world {
        // The prepared split's cone, made once, of the cross-file part's version.
        let cone = shared_cone
            .get_or_init(|| cone_of(&super::body::Placed::whole(shared_split.versions.cross.clone()), &split.exports, &split.base, head, !calls_in_part).map(Arc::new).map_err(|e| e.to_string()))
            .clone()
            .map_err(Error::Plan)?;
        cross_version = cone.rest.clone();
        Some((cone.load.clone(), cone.reads.clone()))
    } else {
        None
    };
    // Each output the run writes, other than what the requests' cone makes (what it asks), a union of file-local
    // rows: every rule of one made in the cross-file part one atom of a file-local export.
    // Read from the parts' versions: the cross-file part's as the run made it.
    let cross_now = Arc::clone(&cross_version);
    let load_heads: BTreeSet<String> = match &loading {
        Some((v, ..)) => v.rules().map(|r| v.rel_name(r.head().rel()).to_owned()).collect(),
        None => BTreeSet::new(),
    };
    let union_of_exports = |r: crate::code_rule_dsl::logic::program_image::RuleRef<'_>| {
        let mut body = r.body();
        match (body.next().map(|l| l.view()), body.next()) {
            (Some(crate::code_rule_dsl::logic::program_image::Lit::Atom(a)), None) => !a.neg() && split.exports.iter().any(|x| x == cross_now.rel_name(a.rel())),
            _ => false,
        }
    };
    let cross_outputs: BTreeSet<&str> = cross_now.outputs().map(|a| cross_now.text(a)).collect();
    let not_per_document = head_outputs
        .iter()
        .filter(|o| cross_outputs.contains(o.as_str()) && !load_heads.contains(o.as_str()))
        .find(|o| cross_now.rel(o).is_some_and(|id| !cross_now.heads(id).all(&union_of_exports)))
        .cloned();
    // Decision 0431 §8: a string a rule parses is answered inside the file-local part's fixpoint, `parsed` the answer
    // of its request (`rr_embed_req`, decision 0065 §2a), the chunk's run admitting each tape value as it is asked;
    // `@parse`'s and `@splice`'s values too, `parse_of` and `splice_of` the answers of theirs (Q325: no rounds before
    // the fixpoint). The memo's keys are the split's, made before.
    let answering = guests::answering(&local_version);
    let parsing = !answering.is_empty();
    // Decision 0563 A: a run admits no guest where its file-local part answers no request (0431 §8), it is not
    // `.embedded on` (0512), and none of its documents embeds a program (0431 §4: an HTML file's scripts, a Python
    // call's HTML argument are programs of their file, made at its load). A document whose language embeds nothing
    // has none; one whose language does has none where the store records its text, in its grammar, as loaded with no
    // programs (`programs_counts`). A text not loaded yet (a new file, an edit, an empty store) may have some. The
    // guest relations are then empty in both parts, so the rules no row can reach go, and what only they read.
    let embeds = may_embed(&docs, &consulted, store, &|path| source_texts.text(&root.join(path), false).or_else(|| crate::code_rule_dsl::tape::placed::read_text(&root.join(path)).ok().map(Arc::new)));
    let (local_version, cross_version, unfillable, asked_held_rels) = if !parsing && !embeds && !embedded_on(&*local_version) {
        let keep_local: Vec<String> = split.exports.iter().chain(asked_held_rels.iter()).cloned().collect();
        let (local, l) = preparation::unfillable(local_version, "file-local", &keep_local).map_err(Error::Plan)?;
        let (cross, c) = preparation::unfillable(cross_version, "cross-file", &[]).map_err(Error::Plan)?;
        let asked_held_rels = if l > 0 && !asked_held_rels.is_empty() {
            let derived_now: BTreeSet<&str> = local.rules().map(|r| local.rel_name(r.head().rel())).collect();
            let dropped: BTreeSet<String> = asked_held_rels.iter().filter(|r| !shared_taken.contains(*r) && !derived_now.contains(r.as_str())).cloned().collect();
            if dropped.is_empty() {
                asked_held_rels
            } else {
                if let Some(sh) = &stage_shared {
                    let mut inner = sh.inner.lock();
                    for r in &dropped {
                        inner.held.remove(r);
                    }
                }
                Arc::new(asked_held_rels.iter().filter(|r| !dropped.contains(*r)).cloned().collect())
            }
        } else {
            asked_held_rels
        };
        (local, cross, l + c, asked_held_rels)
    } else {
        (local_version, cross_version, 0, asked_held_rels)
    };
    let local_version = if parsing {
        let answers: BTreeMap<String, Vec<String>> = answering.iter().map(|(r, (produced, _))| (r.clone(), produced.clone())).collect();
        crate::code_rule_dsl::logic::answers::gate(&super::body::Placed::whole(local_version), &answers).map_err(Error::Plan)?
    } else {
        local_version
    };
    // A call is answered in the cross part's cone (`cone_of`), never in a file's run: the file-local part does not
    // answer a callable's requests, nor read their answers as produced (the spike, `calls`).
    let local_version = if callees.is_empty() {
        local_version
    } else {
        let kept: BTreeMap<String, Vec<String>> = ProgramFields::answers(&*local_version).into_iter().filter(|(req, _)| !req.ends_with(preparation::callable::REQUEST)).collect();
        let mut b = crate::code_rule_dsl::logic::program_image::Builder::on(&local_version);
        b.fields().set_answers(&kept);
        b.finish_overlay().map_err(Error::Plan)?
    };
    // An asked phase's held relations are stored, never recomputed in their readers (`no_inline`, decision 0099): an
    // entry holds their rows (decision 0705). Inlined (tsx_names' `exported_decl` over a 560-file sample, by the
    // estimates), a chunk made no rows of them, and no entry of its files was kept: every round built every file.
    let local_version = if asked_held_rels.is_empty() {
        local_version
    } else {
        let mut b = crate::code_rule_dsl::logic::program_image::Builder::on(&local_version);
        let words: Vec<(&str, &str)> = asked_held_rels.iter().map(|r| (r.as_str(), "no_inline")).collect();
        b.fields().add_qualifiers(&words);
        b.finish_overlay().map_err(Error::Plan)?
    };
    let (mut local, mut cross) = (part_of(local_version), part_of(cross_version));
    // The program's file-local part stops at the relations it takes, now its inputs, read from the stage's entries
    // (decision 0734): each file's, for its content now, found with the program's own lookups before the first wave
    // (decision 0104: no SQL inside them; `look_up`), its rows of those relations alone decoded.
    // Each share's entries apart (`taken_from`'s order): a file each share left no entry for is refused (below).
    let shared_entries: Vec<parking_lot::Mutex<HashMap<i64, BTreeMap<String, (usize, Vector<i64>)>>>> = taken_from.iter().map(|_| Default::default()).collect();
    let shared_plans: Vec<Option<memo::Program>> = read_shared.iter().zip(&taken_from).map(|(sh, taken)| (!taken.is_empty()).then(|| sh.inner.lock().plan.clone().expect("taken only where the stage's run was memoised"))).collect();
    if !shared_taken.is_empty() {
        let wanted: BTreeSet<String> = split.exports.iter().cloned()
            .chain(local.version.outputs().map(|o| local.version.text(o).to_owned()))
            .chain(asked_held_rels.iter().cloned())
            .filter(|r| !shared_taken.contains(r))
            .collect();
        let kept: BTreeSet<String> = local.version.outputs().map(|o| local.version.text(o).to_owned()).filter(|o| shared_taken.contains(o)).collect();
        local = wanted_cone_keeping(&local, &wanted, &shared_taken, &kept);
    }
    // The run's constants made of earlier phases' exports (`v_enum(q, n) :- struct__base(q, _, b), …, n = count :
    // { struct__member(q, x, "") }`): one answer for the run, so derived once, before the chunks, by the same engine
    // over the bound exports, and bound beside them (`run_constants`). The split derives a constant in both parts
    // (`file_local::FileLocal::constants`), which for one of the program's facts costs little; for one of a phase's
    // exports, every chunk read them all again: over the workspace, 116.6 M rows of `struct__member` for 36 k
    // answers, 183 s of a 966 s run. The memo's key is made before (`memo_program`): it holds the rules as written.
    // The split's (`Programs::constants`): empty only where no document is read, and then the file-local part has no
    // rules for it to filter.
    let constant = &split.constants;
    let of_phase = |r: &str| phased.contains_key(r);
    // Those whose rules read an export, or another such: to a fixpoint. An output stays where the split put it.
    let mut once: BTreeSet<String> = BTreeSet::new();
    {
        // Read from the file-local part's version: the split's, which `local` is.
        loop {
            let more: BTreeSet<String> = local_v
                .rules()
                .map(|r| (local_v.rel_name(r.head().rel()), r))
                .filter(|(h, _)| constant.contains(*h) && !once.contains(*h) && !head_outputs.iter().any(|x| x == h))
                .filter(|(_, r)| r.reads().any(|a| of_phase(local_v.rel_name(a.rel())) || once.contains(local_v.rel_name(a.rel()))))
                .map(|(h, _)| h.to_owned())
                .collect();
            if more.is_empty() {
                break;
            }
            once.extend(more);
        }
    }
    // The parts less the constants are the prepared split's, made once for each set of constants (`Prepared::parts`):
    // a later run shares them, and the trees their readers decode.
    let kept_parts = shared_parts.get().filter(|(of, _)| *of == once).map(|(_, p)| p.clone());
    let once_made = once.clone();
    let run_constants: Option<(lower::Lowered, Vec<String>)> = if let Some((l, c, constants)) = kept_parts {
        (local, cross) = (l, c);
        constants
    } else {
        // Their rules, and those of the constants they read.
        let mut cone = once.clone();
        loop {
            let more: BTreeSet<String> = local_v
                .rules()
                .filter(|r| cone.contains(local_v.rel_name(r.head().rel())))
                .flat_map(|r| r.reads().map(|a| local_v.rel_name(a.rel()).to_owned()))
                .filter(|rel| constant.contains(rel.as_str()) && !cone.contains(rel.as_str()))
                .collect();
            if more.is_empty() {
                break;
            }
            cone.extend(more);
        }
        (!once.is_empty()).then(|| -> Result<_> {
            // Each a part of its version, by the same relations (decision 0244): the constants' of the file-local part's,
            // its rules, gates and lattices those of `cone`; the parts', their rules less those of `once`.
            use crate::code_rule_dsl::logic::program_image::PartFields;
            let (in_cone, not_once, all) = (|rel: &str| cone.contains(rel), |rel: &str| !once.contains(rel), |_: &str| true);
            let outputs: Vec<String> = once.iter().cloned().collect();
            let v = &local_v;
            let inputs: Vec<String> = v.inputs().map(|a| v.text(a).to_owned()).collect();
            let made = v.part(in_cone, &inputs, &outputs, PartFields { natives: &all, lattice: &in_cone, gates: &in_cone }).map_err(Error::Plan)?;
            for part in [&mut local, &mut cross] {
                let v = part.version.clone();
                let mut inputs: Vec<String> = v.inputs().map(|a| v.text(a).to_owned()).collect();
                for rel in &once {
                    if !inputs.contains(rel) {
                        inputs.push(rel.clone());
                    }
                }
                let outputs: Vec<String> = v.outputs().map(|a| v.text(a).to_owned()).collect();
                let kept = v.part(not_once, &inputs, &outputs, PartFields { natives: &all, lattice: &all, gates: &all }).map_err(Error::Plan)?;
                part.version = kept;
            }
            crate::code_rule_dsl::logic::profile::decision("constants of the phases' exports", || {
                format!("{} relations derived once, before the chunks, and bound beside the exports: {}", once.len(), once.iter().cloned().collect::<Vec<_>>().join(", "))
            });
            Ok((part_of(made), once.into_iter().collect()))
        }).transpose()?
    };
    if shared_parts.get().is_none() {
        let _ = shared_parts.set((once_made, (local.clone(), cross.clone(), run_constants.clone())));
    }
    if crate::code_rule_dsl::logic::version_trace::on() {
        crate::code_rule_dsl::logic::version_trace::note("run.local", &shared_split.versions.local, &local.version);
        crate::code_rule_dsl::logic::version_trace::note("run.cross", &shared_split.versions.cross, &cross.version);
    }
    drop(section.take()); section = Some(crate::code_rule_dsl::logic::profile::span(|| "guests and the tree's projection".into()));
    crate::code_rule_dsl::logic::profile::decision("guests", || if parsing { "asked inside the file-local part's fixpoint (decision 0431 §8)".into() } else { "no rule asks for a guest".into() });
    crate::code_rule_dsl::logic::profile::decision("base relations", || format!("{:?} shape (decision 0046)", projection.shape));
    // A run that reads nothing of its documents builds none: every relation its outputs need, through any rule, is
    // derived, given as facts (an earlier phase's exports, the run's constants) or a native function. A main
    // program over phase exports alone (`defs(q, k) :- struct__def(q, k)`) built and projected every document
    // for nothing: a third of the documents' cost of struct and values run with such a program. Anything else that
    // might read them (T's facts, requests' loads, guests, text or AST patterns) keeps them.
    {
        // Read from the prepared program's version; its text and AST patterns from its source's fields (`head`), as
        // the run's projection reads them.
        let p = head;
        let not_of_documents = |rel: &str| pf.derives(rel) || pf.facts(rel).is_some() || pf.native(rel).is_some() || phased.contains_key(rel);
        let needed = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::logic::program_image::analyses::Needed>(&prepared_placed.v).map_err(Error::Plan)?;
        // The outputs by name too, as `analyses::needed` has its roots (one no relation names is still read).
        let needs: BTreeSet<&str> = needed.0.iter().map(|r| prepared_placed.v.rel_name(r)).chain(pf.outputs()).collect();
        let why: Option<String> = if t.is_some() {
            Some("T's facts".into())
        } else if loading.is_some() {
            Some("requests' loads".into())
        } else if parsing || reads_guests {
            Some("guests".into())
        } else if !p.rx_spans().map_err(Error::Plan)?.is_empty() || !p.ast_patterns().map_err(Error::Plan)?.is_empty() {
            Some("text or AST patterns".into())
        } else {
            needs.iter().find(|rel| !not_of_documents(rel)).map(|rel| format!("{rel} is read"))
        };
        let reads_documents = why.is_some();
        if let Some(why) = &why {
            crate::code_rule_dsl::logic::profile::decision("documents", || format!("built: {why}"));
        }
        if !reads_documents && !docs.is_empty() {
            crate::code_rule_dsl::logic::profile::decision("documents", || format!("none built: no rule reads a relation of the {} documents", docs.len()));
            // Still listed in what the run consulted, without a digest: the workspace's files are what they were
            // (a file added or gone runs it again), but no edit of one changes what it derives (`changes_of`).
            let dropped: BTreeSet<String> = docs.drain(..).map(|(_, p)| p).collect();
            for c in consulted.iter_mut().filter(|c| c.0 == "doc" && dropped.contains(&c.1)) {
                c.2.clear();
            }
        }
    }
    // T's corpus statistics, read once: each chunk plans with them and its sources' own, measured in memory, and the
    // cross-file part with them and the chunks' totals. Without T, every chunk measures its own (`Own`).
    drop(section.take()); section = Some(crate::code_rule_dsl::logic::profile::span(|| "statistics read or measured".into()));
    let t_stats = match &t {
        Some(t) => {
            atomized_statistics(t, db, store, &first, dialect)?;
            super::Stats::of_schema(db, &prepared_placed, "s")?
        }
        None => {
            // A document's nodes are `d << 32 | index`: the SQL strata's range reads compute its interval (no table).
            super::docs_by_shift(db);
            super::Stats::empty_of(&pf)
        }
    };
    let own = t.is_none();
    crate::code_rule_dsl::logic::profile::decision("statistics", || {
        if own { "the first chunk measures its sources' statistics; later chunks scale them by their size (a relation first seen later is measured then); the planner prices each chunk's plans from them".into() } else { "T's corpus statistics, read once, with the first chunk's sources' own, scaled to each chunk".into() }
    });
    if let Some(n) = std::env::var("RERAIL_SAMPLE_EVERY").ok().filter(|n| n != "1") {
        crate::code_rule_dsl::logic::profile::decision("sampling", || format!("every {n}th file only (RERAIL_SAMPLE_EVERY): findings are a sample's"));
    }
    let constants = Own::constants_of(&prepared_placed.v);
    let mut own_totals = Own::default();
    // Measured once per mix (`Own::measure` and `syntax::statistics` read every row, sorting every column): the
    // first chunk of a mix, with its nodes or rows, scaled to each later chunk of that mix. A chunk's mix is the file
    // types holding a tenth of its nodes or more (`chunk_mix`), so a chunk of TypeScript after chunks of Python is
    // measured again, and a stray file is not a new mix.
    let mut own_once: HashMap<String, (usize, Own)> = HashMap::new();
    // Each measure with its chunk's documents, a later chunk's scale where its source knows no count, and its scan's
    // cost (`Source::scan_cost`: a text test's strings a passing row, read off the same sample).
    let mut constants_measured = 0usize;
    let measured_once: HashMap<(String, String), Once<(usize, Vec<(String, i64, i64, i64, i64)>, f64)>> = HashMap::new();
    // `x` is the run's scratch (deleted at the start of the next): no journal and no syncs, since a run that stops
    // leaves nothing to recover. The browser build keeps it in memory, where its in-memory filesystem is anyway, so
    // its pages skip the filesystem's calls; so are the temp tables the strata make.
    // Attached, with the pragmas below, when SQL first runs on the connection (`vtab::setup_now`): a run whose
    // strata are all native runs none of it.
    #[cfg(target_family = "wasm")]
    let attach_x = "ATTACH ':memory:' AS x;".to_owned();
    #[cfg(not(target_family = "wasm"))]
    let attach_x = format!("ATTACH '{}' AS x;", cross_path.to_string_lossy().replace('\'', "''"));
    // `x` is this run's: tables an earlier run over the same store read (`table_source`, cached by the store's path
    // and the table's name) are another run's rows. Without this a second run read the first's cross-file tables:
    // a cone's loaded documents, there at the first run's end, counted as the workspace's.
    crate::code_rule_dsl::logic::native::forget_inputs(db);
    crate::code_rule_dsl::facts::vtab::defer_setup_undone(db, &format!("{attach_x} PRAGMA x.journal_mode = OFF; PRAGMA x.synchronous = OFF; PRAGMA temp_store = MEMORY;"), "DETACH x;");
    // Each base relation the cross-file part reads is kept in memory, across the chunks, as the columns its rules
    // name (and those decoding a finding's location reads); the others are never read. (Was: written to `x` and
    // read back, 0.75 s on Python.)
    // The run's cross-file part as a version: what the run reads of it below.
    let cross_run = cross.version.clone();
    // The run's cross part as a version: what the run reads of it, not its tree (t36 item 7).
    let run_placed = super::body::Placed::whole(Arc::clone(&cross_run));
    let run_f = run_placed.fields()?;
    let mut stored: Vec<(String, Vec<String>)> = Vec::new();
    // The repository inputs (`facts::repository`) the program reads: made once, bound once beside every chunk's.
    drop(section.take()); section = Some(crate::code_rule_dsl::logic::profile::span(|| "the repository's relations".into()));
    let repository: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, Vec<(String, i64, i64, i64, i64)>)> = {
        let files: Vec<String> = docs.iter().map(|(_, p)| p.clone()).collect();
        let reads = |r: &str| read.contains(r) && head_inputs.iter().any(|i| i == r);
        // Through the observer: a configuration file whose stat is kept is not read (decision 0665, kept settings).
        observe(|o| crate::code_rule_dsl::facts::repository::relations(store, root, &files, &crate::code_rule_dsl::facts::repository::with_declared(&head_settings, options), &reads, o))
            .map_err(|e| Error::Plan(e.to_string()))?
            .into_iter()
            .filter(|(name, _)| reads(name))
            .map(|(name, r)| {
                let source: Arc<dyn crate::code_rule_dsl::facts::vtab::Source> = Arc::new(r);
                let measured = syntax::statistics(source.as_ref());
                (name.to_owned(), source, measured)
            })
            .collect()
    };
    drop(section.take()); section = Some(crate::code_rule_dsl::logic::profile::span(|| "the phases' exports".into()));
    // The phases' exports the program reads, as relations of atoms (`add_phased`).
    let repository = {
        let mut repository = repository;
        let phased_read: Vec<(&String, Vec<(String, String)>)> = phased
            .keys()
            .filter(|rel| read.contains(*rel))
            .map(|rel| (rel, head.columns_of(rel).expect("a phase's export the program declares")))
            .collect();
        let build_phased = |(rel, types): (&String, Vec<(String, String)>)| -> Result<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, Vec<(String, i64, i64, i64, i64)>)> {
            let width = types.len();
            let rows = &phased[rel];
            let source = atoms_source(store, &types, rows.iter())?;
            let mut flat: Vector<i64> = Vector::with_capacity(source.len() * width);
            for r in 0..source.len() {
                for c in 0..width {
                    flat.push(source.value(r, c));
                }
            }
            let mut counts = crate::code_rule_dsl::logic::plan::statkeep::RelStats::new(source.columns());
            counts.delta(&flat, &[], width);
            let measured = counts.statistics(&|_| true);
            Ok((rel.clone(), source, measured))
        };
        let total_phased_rows: usize = phased_read.iter().map(|(rel, _)| phased[*rel].len()).sum();
        let built: Vec<_> = if phased_read.len() >= 2 && total_phased_rows >= 4096 {
            use rayon::prelude::*;
            crate::code_rule_dsl::logic::profile::on_cores(|| phased_read.into_par_iter().carried().map(build_phased).collect::<Result<Vec<_>>>())?
        } else {
            phased_read.into_iter().map(build_phased).collect::<Result<Vec<_>>>()?
        };
        repository.extend(built);
        // An input nothing gives rows (decision 0710): not core's, no registered reader's (`facts::repository`), no
        // phase's export, no fact or `.input` setting. Bound empty, a rule reading it would read nothing where its
        // producer is missing, so the run stops and names it. An `extensible` relation nothing states is stated empty
        // (`extensible_stated`): an extension with no members, not a missing producer.
        let unproduced: Vec<&str> = split
            .base
            .iter()
            .filter(|rel| {
                !repository.iter().any(|(r, _, _)| r == *rel)
                    && projection.columns(rel).is_none()
                    && head.find(rel).and_then(|a| head.facts(a)).is_none()
                    && head.columns_of(rel).is_some()
                    && !w_references::RELATIONS.contains(&rel.as_str())
                    && !crate::code_rule_dsl::logic::rr::WORLD.iter().any(|(r, _)| *r == rel.as_str())
                    && !git::INPUTS.contains(&rel.as_str())
                    && !analysis_history::is_input(rel)
            })
            .map(String::as_str)
            .collect();
        if !unproduced.is_empty() {
            return Err(Error::Plan(format!(
                "{}: read as an input, and nothing gives it rows: no core relation, no registered reader's (a language's adapter registers its project files' readers at load), no phase's export, no fact and no `.input` setting (decision 0710)",
                unproduced.join(", ")
            )));
        }
        // W's reference graph's relations (`w_references`) are bound empty here for what plans before the documents are
        // built, and replaced in the cross-file part once they are (below). A file-local input nothing gives is bound
        // empty once in the run's database (`local_own`).
        let local_own: Vec<String> = local_f
            .inputs()
            .filter(|rel| !crate::code_rule_dsl::typing::file_local::CHUNK_VALUES.contains(rel) && !crate::code_rule_dsl::logic::rr::WORLD.iter().any(|(r, _)| r == rel))
            .map(str::to_owned)
            .collect();
        let mut unbound: Vec<&String> = split.base.iter().chain(&local_own).filter(|rel| !repository.iter().any(|(r, _, _)| r == *rel)).collect();
        unbound.sort();
        unbound.dedup();
        for rel in unbound {
            let own = projection.columns(rel).is_none() && head.find(rel).and_then(|a| head.facts(a)).is_none();
            let Some(cols) = head.columns_of(rel).filter(|_| own) else { continue };
            // Its columns by position (`c0`, …), as a phase's export's (`atoms_source`): the cross part reads a
            // relation core does not shape by position.
            let names: Vec<String> = (0..cols.len()).map(|c| format!("c{c}")).collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            let source: Arc<dyn crate::code_rule_dsl::facts::vtab::Source> = Arc::new(crate::code_rule_dsl::facts::vtab::Relation::new(&names, rerail_blocks::order::Order::on(0, &[])));
            let measured = syntax::statistics(source.as_ref());
            repository.push((rel.clone(), source, measured));
        }
        repository
    };
    // The project's settings (decision 0665): a file's entry is kept under the settings rows its relations can read,
    // its own (its package's, its tsconfig's) or every file's (`memo::settings_scopes`), so an edit of a package's
    // `package.json` misses the files under it alone, and a source file's edit none. A file's ids are made once per
    // digest of its own settings. The phases' exports read as settings (`tsx_names`'s) are bound by now, below.
    let settings_scopes = memo::settings_scopes(&local_placed, &memo_ids.keys().cloned().collect());
    // A declared export a placed probe reads is keyed by the probe's rows (`memo::StageDigests`), not again here.
    let probed = stage_digests.probed();
    crate::code_rule_dsl::logic::profile::decision("per-file memo: the relations an entry holds, and their settings", || {
        memo_ids.keys().map(|r| format!("{r}{}", settings_scopes.get(r).map_or(String::new(), |s| format!(" ({s:?})")))).collect::<Vec<_>>().join(", ")
    });
    let settings = {
        use crate::code_rule_dsl::logic::plan::phased::{Keyed, declared_key};
        use crate::code_rule_dsl::typing::file_local::{Setting, setting_of};
        let bound: Vec<(&str, Option<Keyed>, &dyn crate::code_rule_dsl::facts::vtab::Source)> = repository
            .iter()
            .filter(|(name, ..)| !probed.contains(name.as_str()))
            .filter_map(|(name, source, _)| {
                let keyed = declared_key(name).or_else(|| {
                    setting_of(head, name).map(|s| match s {
                        Setting::Whole => Keyed::Whole,
                        Setting::Keyed => Keyed::ByKey(None),
                        Setting::ByPath(c) => Keyed::ByPath(c),
                    })
                })?;
                Some((name.as_str(), Some(keyed), source.as_ref()))
            })
            .collect();
        memo::SettingsDigests::of_keyed(&bound)
    };
    let all_ids = Arc::new(memo_ids.clone());
    let by_settings: parking_lot::Mutex<HashMap<[u8; 32], Arc<BTreeMap<String, [u8; 32]>>>> = Default::default();
    let ids_of_atom = |atom: i64| -> Arc<BTreeMap<String, [u8; 32]>> {
        if settings_scopes.is_empty() {
            return Arc::clone(&all_ids);
        }
        let own = settings.digest(memo::SettingsScope::OwnFile, atom);
        Arc::clone(by_settings.lock().entry(own).or_insert_with(|| Arc::new(settings.identities(&memo_ids, &settings_scopes, atom))))
    };
    // A file's ids: `memo_ids`, each relation reading the settings under those it reads of them.
    let ids_of = |path: &str| -> Arc<BTreeMap<String, [u8; 32]>> {
        if settings_scopes.is_empty() {
            return Arc::clone(&all_ids);
        }
        // A path the store cannot name holds no settings rows: its own are none.
        let atom = store.intern_atoms(&[path]).ok().and_then(|a| a.first().map(|&a| i64::from(a))).unwrap_or(i64::MIN);
        ids_of_atom(atom)
    };
    // A file's ids under the rows of the stages its entry's probes read (decision 0709).
    let ids_for = |path: &str, entry: &memo::Entry| -> Arc<BTreeMap<String, [u8; 32]>> {
        let ids = ids_of(path);
        if stage_digests.is_empty() { ids } else { Arc::new(stage_digests.identities(&ids, entry)) }
    };
    drop(section.take()); section = Some(crate::code_rule_dsl::logic::profile::span(|| "the base relations' columns".into()));
    // The cross part's reads of each relation, found in one pass: by column, whether any read names it (a term not a
    // wildcard). A scan of every rule's reads for each column of each base relation was most of this section.
    let mut named_by: HashMap<&str, Vec<bool>> = HashMap::new();
    for a in cross_run.rules().flat_map(|r| r.reads()) {
        let named = named_by.entry(cross_run.rel_name(a.rel())).or_default();
        for (i, t) in a.args().enumerate() {
            if named.len() <= i {
                named.resize(i + 1, false);
            }
            named[i] |= !matches!(t, crate::code_rule_dsl::logic::program_image::TermRef::Wild);
        }
    }
    for rel in split.base.iter().filter(|rel| !repository.iter().any(|(r, _, _)| r == *rel)) {
        let cols = projection.columns(rel).ok_or_else(|| Error::Plan(format!("no columns for {rel}")))?;
        let read = named_by.get(rel.as_str());
        let mut named: Vec<&str> = cols
            .iter()
            .enumerate()
            .filter(|(i, _)| read.is_some_and(|r| r.get(*i).copied().unwrap_or(false)))
            .map(|(_, c)| *c)
            .collect();
        // A relation read with every column a wildcard (`text(_, _)` in a negated conjunction) is read for whether it
        // has rows: its first column is held, so the cross-file part reads every chunk's rows and measures them (not
        // the last chunk's binding, or none where the files came from the per-file memo).
        // The long-text nodes' binding holds the batch a cross-file rule's node read (`syntax::NODE_READS`) reads
        // through: no atom names it, and the split lists it only for such a read (`file_local::crossing`).
        if named.is_empty() && (read.is_some() || rel == crate::code_rule_dsl::facts::vtab::syntax::LONG_TEXT_NODES) {
            named.push(cols[0]);
        }
        if named.is_empty() {
            continue;
        }
        stored.push((rel.clone(), named.iter().map(|c| (*c).to_owned()).collect()));
    }
    // Decision 0727: the cross part reads no base relation. A document's own facts (`doc`, `kind`, `text`, ...) are
    // read in its file's rules, and what crosses is derived from them there; the corpus batch is never the cross
    // part's input. Refused whatever made the read: a rule as written, or a pass of the split's.
    if !stored.is_empty() {
        // The long-text nodes' binding is listed for a node read (`@rr_node_text(n)`, `syntax::NODE_READS`), which no
        // atom names: such a rule is shown by its call.
        let node_read = stored.iter().any(|(s, _)| s == crate::code_rule_dsl::facts::vtab::syntax::LONG_TEXT_NODES);
        let reading: Vec<String> = cross_run
            .rules()
            .filter(|r| {
                r.body().any(|l| match l.view() {
                    crate::code_rule_dsl::logic::program_image::Lit::Atom(a) | crate::code_rule_dsl::logic::program_image::Lit::Agg { atom: a, .. } => stored.iter().any(|(s, _)| s == cross_run.rel_name(a.rel())),
                    _ => false,
                }) || (node_read && crate::code_rule_dsl::typing::file_local::reads_a_node(&cross_run, *r))
            })
            .map(|r| {
                // Why the split put the rule's relation in the cross part, as it records (`RERAIL_SPLIT_DUMP`'s causes).
                let head = cross_run.rel_name(r.head().rel());
                let chain: String = crate::code_rule_dsl::typing::file_local::crossing_chain(head, &split.causes).iter().skip(1).map(|l| format!("\n      cross-file because {l}")).collect();
                match split.causes.get(head) {
                    Some(why) => format!("  {}   ({head}: {why}){chain}", cross_run.show_rule(r)),
                    None => format!("  {}", cross_run.show_rule(r)),
                }
            })
            .chain(
                // A node read the split saw in the program's own form, before the passes the cross part's rules went
                // through (as `file_local::crossing` lists the binding).
                split
                    .program
                    .rules()
                    .filter(|r| node_read && !split.file_local.contains(split.program.rel_name(r.head().rel())) && crate::code_rule_dsl::typing::file_local::reads_a_node(&split.program, *r))
                    .map(|r| format!("  {}   (a node read, in the program's own form)", split.program.show_rule(r))),
            )
            .collect();
        return Err(Error::Plan(format!(
            "the cross-file part reads the base relation(s) {} (decision 0727). Read a document's facts in its file's own rules and \
             hand on what they derive (a relation of module names, or of document keys): `mod_doc(d, m) :- doc(d, _, m).`, then \
             `dep(a, b) :- dep_from(a, m), mod_doc(b, m).`. The cross-file rules reading them:\n{}",
            stored.iter().map(|(r, _)| format!("`{r}`")).collect::<Vec<_>>().join(", "),
            reading.join("\n")
        )));
    }
    // No measure's key (decision 0364 R6's `ast_depth`, `node_order`) is bound in the cross part: it holds no node
    // (decision 0727), so no component of it is ordered by one.
    // Decide after projection planning: the split's base list can still contain unused inputs.
    // This changes the local frame's identity, not the cross-file program's semantic identity.
    drop(section.take()); section = Some(crate::code_rule_dsl::logic::profile::span(|| "the memo's program and digests".into()));
    let memo_tree_stats = !stored.is_empty() || cross_run.rules().flat_map(|r| r.body())
        .any(|l| matches!(l.view(), crate::code_rule_dsl::logic::program_image::Lit::Nearest { .. }));
    let memo_rules = memo_program;
    // The whole file-local program's key: of what is kept of every file together (the kept statistics, the tree
    // counts, a session's inputs), which an edit of any rule changes. Under the plan the entries are kept under
    // (`plan_digest`: the engine build, the grammar, the node ids' scheme), as what it keeps counts those entries:
    // another build's keeper counted entries this build's plan does not hold, so it could not count a file out
    // (Q71), and its counts are of rows this build may make otherwise.
    let unpackaged_folders: BTreeSet<&str> = if reads_unpackaged {
        unpackaged.iter().map(|p| p.rsplit_once('/').map_or("", |(dir, _)| dir)).collect()
    } else {
        BTreeSet::new()
    };
    let memo_whole = memo::plan_digest(&memo::with_unpackaged(memo::with_modules(memo::with_tree_demand(memo_program, memo_tree_stats), &renamed_modules), &unpackaged_folders));
    // The documents' table's tag (`retain::table_tag`): the memo plan's and, when entries are kept under settings, theirs.
    let table_tag = retain::table_tag(&memo_whole, (!settings_scopes.is_empty()).then(|| settings.all()));
    // The frames' space: the plan without the program (decision 0225 §2), so an entry made before a rule's edit is
    // read for the relations the edit did not reach (`memo_ids`).
    let memo_program = memo::with_unpackaged(memo::with_modules(memo::with_tree_demand(memo_space, memo_tree_stats), &renamed_modules), &unpackaged_folders);
    // The memo plan's parts: a plan that differs between two runs of the same tree misses every entry.
    if std::env::var_os("RERAIL_STATS_KEEP_TRACE").is_some() {
        let hex = |d: &[u8; 32]| rerail_prof::code_rule_dsl::prof::lower_hex(&d[..4]);
        eprintln!(
            "rerail: memo plan {} of {}: rules {} (local {}, {} phased relations read), tree demand {memo_tree_stats}, {} modules renamed",
            hex(&memo::plan_digest(&memo_program)), run_label(given), hex(&memo_rules), hex(&memo_local), phased.len(), renamed_modules.len()
        );
    }
    // Its entries' symbol columns, for a store this process forks from (decision 0170): carried with its key.
    // (`lowered.domains`: of the program as prepared, after its rewrites.)
    let memo_plan = memo::Program::new(memo_program, &lowered.domains);
    // The stage's memo program, for the program's run to read its entries by (decision 0734).
    if let Some(sh) = &stage_shared {
        let mut inner = sh.inner.lock();
        if memoised {
            inner.plan = Some(memo_plan.clone());
        } else {
            inner.why.insert(format!("the stage's run is not memoised (memo {}, unlocated {:?}, reads declared_ret {reads_declared})", memo.is_some(), unlocated));
        }
    }
    // No hold on the run's plans or the sources it reads (decision 0306 step 4): its collection lease (`reading`) keeps
    // every collector off the store until its record, with the manifest naming them, is applied.
    // The exports the chunks hand on, each row once, held in memory for the cross-file part to read in place
    // (`exports`). Was: a table of `x` per export, filled by SQL and read back.
    let exports = std::cell::RefCell::new(exports::Exports::default());
    drop(section.take());
    phase("prepare", statements.count());
    statements.enter("parse");
    let mut psec = Some(crate::code_rule_dsl::logic::profile::span(|| "the parse, before its waves: the modules and the cross inputs".into()));
    let modules = Modules::default();
    // Every input the cross-file part reads, as bound: a session keeps their digests (decision 0077).
    let mut cross_inputs: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)> = Vec::new();
    for (rel, source, _) in &repository {
        modules.bind(db, rel, Arc::clone(source))?;
        cross_inputs.push((rel.clone(), Arc::clone(source)));
    }
    // The run's constants of the phases' exports (`run_constants`): derived over the bound exports, copied out of the
    // engine, measured and bound as they are.
    // The atoms' lease, held to the run's end: on a new store, a string not in memory is new (decision 0104). Taken
    // before the run's first engine run (the constants below), so no engine run's end flushes the symbols it made: the
    // store's writer writes them behind the run. Taken after, a phase that ran past `DUE_AFTER` (a loaded machine) had
    // the constants' run write its symbols ahead of the waves, which the strict mode refuses.
    let complete = {
        let _s = crate::code_rule_dsl::logic::profile::span(|| "the atoms' lease (decision 0104)".into());
        store.atoms_handle().ready_for_run().map_err(|e| Error::Plan(e.to_string()))?
    };
    let mapped = { let _s = crate::code_rule_dsl::logic::profile::span(|| "the atoms, forked for the run".into()); store.atoms_handle().forked() };
    crate::code_rule_dsl::logic::profile::decision("atoms before the first wave (decision 0104)", || match (complete, mapped) {
        (true, false) => "the store's atom blocks mapped to their committed end (decision 0401): lookups probe them where they lie".into(),
        (true, true) => "forked from the store's (decision 0170): the atoms the run's stored rows name are found in its mapped blocks as they are read".into(),
        (false, _) => "inside another run's waves: the blocks mapped as they were".into(),
    });
    let mut repository = repository;
    drop(psec.take()); psec = Some(crate::code_rule_dsl::logic::profile::span(|| "the parse, before its waves: the run's constants".into()));
    if let Some((consts, rels)) = &run_constants {
        let _span = crate::code_rule_dsl::logic::profile::span(|| "derive the constants of the phases' exports".into());
        let mut stats = t_stats.clone();
        for (rel, _, measured) in &repository {
            stats.measured(rel, measured.iter().map(|(c, rows, ndv, sq, sqd)| (c.clone(), [*rows, *ndv, *sq, *sqd])), []);
        }
        let got = texts_run(consts, db, stats, rels.iter().cloned().collect(), modes, &vocabulary)?;
        for rel in rels {
            let width = pf.width(rel);
            let names: Vec<String> = (0..width).map(|c| format!("c{c}")).collect();
            // Kept in the engine, or written to its table (a stratum the native engine declined): `held_rows`.
            let rows = held_rows(db, &got, rel, width)?;
            let values: Vec<Option<Vector<i64>>> = (0..width).map(|c| Some(rows.iter().map(|r| r[c]).collect())).collect();
            let source = crate::code_rule_dsl::logic::native::component::columns_source(names, values, rerail_blocks::order::Order::on(0, &[]));
            let measured = syntax::statistics(source.as_ref());
            modules.bind(db, rel, Arc::clone(&source))?;
            cross_inputs.push((rel.clone(), Arc::clone(&source)));
            repository.push((rel.clone(), source, measured));
        }
        crate::code_rule_dsl::logic::native::component::release(db, rels);
    }
    let repository = repository;
    // The phases' exports, measured with no constant counted: a constant missing from the memo is unknown, not absent
    // (`Stats::estimated`). Read as counted, every constant read was absent, one row: a stage's export the program reads
    // (`staged_…__pt_pv($o, "fn", _)`, 60 rows a value) led a recheck of `pt_vopen` once per candidate, 962 work where
    // the bound read first did 12 (decision 0747).
    let repository_stats = |stats: &mut super::Stats| {
        for (rel, _, measured) in &repository {
            stats.measured(rel, measured.iter().map(|(c, rows, ndv, sq, sqd)| (c.clone(), [*rows, *ndv, *sq, *sqd])), []);
        }
        stats.estimated = stats.estimated.with(repository.iter().map(|(rel, _, _)| rel.as_str()).filter(|rel| !stats.estimated.contains(rel)));
    };
    let mut base_rows: BTreeMap<String, (Vec<String>, Vec<Option<Vector<i64>>>)> = BTreeMap::new();
    // Decision 0458: the documents the cross part reads its base relations off, where it reads any: the evaluated
    // chunks' (`Evaluated::documents`, their guests' with them), and the memo hits', each made from its stored tape
    // once the chunks are done (`CorpusHit`).
    let mut corpus_docs: Vec<syntax::Document> = Vec::new();
    // Their projections as the chunks made them, which the corpus batch shares (decision 0683): none made twice.
    let mut corpus_projections: Vec<syntax::made::Projections> = Vec::new();
    // The chunks' counts of the base relations the cross part reads (decision 0458's statistics), merged as filed.
    let mut chunk_counts = ChunkCounts::default();
    let mut corpus_hits: Vec<CorpusHit> = Vec::new();
    // The base rows as sources, once made (`columns_source`): measured and bound as one, so they keep their statistics.
    let mut base_sources: BTreeMap<String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> = BTreeMap::new();
    // Their digests (`base_digest`), which the cross part's cut compares.
    let mut input_digests: HashMap<String, u64> = HashMap::new();
    // The values the program tests, of any relation and column: per value, the totals count only those (and every
    // value of a column of few, `ValTotals`).
    let tested_values: rustc_hash::FxHashSet<i64> = { let _s = crate::code_rule_dsl::logic::profile::span(|| "the constants tested".into()); own::tested_constants(&prepared_placed.v).0.values().flatten().map(|&(_, v)| v).collect() };
    let mut totals = Totals::new(&tested_values);
    // The documents a chunk's base counts are of (`Evaluated::base_counts`), claimed as counted: a guest made in two
    // chunks is the same text parsed alike, its rows counted once, by the chunk that claims it first.
    let counted_docs_claimed = parking_lot::Mutex::new(rustc_hash::FxHashSet::<i64>::default());
    let (mut nodes, mut native, mut chunks) = (0, BTreeSet::new(), 0);
    // The constants' fold ran first, over no documents: what it solved natively is this run's too.
    native.extend((0..constants_native.get()).map(|i| format!("constants:{i}")));
    let (mut memo_hits, mut memo_unattributed) = (0usize, 0usize);
    // Why a chunk's rows were not memoised: the relation, and what its row named.
    let mut memo_why: BTreeSet<String> = BTreeSet::new();
    // Each output's parts, as the runs handed them (decision 0239): rows, shared, never copied or printed.
    let mut outputs: BTreeMap<String, Vec<Arc<output::Rows>>> = BTreeMap::new();
    let mut node_columns: BTreeMap<String, Vector<usize>> = BTreeMap::new();
    let gather = |got: Outcome, outputs: &mut BTreeMap<String, Vec<Arc<output::Rows>>>, node_columns: &mut BTreeMap<String, Vector<usize>>, keep: &dyn Fn(&str) -> bool| {
        let _gather = crate::code_rule_dsl::logic::profile::span(|| "gather outputs".into());
        for (rel, rows) in got.outputs {
            if keep(&rel) {
                outputs.entry(rel.clone()).or_default().push(rows);
                node_columns.insert(rel.clone(), got.nodes[&rel].clone());
            }
        }
        got.native
    };
    // Chunk k+1 is built (read, parsed, `nearest` bound) by the chunk builder's jobs while chunk k's file-local part
    // runs (E12, list step 24): at most one chunk waits built, so memory is two chunks'. The builder's jobs' CPU is
    // measured on their threads and reported as `parse` and `batch`; the main thread's own as the other phases.
    // A chunk: its nodes and sources (none when it is only memo hits), its documents (key, path, source, nodes) and
    // the memo hits read since the last chunk.
    type Chunk = (usize, (Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)>, Option<syntax::Grower>), Vec<(i64, String, Option<memo::Content>, u64, usize, Option<[u8; 32]>)>, Vec<(String, memo::Entry, Option<memo::Content>, Option<Arc<str>>)>, Vec<syntax::Document>);
    // What each side of the channel is doing, for the other's waits (`profile::wait`).
    let (worker_doing, main_doing) = (crate::code_rule_dsl::logic::profile::Activity::default(), crate::code_rule_dsl::logic::profile::Activity::default());
    worker_doing.set("parse");
    main_doing.set("setup");
    let (mut parse_cpu, mut batch_cpu) = ((0.0, 0.0), (0.0, 0.0));
    // A run over the persistent store records which sources it read, its manifest (decision 0053).
    let recording = matches!(memo, Some(memo::Memo::Stored(_)));
    let canonical_root = crate::git_workspace::snapshot::canonicalize(root).unwrap_or_else(|_| root.to_path_buf()).to_string_lossy().into_owned();
    // A corpus file's content is the observer's answer for its path (t33 K2): its digest, unread while the journal or
    // its stat says it is as recorded, found in the memo by that digest. The corpus kept no stat index of its own.
    let observing = recording && !crate::git_workspace::snapshot::contains(root);
    // The heap's part of the run's count (decision 0435 §3), which the profile reports and the chunks' room starts from.
    rerail_accel::budget::set_heap_reader(crate::code_rule_dsl::logic::profile::memory::heap_live);
    // The most it has been, sampled, is the profile's alone (`keep_most`).
    if crate::code_rule_dsl::logic::profile::on() {
        rerail_accel::budget::keep_most();
    }
    // The documents the builder reads, in batches, each ended by `None` on the chunks' channel: the corpus's, then
    // each load's (decision 0065 §2a). A run that loads nothing closes the channel after the corpus's, so the
    // builder ends without waiting (as it must without threads).
    let (docs_out, docs_in) = std::sync::mpsc::channel::<Vec<(i64, String, Option<Arc<str>>)>>();
    docs_out.send(docs.iter().map(|(d, p)| (*d, p.clone(), given_modules.get(p).cloned())).collect()).map_err(|_| Error::Plan("the chunk builder's channel".to_owned()))?;
    let mut docs_out = loading.is_some().then_some(docs_out);
    // What loading made: each loaded document (key, path), and the rows the rest of the cross-file part reads of the
    // cone and of the answers.
    let mut loaded_docs: Vec<(i64, String)> = Vec::new();
    let mut cone_inputs: BTreeMap<String, String> = BTreeMap::new();
    let no_loads = options.get("phase_no_loads").and_then(serde_json::Value::as_bool) == Some(true);
    // The cone's relations the rest of the cross-file part reads, each where it lies (decision 0353), and the answers.
    let mut loading_rows: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)> = Vec::new();
    let mut cone_kept: Option<(usize, usize)> = None;
    let mut cone_rounds = 0;
    let mut language_asked: Vec<(String, String)> = Vec::new();
    #[cfg(target_family = "wasm")]
    if docs_out.is_some() {
        return Err(Error::Plan("requests answered inside the fixpoint need threads (decision 0065 §2a)".to_owned()));
    }
    // A session's base relations' statistics, kept by file across its runs (decision 0096 §3): each with every column
    // `input_columns` names. `RERAIL_STATS_KEEP=off` measures them as before.
    // Without a session, the tape cache's memo keeps them: read from the blob the last run of this plan wrote.
    // Kept with no base relation too (decision 0727: the cross part reads none): the keeper's counted files are what
    // the kept route knows an unchanged file by, a hit then read for its outputs alone (decision 0117 step 1).
    let keeping = memoised && memo_reads && std::env::var("RERAIL_STATS_KEEP").map_or(true, |v| v != "off");
    // The space's last program (`memo::last_program`) is this run's already: "none" is marked only before the run's
    // first entry is written, and the program again at its end only then. A run that writes no entry writes neither
    // (decision 0250; the run after a cold one wrote both).
    // Read once, before the first wave (decision 0104), with the kept statistics.
    let last_before = match memo {
        Some(memo::Memo::Stored(store)) if memoised => memo::last_program(store, &memo_program),
        _ => None,
    };
    let last_unmarked = std::cell::Cell::new(last_before == Some(memo_whole));
    drop(psec.take()); psec = Some(crate::code_rule_dsl::logic::profile::span(|| "the parse, before its waves: the keeper".into()));
    let mut keeper: Option<keptstats::Keeper> = match memo {
        _ if !keeping => None,
        // Kept under the whole program, and valid while it is the last whose entries the memo's space holds: another
        // program's run since rewrote them (decision 0225 §2).
        Some(memo::Memo::Stored(store)) => {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "read the kept statistics".into());
            let last = last_before;
            // Unknown until this run ends: a run that stops before leaves the next one counting every file in.
            if !last_unmarked.get() {
                memo::set_last_program(store, &memo_program, None);
            }
            // The last program's, whichever it was: a relation a rule's edit reached since is counted again from
            // scratch, the others are as counted (`Keeper::begin`, by identity; decision 0225 §2).
            // Its constants are the store's atoms: this process's, mapped as read (decision 0170), in one call.
            let atoms = store.atoms_handle();
            let to_local: keptstats::ToLocal = std::sync::Arc::new(move |v: &mut [i64]| if atoms.holds_by_reading() { atoms.to_local(crate::content_store::StoreIds::as_stored(v)).map(drop) } else { Ok(()) });
            let mut k = last.and_then(|w| keptstats::Keeper::of_kept(&store.kept_space(&keptstats::space()).ok()??, &w, to_local)).unwrap_or_default();
            // The contents its last run had not stored yet, by their sources now.
            k.resolve(|digests| store.sources_by_hashes(&digests.iter().map(|d| crate::content_store::HashKey::from_sha256_digest(*d)).collect::<Vec<_>>()).unwrap_or_else(|_| vec![None; digests.len()]));
            Some(k)
        }
        _ => None,
    };
    if let Some(k) = keeper.as_mut() {
        // By the key their rows have in a memo entry: an export's own name. (A base relation's statistics are kept by
        // its documents' digest, decision 0458: no entry holds its rows.)
        let rels: Vec<(String, Vec<String>)> = split.exports.iter().map(|rel| (rel.clone(), (0..pf.width(rel)).map(|c| format!("c{c}")).collect())).collect();
        // An export's rows' document: its first node column's, as the chunks' totals read it (`Totals::add_rows`).
        let doc_at = split.exports.iter().map(|rel| (rel.clone(), pf.types(rel).iter().position(|t| *t == "node"))).collect();
        k.begin(&rels, &memo_ids, doc_at);
    }
    // Decision 0117 step 1: a run keeps its cross-file part's inputs in the store's frames, so an
    // unchanged file's export and base rows are there already. Its memo hit reads only its entry's outputs (nodes,
    // tree counts and lines), and its rows come from the kept inputs after the waves. Not for a run that answers
    // requests as it goes (its cone reads the chunks' rows before the waves end). `RERAIL_KEPT_INPUTS=off` decodes
    // every hit whole, as before.
    if std::env::var_os("RERAIL_STATS_KEEP_TRACE").is_some() {
        eprintln!(
            "rerail: kept route: durable {}, memoised {memoised}, loading {}, keeper {}",
            durable.is_some(), loading.is_some(), keeper.is_some()
        );
    }
    // A run that answers requests in its waves takes it too (`RERAIL_KEPT_LOADING=off`: not): its cone reads each
    // export's kept rows beside this run's from before the first wave (`Exports::set_base`), as the waves' end patches
    // them.
    let kept_loading = loading.is_some() && std::env::var("RERAIL_KEPT_LOADING").map_or(true, |v| v != "off");
    let kept_route = durable.is_some()
        && memoised
        && (loading.is_none() || kept_loading)
        && keeper.is_some()
        && crate::code_rule_dsl::logic::profile::var("RERAIL_CROSS_K4").map_or(true, |v| v != "off")
        && std::env::var("RERAIL_KEPT_INPUTS").map_or(true, |v| v != "off");
    if std::env::var_os("RERAIL_STATS_KEEP_TRACE").is_some() && !kept_route {
        eprintln!("rerail: no kept route: durable {}, memoised {memoised}, loading {}, keeper {}", durable.is_some(), loading.is_some(), keeper.is_some());
    }
    // And only when the cross part kept its inputs (decision 0104: the waves read no entry of the store): its first
    // run, or the first after a rule edit, decodes its hits whole as it finds them. The maintained cross program the
    // kept inputs' key is made of is made once, here, and handed to them.
    let mut early_maintained: Option<lower::Lowered> = None;
    drop(psec.take()); psec = Some(crate::code_rule_dsl::logic::profile::span(|| "the parse, before its waves: the kept route".into()));
    let kept_route = kept_route && {
        let maintained = maintained_cross_of(shared_maintained, &cross)?;
        let (ckey, binds) = retain::keys(&prepared_key, maintained.digest()?);
        part_keys.lock().expect("the parts' keys").push(ckey);
        // The exports alone: the base relations are read off the corpus batch (decision 0458).
        let rels: Vec<String> = split.exports.clone();
        let found = retain::kept_inputs_stored(store, kept_strata::space(root), binds, &maintained.placed()?, &rels)?;
        early_maintained = Some(maintained);
        match found {
            Ok(()) => true,
            Err(why) => {
                crate::code_rule_dsl::logic::profile::decision("the kept inputs (decision 0117 steps 1, 2)", || format!("not taken ({why}): the memo hits decoded whole as they are found"));
                if std::env::var_os("RERAIL_STATS_KEEP_TRACE").is_some() {
                    eprintln!("rerail: the kept inputs not taken: {why}");
                }
                false
            }
        }
    };
    // The files the keeper counted, with the content and key it counted each under: one the same now is unchanged.
    // None while the keeper counts some relations again: each file's entry must hold their rows.
    let counted_now: HashMap<String, (memo::Content, i64)> = match keeper.as_ref().filter(|k| kept_route && !k.has_fresh()) {
        Some(k) => k.counted_files().into_iter().map(|(p, c, key)| (p, (c, key))).collect(),
        None => HashMap::new(),
    };
    // The hits read for their outputs alone, with what finds their whole entry if the kept inputs fail.
    let kept_hits: parking_lot::Mutex<HashMap<String, (memo::Content, i64, memo::Found)>> = parking_lot::Mutex::new(HashMap::new());
    // The kept inputs read at the waves' end, which the cross part adopts as its old sources; and the maintained
    // cross program their key was made of, which it uses.
    let mut kept_loaded: Option<HashMap<String, retain::KeptInput>> = None;
    // The kept inputs' deltas as their owners changed (decision 0117 step 2): `r__plus` and `r__minus` as given, their
    // digests by owner after the edit, and the base relations bound as the kept rows with their delta.
    let mut given_deltas: HashMap<String, (Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)> = HashMap::new();
    let mut kept_input_docs: HashMap<String, Arc<retain::Docs>> = HashMap::new();
    let mut base_layered: HashMap<String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> = HashMap::new();
    let maintained_early: std::cell::RefCell<Option<lower::Lowered>> = std::cell::RefCell::new(None);
    // The memo hits' exports are not measured while the keeper counts them: their statistics are its (after the chunks).
    let mut hits_unmeasured = false;
    let mut memo_kept = (0usize, 0usize);
    let keeper = std::cell::RefCell::new(keeper);
    let looking = memoised || recording;
    /// A file as the run found it before reading it in a wave (decision 0104): its stat, its content as the memo
    /// knows it (`None`: the store holds no such source yet, and its tape's write stores it), its entry, not
    /// decoded, and its text when it was read to look it up in a wave.
    struct Before {
        stat: Option<crate::content_store::FileStat>,
        content: Option<memo::Content>,
        found: Option<memo::Found>,
        text: Option<std::sync::Arc<crate::code_rule_dsl::tape::Text>>,
        /// The content's SHA-256, when it was read to look it up.
        digest: Option<[u8; 32]>,
        /// Its tape, when the memo has no entry for it and the store has the tape (decision 0104): read before the
        /// first wave, decompressed in the file's wave.
        tape: Option<crate::content_store::TapeFrame>,
        /// Whether `found` is the entry's outputs alone (decision 0117 step 1): the file is as the keeper counted it.
        outputs: bool,
    }
    // The tapes of the files the run's waves will load (a phase's, its loads'), read before the first wave (decision
    // 0104), by source: set below, once the memo's entries the waves may find are known.
    let wave_tapes: std::sync::OnceLock<HashMap<crate::content_store::SourceId, crate::content_store::TapeFrame>> = std::sync::OnceLock::new();
    // Their sources by their text's hash: in the waves, a file named by its digest whose content is one of them is that
    // source, found in memory (decision 0104).
    let wave_sources: std::sync::OnceLock<HashMap<crate::content_store::HashKey, crate::content_store::SourceId>> = std::sync::OnceLock::new();
    // The same tapes by their text's hash (Q22), for a file the run knows by its digest alone (no memo, or one named
    // by digest in a wave).
    let mut by_text: HashMap<crate::content_store::HashKey, (crate::content_store::SourceId, crate::content_store::TapeFrame)> = HashMap::new();
    // The tapes of the files a run reads for their programs (`.embedded on`, decision 0470 step 2), by their text: each
    // in its own language, found by its own tag, with its programs (decision 0431 step 6).
    let mut host_text: HashMap<crate::content_store::HashKey, (crate::content_store::SourceId, crate::content_store::TapeFrame)> = HashMap::new();
    /// A memo hit the corpus batch makes a document of (decision 0458): its key, path and module. A string its rules
    /// parse is a tape value, no document (decision 0431 §8).
    struct CorpusHit {
        key: i64,
        path: String,
        module: Option<Arc<str>>,
        /// The requests its entry kept that its chunk's fixpoint answered with tape values (`memo::VALUES`).
        values: Option<output::Rows>,
    }
    // The memo hits' tapes, by path, where the cross part reads base relations (decision 0458): read with the misses'
    // (before the first wave, or from those read then), and its document made from it once the chunks are done.
    let hit_tapes: parking_lot::Mutex<HashMap<String, crate::content_store::TapeFrame>> = parking_lot::Mutex::new(HashMap::new());
    // Decision 0431 R6: the tapes of the texts the rules parse in a grammar other than the run's, by text and tag.
    let mut value_frames: HashMap<(crate::content_store::HashKey, i64), (crate::content_store::SourceId, crate::content_store::TapeFrame)> = HashMap::new();
    let run_tag = crate::code_rule_dsl::language::dialect_by_label(label).and_then(crate::code_rule_dsl::language::tape_tag).map(i64::from);
    // The files built with a tape read before the first wave, and those parsed (`Report::file_tapes`).
    let file_tapes = (std::sync::atomic::AtomicUsize::new(0), std::sync::atomic::AtomicUsize::new(0));
    // Files looked up together: stat each, find the entries of those the stat index knows in one statement, read and
    // hash the others, find their contents in one statement and their entries in one more. A few statements for any
    // number of files, and nothing written: a source found is pinned by the store's writer, a new one is stored with
    // its tape.
    let look_up = |window: &[(i64, String, Option<Arc<str>>)], keep: bool| -> Result<Vec<Before>> {
        use rayon::prelude::*;
        use sha2::{Digest as _, Sha256};
        // Inside the waves (a load's files), the store is not read (decision 0104): each file is new to the run, its
        // source and tape handed to the writer as it is parsed.
        let reading = memo_reads && !crate::code_rule_dsl::logic::profile::inside_waves();
        // The run on each item's thread (`run_state::Carry`, decision 0442): a stolen item's span and work counts are
        // its run's. Without it a pool thread that took one read the profile outside any run and aborted.
        let carry = crate::code_rule_dsl::logic::run_state::Carry::here();
        let stat = |path: &String| -> Option<crate::content_store::FileStat> {
            if !looking {
                return None;
            }
            let _in = carry.enter();
            let _stat = crate::code_rule_dsl::logic::profile::span(|| "stat".into());
            crate::code_rule_dsl::logic::profile::work(crate::code_rule_dsl::logic::profile::Unit::FileStat, 1);
            crate::git_workspace::snapshot::file_stat(root.join(path))
        };
        // Each file's stat as the run finds it, which a wave compares with the file's when it reads it (`Before`).
        // Each job in the run (`run_state::Carry`, decision 0442): `stat` counts its work into the run's records.
        let carry = crate::code_rule_dsl::logic::run_state::Carry::here();
        let stats: Vec<Option<crate::content_store::FileStat>> = crate::code_rule_dsl::logic::profile::on_cores(|| {
            window
                .par_iter().carried()
                .map(|(_, path, _)| {
                    let _in = carry.enter();
                    stat(path)
                })
                .collect()
        });
        let mut known: Vec<Option<crate::content_store::SourceId>> = vec![None; window.len()];
        // The observer's answers (t33 K2): a file it knows as it was recorded has that digest, and on a memo hit is
        // neither read nor hashed. One it must read is recorded with it once read below (`digest_read`).
        let mut pending: HashMap<usize, crate::content_store::observe::DigestRead> = HashMap::new();
        let mut observed: Vec<Option<[u8; 32]>> = vec![None; window.len()];
        if let (true, true, Some(memo)) = (observing, reading, memo) {
            let _observe = crate::code_rule_dsl::logic::profile::span(|| "observe".into());
            let steps: Vec<crate::content_store::observe::DigestStep> = observe(|o| window.iter().map(|(_, path, _)| o.digest_step(&root.join(path))).collect());
            let mut answered: Vec<(usize, [u8; 32])> = Vec::new();
            for (i, step) in steps.into_iter().enumerate() {
                match step {
                    crate::content_store::observe::DigestStep::Answered(Some(d)) => {
                        observed[i] = Some(d);
                        answered.push((i, d));
                    }
                    crate::content_store::observe::DigestStep::Answered(None) => {}
                    crate::content_store::observe::DigestStep::Read(r) => {
                        pending.insert(i, r);
                    }
                }
            }
            if !answered.is_empty() {
                let digests: Vec<_> = answered.iter().map(|(_, d)| *d).collect();
                for ((i, _), content) in answered.into_iter().zip(memo.found(&digests).map_err(|e| Error::Plan(e.to_string()))?) {
                    known[i] = content.and_then(|c| c.stored());
                }
            }
        }
        // An immutable Git source is identified by its blob, without statting or reading a checkout file.
        // A previously seen blob's SHA-256 lets the existing content memo answer before its bytes are fetched.
        if let (true, true, Some(memo)) = (memoised, reading, memo) {
            let aliases: Vec<(usize, [u8; 32])> = observe(|o| window.iter().enumerate().filter_map(|(i, (_, path, _))| {
                let blob = crate::git_workspace::snapshot::blob(&root.join(path))?;
                o.alias(&blob.key_bytes()).map(|digest| (i, digest))
            }).collect());
            if !aliases.is_empty() {
                let digests: Vec<_> = aliases.iter().map(|(_, digest)| *digest).collect();
                for ((i, _), content) in aliases.into_iter().zip(memo.found(&digests).map_err(|e| Error::Plan(e.to_string()))?) {
                    known[i] = content.and_then(|c| c.stored());
                }
            }
        }
        let mut content: Vec<Option<memo::Content>> = known.iter().map(|k| k.map(memo::Content::Stored)).collect();
        let mut found: Vec<Option<memo::Found>> = (0..window.len()).map(|_| None).collect();
        // A known file's digest is the observer's: its entry's write needs it, and no read gives it.
        let mut digest: Vec<Option<[u8; 32]>> = observed;
        let mut outputs = vec![false; window.len()];
        if let (true, true, Some(memo)) = (memoised, reading, memo) {
            let _lookup = crate::code_rule_dsl::logic::profile::span(|| "memo lookup".into());
            let asked: Vector<usize> = (0..window.len()).filter(|i| known[*i].is_some()).collect();
            // A file as the keeper counted it, on the kept route: its outputs alone (decision 0117 step 1). One whose
            // outputs the store does not keep (an entry written before them) is found whole.
            let unchanged = |i: usize| counted_now.get(&window[i].1).is_some_and(|c| keptstats::same(*c, (memo::Content::Stored(known[i].expect("known")), window[i].0)));
            let (light, mut asked): (Vector<usize>, Vector<usize>) = asked.into_iter().partition(|i| kept_route && unchanged(*i));
            if kept_route && std::env::var_os("RERAIL_STATS_KEEP_TRACE").is_some() {
                // Why a file is not unchanged: not counted, or counted under another content or key.
                let (mut uncounted, mut other) = (0usize, Vec::new());
                for &i in &asked {
                    match counted_now.get(&window[i].1) {
                        None => uncounted += 1,
                        Some(c) => other.push(format!("{}: counted {:?}, now {:?}", window[i].1, c, (memo::Content::Stored(known[i].expect("known")), window[i].0))),
                    }
                }
                eprintln!("rerail: kept route lookups: {} unchanged, {} not ({uncounted} not counted, {} counted otherwise{}); {} counted in all", light.len(), asked.len(), other.len(), other.first().map_or(String::new(), |o| format!(", e.g. {o}")), counted_now.len());
            }
            if !light.is_empty() {
                let keys: Vec<(memo::Content, &str)> = light.iter().map(|i| (memo::Content::Stored(known[*i].expect("known")), world::store_path(&window[*i].1))).collect();
                for (i, f) in light.into_iter().zip(memo.found_outputs_all(&memo_plan, &keys).map_err(|e| Error::Plan(e.to_string()))?) {
                    match f {
                        Some(f) => {
                            found[i] = Some(f);
                            outputs[i] = true;
                        }
                        None => asked.push(i),
                    }
                }
            }
            let keys: Vec<(memo::Content, &str)> = asked.iter().map(|i| (memo::Content::Stored(known[*i].expect("known")), world::store_path(&window[*i].1))).collect();
            for (i, f) in asked.into_iter().zip(memo.found_all(&memo_plan, &keys).map_err(|e| Error::Plan(e.to_string()))?) {
                found[i] = f;
            }
        }
        // The others are read and hashed, whatever the index said: a file may have changed since its stat.
        let rest: Vector<usize> = (0..window.len()).filter(|i| found[*i].is_none()).collect();
        // The run on each job's thread (`run_state::Carry`, decision 0442): a job's span and work are the run's.
        let carry = crate::code_rule_dsl::logic::run_state::Carry::here();
        let read: Vec<Option<std::sync::Arc<crate::code_rule_dsl::tape::Text>>> = crate::code_rule_dsl::logic::profile::on_cores(|| {
            rest
                .par_iter().carried()
                .map(|i| {
                    let _in = carry.enter();
                    let path = &window[*i].1;
                    let _in = carry.enter();
                    let _read = crate::code_rule_dsl::logic::profile::span(|| "read".into());
                    // Held from the run's digests (decision 0300): taken here only where this window's texts are kept.
                    if let Some(source) = source_texts.text(&root.join(path), keep) {
                        return Ok(Some(source));
                    }
                    // Read straight into its home: a slab's room where a device reads sources (decision 0353 step 7).
                    let source = match crate::code_rule_dsl::tape::placed::read_text(&root.join(path)) {
                        Ok(source) => std::sync::Arc::new(source),
                        // A text file that is not UTF-8 (an image, an archive) is no document: its wave finds it so.
                        Err(e) if e.kind() == std::io::ErrorKind::InvalidData && text_document(root, path, label) => return Ok(None),
                        Err(e) => return Err(Error::Plan(format!("{path}: {e}"))),
                    };
                    crate::code_rule_dsl::logic::profile::work(crate::code_rule_dsl::logic::profile::Unit::Byte, source.len() as u64);
                    Ok(Some(source))
                })
                .collect::<Result<_>>()
        })?;
        let (rest, texts): (Vector<usize>, Vec<std::sync::Arc<crate::code_rule_dsl::tape::Text>>) = rest.into_iter().zip(read).filter_map(|(i, t)| t.map(|t| (i, t))).unzip();
        if let (true, Some(memo)) = (looking, memo) {
            let _lookup = crate::code_rule_dsl::logic::profile::span(|| "memo lookup".into());
            crate::code_rule_dsl::logic::profile::work(crate::code_rule_dsl::logic::profile::Unit::Byte, texts.iter().map(|t| t.len() as u64).sum());
            let digests: Vector<[u8; 32]> = crate::code_rule_dsl::logic::profile::on_cores(|| texts.par_iter().carried().map(|t| Sha256::digest(t.as_bytes()).into()).collect());
            // A content the store does not hold is new: its source is written with its tape, behind the run.
            let contents: Vec<Option<memo::Content>> = if reading {
                memo.found(&digests).map_err(|e| Error::Plan(e.to_string()))?.into_iter().zip(&digests).map(|(c, d)| c.or(Some(memo::Content::Unstored(*d)))).collect()
            } else {
                digests.iter().map(|d| Some(memo::Content::Unstored(*d))).collect()
            };
            for (i, d) in rest.iter().zip(&digests) {
                digest[*i] = Some(*d);
            }
            // The files the observer had to have read: their digests recorded with the stats it took (t33 K2), so the
            // next run knows them unread.
            let read: Vec<(crate::content_store::observe::DigestRead, (u64, [u8; 32]))> =
                rest.iter().zip(&texts).zip(&digests).filter_map(|((i, t), d)| Some((pending.remove(i)?, (t.len() as u64, *d)))).collect();
            if !read.is_empty() {
                observe(|o| read.into_iter().for_each(|(r, hashed)| {
                    o.digest_read(r, Some(hashed));
                }));
            }
            // A file the index knew, read again because its entry was missing, is not looked up a second time. In
            // the waves every content is looked up by its digest, in the frames held in memory (decision 0104). A run
            // that reads no entry (`memo_reads`: W's reference graph, which needs every file built) finds none here
            // either: found by its digest, a file was a hit, never built, and the graph had no file of it.
            if memoised && memo_reads {
                let asked: Vector<usize> = (0..rest.len()).filter(|r| contents[*r].is_some() && !(known[rest[*r]].is_some() && known[rest[*r]] == contents[*r].and_then(memo::Content::stored))).collect();
                // A file read because its stat could not be trusted (git's racy rule, `RACY_NS`: written just before
                // the last run recorded it) whose content is the one the keeper counted: its outputs alone, as a file
                // the index knew (decision 0117 step 1). Else an edit right after a run on freshly written files
                // decoded every hit whole.
                let counted_same = |r: usize| contents[r].is_some_and(|c| counted_now.get(&window[rest[r]].1).is_some_and(|k| keptstats::same(*k, (c, window[rest[r]].0))));
                let (light, mut asked): (Vector<usize>, Vector<usize>) = asked.into_iter().partition(|r| kept_route && counted_same(*r));
                if !light.is_empty() {
                    let keys: Vec<(memo::Content, &str)> = light.iter().map(|r| (contents[*r].expect("a content"), world::store_path(&window[rest[*r]].1))).collect();
                    for (r, f) in light.into_iter().zip(memo.found_outputs_all(&memo_plan, &keys).map_err(|e| Error::Plan(e.to_string()))?) {
                        match f {
                            Some(f) => {
                                found[rest[r]] = Some(f);
                                outputs[rest[r]] = true;
                            }
                            None => asked.push(r),
                        }
                    }
                }
                let keys: Vec<(memo::Content, &str)> = asked.iter().map(|r| (contents[*r].expect("a content"), world::store_path(&window[rest[*r]].1))).collect();
                for (r, f) in asked.into_iter().zip(memo.found_all(&memo_plan, &keys).map_err(|e| Error::Plan(e.to_string()))?) {
                    found[rest[r]] = f;
                }
            }
            for (i, c) in rest.iter().zip(contents) {
                content[*i] = c;
            }
            // In the waves the store is not read, so a content is named by its digest: but a file the stat index
            // knows is that source, as it is before the first wave. Named by its digest instead, every unchanged
            // file of a load (a phase's files) was a content new to the statistics keeper: each run counted all of
            // them out and in again, decoding every entry (decision 0116, step 3). So is a file whose content is a
            // source whose tape was read before the first wave (`wave_sources`): one the stat index could not vouch
            // for, named by its digest, was another content than the documents' table counted, and its document was
            // made at once (Q332).
            if !reading {
                let held = wave_sources.get();
                for &i in &rest {
                    if let Some(memo::Content::Unstored(d)) = content[i]
                        && let Some(id) = known[i].or_else(|| held.and_then(|h| h.get(&crate::content_store::HashKey::from_sha256_digest(d)).copied()))
                    {
                        content[i] = Some(memo::Content::Stored(id));
                    }
                }
            }
        }
        // The stage's entries of the window's files, for the relations the program takes (decision 0734): each the
        // entry of the file's content now, as the program's own are found above. A file edited since the stage's run's
        // last has its old entries beside the new in the stage's space.
        for ((plan, taken), entries) in shared_plans.iter().zip(&taken_from).zip(&shared_entries) {
            let (Some(plan), true, Some(memo)) = (plan, reading, memo) else { continue };
            let _s = crate::code_rule_dsl::logic::profile::span(|| "the stage's entries read (decision 0734)".into());
            let asked: Vector<usize> = (0..window.len()).filter(|i| content[*i].is_some()).collect();
            let keys: Vec<(memo::Content, &str)> = asked.iter().map(|i| (content[*i].expect("a content"), world::store_path(&window[*i].1))).collect();
            let keep = |r: &str| taken.contains(r);
            let mut by_doc = entries.lock();
            for (i, f) in asked.into_iter().zip(memo.found_all(plan, &keys).map_err(|e| Error::Plan(e.to_string()))?) {
                if let Some(e) = f.map(|f| f.projected(window[i].0, &keep)).transpose().map_err(|e| Error::Plan(e.to_string()))?.flatten() {
                    by_doc.insert(e.key, e.rows.into_iter().filter(|(r, _)| keep(r)).collect());
                }
            }
        }
        // A file memo can be partial for the current rules. Fetch tapes by content before the waves,
        // so completing a memo entry does not reparse the source.
        let mut tape: Vec<Option<crate::content_store::TapeFrame>> = vec![None; window.len()];
        if let (true, Some(cache), Some(lang)) = (reading, tapes.as_ref(), crate::code_rule_dsl::language::dialect_by_label(label)) {
            // A hit's too, where the cross part reads base relations off every file's tape (decision 0458).
            let asked: Vector<usize> = (0..window.len()).filter(|i| (found[*i].is_none() || !stored.is_empty()) && matches!(content[*i], Some(memo::Content::Stored(_)))).collect();
            if let (false, Some(tag)) = (asked.is_empty(), crate::code_rule_dsl::language::tape_tag(lang)) {
                let ids: Vec<crate::content_store::SourceId> = asked.iter().map(|i| content[*i].and_then(memo::Content::stored).expect("stored")).collect();
                let _tapes = crate::code_rule_dsl::logic::profile::span(|| "tapes, by their sources".into());
                let frames = cache
                    .tape_frames_for(&ids, i64::from(tag), crate::code_rule_dsl::build_ids::grammar_version(), i64::from(crate::code_rule_dsl::tape::formats::stored_version()))
                    .map_err(|e| Error::Plan(e.to_string()))?;
                for (i, f) in asked.into_iter().zip(frames) {
                    match (found[i].is_some(), f) {
                        (true, Some(f)) => {
                            hit_tapes.lock().insert(window[i].1.clone(), f);
                        }
                        (true, None) => {}
                        (false, f) => tape[i] = f,
                    }
                }
            }
        } else if let Some(held) = wave_tapes.get().filter(|_| !reading) {
            // In a wave, from those read before the first: a file that misses the memo (a new plan's run over an
            // older store) is decompressed, not parsed again; a hit's, for the corpus batch (decision 0458).
            for i in (0..window.len()).filter(|i| found[*i].is_none() || !stored.is_empty()) {
                let frame = content[i].and_then(memo::Content::stored).and_then(|id| held.get(&id)).cloned();
                match (found[i].is_some(), frame) {
                    (true, Some(f)) => {
                        hit_tapes.lock().insert(window[i].1.clone(), f);
                    }
                    (true, None) => {}
                    (false, f) => tape[i] = f,
                }
            }
        }
        let mut texts: HashMap<usize, std::sync::Arc<crate::code_rule_dsl::tape::Text>> = if keep { rest.into_iter().zip(texts).collect() } else { HashMap::new() };
        Ok(stats
            .into_iter()
            .zip(content)
            .zip(found)
            .zip(digest)
            .zip(tape)
            .enumerate()
            .map(|(i, ((((stat, content), found), digest), tape))| Before { stat, content, found, text: texts.remove(&i), digest, tape, outputs: outputs[i] })
            .collect())
    };
    // The corpus's files are looked up before the first wave: a wave reads no memo from SQLite, and writes none
    // (decision 0104). A session's memo is in memory, so it is looked up where it is read. A load's files are
    // known only in the waves, and are looked up there.
    let before: parking_lot::Mutex<HashMap<String, Before>> = parking_lot::Mutex::new(match memo {
        Some(memo::Memo::Stored(_)) if looking => {
            let _before = crate::code_rule_dsl::logic::profile::span(|| "memo lookup, before the first wave".into());
            let batch: Vec<(i64, String, Option<Arc<str>>)> = docs.iter().map(|(d, p)| (*d, p.clone(), given_modules.get(p).cloned())).collect();
            let looked = look_up(&batch, false)?;
            if std::env::var_os("RERAIL_STATS_KEEP_TRACE").is_some() {
                eprintln!("statkeep before the first wave: {} files, {} known by stat, {} found", looked.len(), looked.iter().filter(|b| matches!(b.content, Some(memo::Content::Stored(_)))).count(), looked.iter().filter(|b| b.found.is_some()).count());
            }
            batch.into_iter().map(|(_, p, _)| p).zip(looked).collect()
        }
        _ => HashMap::new(),
    });
    // The store's kept plans (t33 K4) are read where the run first plans. A wave may plan (a file with no entry, a
    // load's files, a run that looks up nothing here): then they are read now, before the first wave (decision 0104).
    let waves_plan = !(matches!(memo, Some(memo::Memo::Stored(_))) && looking && loading.is_none() && {
        let found = before.lock();
        docs.iter().all(|(_, p)| found.get(p).is_some_and(|b| b.found.is_some()))
    });
    if waves_plan {
        super::settle_stored();
    }
    // The entries the statistics keeper counted for files changed or gone since (`keptstats`), found before the
    // first wave too: it counts them out in the waves, and reads none of them from SQLite there.
    // A file looked up here and not found is kept as `None`: the waves do not ask SQLite again for what it has not.
    // That includes a file whose content is unchanged but whose entry the run's plan does not have (one the memo
    // dropped): the keeper counts it out against the entry it was counted under. (Not a new build's: its keeper
    // starts empty, `memo_whole` being of the build too.)
    drop(psec.take()); psec = Some(crate::code_rule_dsl::logic::profile::span(|| "the parse, before its waves: the counted entries".into()));
    let counted_before: HashMap<String, Option<memo::Found>> = match (memo, keeper.borrow().as_ref()) {
        (Some(memo @ memo::Memo::Stored(_)), Some(k)) if looking => {
            let _before = crate::code_rule_dsl::logic::profile::span(|| "memo lookup, before the first wave".into());
            let now = before.lock();
            // Each file the keeper will count out: one it counted under another content or document key than the
            // run's (`keptstats::same`, the keeper's own test), one whose entry the run's plan does not have
            // (`found` is none), or one the run does not have.
            let key_now: HashMap<&str, i64> = docs.iter().map(|(d, p)| (p.as_str(), *d)).collect();
            let kept = |p: &String, c: memo::Content, k: i64| match (now.get(p), key_now.get(p.as_str())) {
                (Some(b), Some(&d)) => b.found.is_some() && b.content.is_some_and(|content| keptstats::same((c, k), (content, d))),
                _ => false,
            };
            let changed: Vec<(String, memo::Content)> = k.counted_files().into_iter().filter(|(p, c, k)| !kept(p, *c, *k)).map(|(p, c, _)| (p, c)).collect();
            drop(now);
            let keys: Vec<(memo::Content, &str)> = changed.iter().map(|(p, c)| (*c, world::store_path(p))).collect();
            let found = memo.found_all(&memo_plan, &keys).map_err(|e| Error::Plan(e.to_string()))?;
            changed.iter().map(|(p, _)| p.clone()).zip(found).collect()
        }
        _ => HashMap::new(),
    };
    // Decision 0117 on a run that answers requests in its waves: its cone reads the exports as the waves fill them, and an
    // unchanged file's rows are the kept inputs', not added in the waves. So each export's kept rows are read beside the
    // run's from the start (`Exports::set_base`): an owner some row of this run's names is this run's, as the waves'
    // end patches it (`patch_owners`); a real document a changed file's old rows name, or one changed, is this run's
    // alone; a value document the changed files held stands while another file holds it (the keeper's holders, less
    // those files). The kept inputs are read here once, and patched at the waves' end from the same.
    let mut kept_early: Option<HashMap<String, retain::KeptInput>> = None;
    // The documents the cone loaded and took back (decision 0145), which the kept inputs lose at the waves' end.
    let mut withdrawn: std::collections::HashSet<i64> = std::collections::HashSet::new();
    // Per export: the owners rebuilt before the waves from the entries that hold them (below). At the waves' end each
    // one's rows are this run's of it, nothing kept.
    let mut rebuilt: HashMap<String, rustc_hash::FxHashSet<i64>> = HashMap::new();
    // (Not while the keeper counts a relation from scratch: every hit is then decoded whole, `counted_now`.)
    if kept_route && loading.is_some() && !counted_now.is_empty() {
        let _s = crate::code_rule_dsl::logic::profile::span(|| "the kept inputs, before the waves (a run that answers requests)".into());
        type Early = (HashMap<String, retain::KeptInput>, Vec<(String, usize, exports::Base, Vec<i64>, rustc_hash::FxHashSet<i64>)>);
        let got: std::result::Result<Early, String> = (|| {
            let maintained = early_maintained.as_ref().ok_or_else(|| "no maintained cross program".to_owned())?;
            let (_, binds) = retain::keys(&prepared_key, maintained.digest().map_err(|e| e.to_string())?);
            let placed = maintained.placed().map_err(|e| e.to_string())?;
            let rels: Vec<String> = split.exports.clone();
            let kept = retain::kept_inputs(store, kept_strata::space(root), binds, &placed, &rels).map_err(|e| e.to_string())?.map_err(|why| format!("no kept inputs of this cross part: {why}"))?;
            let fields = placed.fields().map_err(|e| e.to_string())?;
            // The changed files' old entries, and their documents.
            let mut old_entries: Vec<memo::Entry> = Vec::new();
            let mut changed_docs: rustc_hash::FxHashSet<i64> = rustc_hash::FxHashSet::default();
            for (path, found) in &counted_before {
                let Some((_, key)) = counted_now.get(path) else { continue };
                changed_docs.insert(*key);
                let entry = found.as_ref().ok_or_else(|| format!("{path}: its counted entry is not in the memo"))?.entry(*key).map_err(|e| e.to_string())?.ok_or_else(|| format!("{path}: its counted entry is another document's"))?;
                changed_docs.insert(entry.key);
                old_entries.push(entry);
            }
            let k = keeper.borrow();
            // Per export: its width, owner column, owners not read from the kept rows, and owners rebuilt.
            let mut plan: Vec<(String, usize, usize, rustc_hash::FxHashSet<i64>, rustc_hash::FxHashSet<i64>)> = Vec::new();
            // The unchanged files whose entries the rebuilt owners' rows are read from.
            let mut needed: BTreeSet<i64> = BTreeSet::new();
            for rel in &rels {
                let input = &kept[rel];
                let width = fields.width(rel);
                if input.source.columns().len() != width {
                    return Err(format!("{rel}: the kept input has {} columns, the run binds {width}", input.source.columns().len()));
                }
                let g = retain::group_col(&placed, &split.locations, rel);
                if width > 0 && split.locations.get(rel).and_then(|l| l.first()) != Some(&g) {
                    return Err(format!("{rel}: its rows are kept by column {g}, the memo attributes them by {:?}", split.locations.get(rel)));
                }
                let held_by = k.as_ref().and_then(|k| k.held_by(rel));
                // A string's rows (`memo::Owner::Text`): held once by each file whose text holds it, as patched.
                let text = matches!(memo::owner(rel), memo::Owner::Text(_));
                // Each document the changed files' old rows name that is not their own (a value document's too: a
                // guest text's rows name each holder's nodes), which is rebuilt.
                let mut rebuild: rustc_hash::FxHashSet<i64> = rustc_hash::FxHashSet::default();
                for e in old_entries.iter().filter(|_| !text) {
                    if let Some((w, flat)) = e.rows.get(rel) && *w == width && width > 0 {
                        rebuild.extend(flat.chunks_exact(width).map(|r| retain::owner_of(r, g)).filter(|o| *o != e.key));
                    }
                }
                // And a changed document an unchanged file holds rows of: those rows stand with this run's.
                if let Some(by) = held_by.filter(|_| !text) {
                    rebuild.extend(changed_docs.iter().copied().filter(|d| by.get(d).is_some_and(|f| f.iter().any(|h| !changed_docs.contains(h)))));
                }
                for o in &rebuild {
                    needed.extend(std::iter::once(*o).chain(held_by.and_then(|b| b.get(o)).into_iter().flatten().copied()).filter(|h| !changed_docs.contains(h)));
                }
                let mut gone: rustc_hash::FxHashSet<i64> = changed_docs.clone();
                gone.extend(rebuild.iter().copied());
                plan.push((rel.clone(), width, g, gone, rebuild));
            }
            // Those entries, each read once for the exports alone.
            let path_of: HashMap<i64, &String> = docs.iter().map(|(d, p)| (*d, p)).collect();
            let found: Vec<(i64, memo::Found)> = {
                let now = before.lock();
                needed.iter().filter_map(|d| path_of.get(d).and_then(|p| now.get(*p)).and_then(|b| b.found.clone()).map(|f| (*d, f))).collect()
            };
            let exported: BTreeSet<&str> = rels.iter().map(String::as_str).collect();
            let mut entries: HashMap<i64, memo::Entry> = HashMap::new();
            for (d, f) in found {
                if let Some(e) = f.projected(d, &|r| exported.contains(r)).map_err(|e| e.to_string())? {
                    entries.insert(d, e);
                }
            }
            let mut bases = Vec::new();
            for (rel, width, g, gone, rebuild) in plan {
                let held_by = k.as_ref().and_then(|k| k.held_by(&rel));
                // Each rebuilt owner's rows: its own file's entry's and each unchanged holder's, the owner's alone.
                let mut flat: Vec<i64> = Vec::new();
                for &o in &rebuild {
                    for h in std::iter::once(o).chain(held_by.and_then(|b| b.get(&o)).into_iter().flatten().copied()).filter(|h| !changed_docs.contains(h)) {
                        let Some(e) = entries.get(&h) else {
                            // A holder the keeper counted has its entry; an owner with none is no file of the run (a
                            // value document, a document loaded from outside the files).
                            if h != o {
                                let files: Vec<String> = k.as_ref().map(|k| k.counted_files().into_iter().filter(|(_, _, key)| *key == h).map(|(p, ..)| p).take(3).collect()).unwrap_or_default();
                                return Err(format!("{rel}: document {o}'s holder {h} has no entry in the memo (counted as {files:?}; a document of the run: {})", path_of.contains_key(&h)));
                            }
                            continue;
                        };
                        if let Some((w, rows)) = e.rows.get(&rel) && *w == width {
                            // An entry's few rows of a document not its own, gathered to add.
                            flat.extend(rows.chunks_exact(width).filter(|r| retain::owner_of(r, g) == o).flatten());
                        }
                    }
                }
                let input = &kept[&rel];
                bases.push((rel, width, exports::Base { rows: Arc::clone(&input.source), ranges: Arc::clone(input.ranges()?), at: g, gone }, flat, rebuild));
            }
            drop(k);
            Ok((kept, bases))
        })();
        match got {
            Ok((kept, bases)) => {
                let mut ex = exports.borrow_mut();
                let n: usize = bases.iter().map(|b| b.4.len()).sum();
                let rows: usize = bases.iter().map(|b| b.3.len() / b.1.max(1)).sum();
                for (rel, width, base, flat, rebuild) in bases {
                    ex.set_base(&rel, width, base);
                    if !flat.is_empty() {
                        ex.add_rows(&rel, width, &flat, None);
                    }
                    if !rebuild.is_empty() {
                        rebuilt.insert(rel, rebuild);
                    }
                }
                drop(ex);
                crate::code_rule_dsl::logic::profile::decision("the kept inputs, before the waves (decision 0117 step 2)", || format!("{n} owners rebuilt from the entries that hold them ({rows} rows)"));
                kept_early = Some(kept);
            }
            Err(why) => return Err(Error::Plan(format!("the kept inputs of a run that answers requests: {why} (RERAIL_KEPT_LOADING=off takes the old route)"))),
        }
    }
    // Decision 0458: the files the kept part's base relations were read off, as the run that kept it had them (its
    // documents' table), and for each one changed or gone since, its old source, tape and entry (its guests' requests):
    // all read here, before the first wave (decision 0104). The changed files' old and new documents are then a base
    // relation's two versions (below). `None` where a run cannot say what changed: no table (the cross part's first
    // run, or the first after a rule edit), a file's content not looked up, or an old source the store no longer
    // holds; what reads a base relation then runs again from its reads.
    struct OldBase {
        key: i64,
        bytes: Arc<crate::content_store::CachedBytes>,
        frame: Option<crate::content_store::TapeFrame>,
        /// Its old entry, for the tape values it kept (`memo::VALUES`), where the fixpoint parses strings.
        entry: Option<memo::Entry>,
    }
    // And for a cross part of exports alone (an asked phase's, `points_to`'s; decision 0727: none reads a base
    // relation): its documents' table, which its kept route is checked by (the memo plan its kept inputs were written
    // under, decision 0117 step 2), is written as any cross part's is.
    let exports_alone = stored.is_empty() && !split.exports.is_empty();
    let base_binds: Option<[u8; 32]> = if durable.is_some() && memoised && (!stored.is_empty() || exports_alone) {
        let maintained = maintained_cross_of(shared_maintained, &cross)?;
        Some(retain::keys(&prepared_key, maintained.digest()?).1)
    } else {
        None
    };
    type OldBases = Option<(BTreeSet<String>, HashMap<String, OldBase>)>;
    // The memo plan the documents' table was written under, once one was read (`retain::table_tag`; `None`
    // inside for a table that names none): only under this run's plan is a document of the same content and key
    // taken to hold the rows it held (`same_docs`, below), and a table of another plan is written again.
    let base_table_plan: std::cell::Cell<Option<Option<u64>>> = std::cell::Cell::new(None);
    // The base relations' statistics kept beside the table, each with the digest of the rows it counts, and the
    // table's own digest (the documents it names): decision 0458.
    type BaseStatsKept = (Option<u64>, HashMap<String, (u64, super::statkeep::RelStats)>);
    // The compare, given each file's document key and content now (`now_of`): before the first wave where the run
    // knows its files then, else (a run that lists its files as it goes, and reads its memo in the waves) once the
    // chunks are done, from the contents they found (`run_docs`).
    // The documents' table and the statistics kept beside it, read before the first wave in every run that keeps
    // them (decision 0104), a run inside another's waves too: they name no file of this run.
    // With them, the corpus batch's documents' views' counts (decision 0494).
    drop(psec.take()); psec = Some(crate::code_rule_dsl::logic::profile::span(|| "the parse, before its waves: the base table".into()));
    let (base_table, mut base_stats_kept, base_counts): (Option<Vec<retain::PlacedDocument>>, BaseStatsKept, retain::BaseCounts) = match (base_binds, memo, looking) {
        (Some(binds), Some(memo::Memo::Stored(_)), true) => {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "the base relations' table and statistics (decision 0458)".into());
            let counted: Vec<String> = stored.iter().map(|(r, _)| r.clone()).collect();
            let stats = retain::base_stats(store, kept_strata::space(root), binds, &counted)?;
            let table = retain::base_documents(store, kept_strata::space(root), binds)?;
            // Its memo plan, for `same_docs` and the table's write (below).
            if let Some(t) = &table {
                base_table_plan.set(Some(t.plan));
            }
            let mut counts = retain::base_counts(store, kept_strata::space(root), binds)?;
            // A content counted before the store held it is named by its digest: found stored by it, as the table's
            // are (`base_compare`), each run (a warm run writes nothing), so that a hit's document is made when first
            // read where its content is the one counted (Q332).
            let unstored: Vec<(u32, [u8; 32])> = counts.iter().filter_map(|(k, c)| match c.content { Some(memo::Content::Unstored(d)) => Some((*k, d)), _ => None }).collect();
            if !unstored.is_empty() {
                let ids = store.sources_by_hashes(&unstored.iter().map(|(_, d)| crate::content_store::HashKey::from_sha256_digest(*d)).collect::<Vec<_>>()).map_err(|e| Error::Plan(e.to_string()))?;
                for ((k, _), id) in unstored.into_iter().zip(ids) {
                    if let (Some(id), Some(c)) = (id, counts.get_mut(&k)) {
                        c.content = Some(memo::Content::Stored(id));
                    }
                }
            }
            let digest = table.as_ref().map(|t| t.digest);
            (table.map(|t| t.docs), (digest, stats), counts)
        }
        _ => (None, (None, HashMap::new()), HashMap::new()),
    };
    // A session's corpus batch as its last run made it (decision 0616), under the key a kept part's documents' table
    // has (the maintained cross program's): taken out for the run, which renews it, and put back with this run's.
    // The session holds nothing else of the batch: its documents, statistics and views' counts are
    // the store's, read as a new process reads them (t33 step 3). The batch is valid by the store's facts: a held
    // group is taken only where its documents' keys and digests are the new batch's.
    let session_binds: Option<[u8; 32]> = if in_session && !stored.is_empty() {
        let maintained = maintained_cross_of(shared_maintained, &cross)?;
        Some(retain::keys(&prepared_key, maintained.digest()?).1)
    } else {
        None
    };
    let mut session_batch: Option<Arc<syntax::Batch>> = session_binds.and_then(|b| held.take_batch(&b));
    let base_compare = |now_of: HashMap<String, (i64, Option<memo::Content>)>| -> Result<OldBases> {
        let (Some(_), Some(memo @ memo::Memo::Stored(_)), true) = (base_binds, memo, looking) else { return Ok(None) };
        let found = (|| -> Result<std::result::Result<(BTreeSet<String>, HashMap<String, OldBase>), String>> {
            let _before = crate::code_rule_dsl::logic::profile::span(|| "the base relations' documents (decision 0458)".into());
            let Some(mut table) = base_table.clone() else { return Ok(Err("no documents' table kept".into())) };
            // Inside another run's waves (a load's run, phase 1's) the store is not read (decision 0104): the table's
            // places are (decision 0494 step 4 part 2). Before the first wave a document without them is read
            // through the store.
            let in_waves = crate::code_rule_dsl::logic::profile::inside_waves();
            let mut now_of = now_of;
            // A content written after the table was is found by its digest, as the keeper's are (`Keeper::resolve`);
            // so is a file read in this run (its stat changed, or is too recent to trust), whose source, where the
            // store holds it, is what the table names. Inside the waves the digests are compared instead (`same`).
            let unstored: Vec<(Option<usize>, Option<String>, [u8; 32])> = if in_waves {
                Vec::new()
            } else {
                table.iter().enumerate().filter_map(|(i, ((_, _, c), _))| match c { memo::Content::Unstored(d) => Some((Some(i), None, *d)), _ => None })
                    .chain(now_of.iter().filter_map(|(p, (_, c))| match c { Some(memo::Content::Unstored(d)) => Some((None, Some(p.clone()), *d)), _ => None }))
                    .collect()
            };
            if !unstored.is_empty() {
                let ids = store.sources_by_hashes(&unstored.iter().map(|(_, _, d)| crate::content_store::HashKey::from_sha256_digest(*d)).collect::<Vec<_>>()).map_err(|e| Error::Plan(e.to_string()))?;
                for ((at, path, _), id) in unstored.into_iter().zip(ids) {
                    match (at, path, id) {
                        (Some(i), _, Some(id)) => table[i].0.2 = memo::Content::Stored(id),
                        (Some(_), _, None) => return Ok(Err("a content of the table is no longer stored".into())),
                        (None, Some(p), Some(id)) => {
                            if let Some(now) = now_of.get_mut(&p) {
                                now.1 = Some(memo::Content::Stored(id));
                            }
                        }
                        (None, _, _) => {}
                    }
                }
            }
            // As the table has it: the same content (as the store names it, or by the sha256 the table keeps of it,
            // against a file's digest now) under the same key.
            let same = |path: &str, key: i64, was: memo::Content, places: Option<&crate::content_store::DocumentPlaces>| match now_of.get(path) {
                Some(&(d, Some(c))) => {
                    keptstats::same((was, key), (c, d))
                        || (d == key && matches!((c, places), (memo::Content::Unstored(x), Some(pl)) if x == pl.sha256))
                }
                _ => false,
            };
            let olds: Vec<(String, i64, memo::Content, Option<crate::content_store::DocumentPlaces>)> =
                table.iter().filter(|((p, k, c), pl)| !same(p, *k, *c, pl.as_ref())).map(|((p, k, c), pl)| (p.clone(), *k, *c, *pl)).collect();
            let in_table: std::collections::HashSet<&str> = table.iter().map(|((p, _, _), _)| p.as_str()).collect();
            let changed: BTreeSet<String> = olds.iter().map(|(p, _, _, _)| p.clone()).chain(now_of.keys().filter(|p| !in_table.contains(p.as_str())).cloned()).collect();
            // Each old source and tape where the table's places name them, checked by the hashes kept; else, before
            // the first wave, read through the store.
            let tape_tag = crate::code_rule_dsl::language::dialect_by_label(label).and_then(crate::code_rule_dsl::language::tape_tag).filter(|_| tapes.is_some());
            let placed: Vec<(Option<Arc<crate::content_store::CachedBytes>>, Option<crate::content_store::TapeFrame>)> = olds
                .iter()
                .map(|(_, _, _, pl)| match pl {
                    Some(pl) => (store.placed_source(pl), tape_tag.and_then(|_| store.placed_tape(pl))),
                    None => (None, None),
                })
                .collect();
            let through: Vec<(usize, crate::content_store::SourceId)> =
                if in_waves { Vec::new() } else { olds.iter().zip(&placed).enumerate().filter(|(_, (_, (b, _)))| b.is_none()).filter_map(|(i, ((_, _, c, _), _))| c.stored().map(|id| (i, id))).collect() };
            let ids: Vec<crate::content_store::SourceId> = through.iter().map(|(_, id)| *id).collect();
            let texts = if ids.is_empty() { HashMap::new() } else { store.get_sources_bulk(&ids).map_err(|e| Error::Plan(e.to_string()))? };
            let frames = match (tapes.as_ref().filter(|_| !ids.is_empty()), tape_tag) {
                (Some(cache), Some(tag)) => cache
                    .tape_frames_for(&ids, i64::from(tag), crate::code_rule_dsl::build_ids::grammar_version(), i64::from(crate::code_rule_dsl::tape::formats::stored_version()))
                    .map_err(|e| Error::Plan(e.to_string()))?,
                _ => vec![None; ids.len()],
            };
            let mut read: HashMap<usize, (Arc<crate::content_store::CachedBytes>, Option<crate::content_store::TapeFrame>)> = HashMap::new();
            for ((i, id), frame) in through.iter().zip(frames) {
                if let Some(bytes) = texts.get(id) {
                    read.insert(*i, (Arc::clone(bytes), frame));
                }
            }
            // Each old entry, for the tape values it kept (`memo::VALUES`, a program whose fixpoint parses strings
            // only): by its content's id, or inside
            // the waves by the sha256 kept, in the snapshot (each path's newest entry under the plan: the old one).
            let keys: Vec<(memo::Content, &str)> = olds
                .iter()
                .map(|(p, _, c, pl)| (match (in_waves, pl) { (true, Some(pl)) => memo::Content::Unstored(pl.sha256), _ => *c }, world::store_path(p)))
                .collect();
            let found: Vec<Option<memo::Found>> = match parsing {
                false => keys.iter().map(|_| None).collect(),
                true if in_waves && !store.memo_admitted(&crate::content_store::local_space(&memo::plan_digest(&memo_program))) => {
                    return Ok(Err("the old entries are not held: the plan's entries were not read before the waves".into()));
                }
                true => memo.found_all(&memo_plan, &keys).map_err(|e| Error::Plan(e.to_string()))?,
            };
            let mut out = HashMap::new();
            for (i, (((path, key, _, _), (source, tape)), found)) in olds.into_iter().zip(placed).zip(found).enumerate() {
                let (bytes, frame) = match (source, read.remove(&i)) {
                    (Some(bytes), _) => (bytes, tape),
                    (None, Some((bytes, frame))) => (bytes, frame),
                    (None, None) if in_waves => return Ok(Err(format!("{path}: its old source's place is not kept, or holds other bytes, and the store is not read inside the waves (decision 0104)"))),
                    (None, None) => return Ok(Err(format!("{path}: its old source is no longer stored"))),
                };
                let entry = match (parsing, found) {
                    (false, _) => None,
                    (true, Some(found)) => match found.entry(key).map_err(|e| Error::Plan(e.to_string()))? {
                        Some(entry) => Some(entry),
                        None => return Ok(Err(format!("{path}: its old entry is another document's"))),
                    },
                    (true, None) => return Ok(Err(format!("{path}: its old entry is not in the memo"))),
                };
                out.insert(path, OldBase { key, bytes, frame, entry });
            }
            Ok(Ok((changed, out)))
        })()?;
        Ok(match found {
            Ok(old) => Some(old),
            Err(why) => {
                crate::code_rule_dsl::logic::profile::decision("the base relations' old documents (decision 0458)", || format!("none ({why}): what reads a base relation runs again"));
                if std::env::var_os("RERAIL_STATS_KEEP_TRACE").is_some() {
                    eprintln!("rerail: the base relations' old documents: none ({why})");
                }
                None
            }
        })
    };
    // Before the first wave, where the run knows its files then (decision 0104).
    let base_known = !docs.is_empty();
    let mut old_base: OldBases = if base_known {
        let now = before.lock();
        let now_of: HashMap<String, (i64, Option<memo::Content>)> = docs.iter().map(|(d, p)| (p.clone(), (*d, now.get(p).and_then(|b| b.content)))).collect();
        drop(now);
        base_compare(now_of)?
    } else {
        None
    };
    // The entry a file was counted under: as found before the first wave, else looked up.
    let counted_entry = |path: &str, c: memo::Content, key: i64| -> Option<memo::Entry> {
        match counted_before.get(path) {
            Some(Some(found)) => found.entry(key).ok().flatten(),
            Some(None) => None,
            None => memo.and_then(|m| m.lookup(c, world::store_path(path), key, &memo_plan).ok().flatten()),
        }
    };
    // The keeper's end, once every file of the run was seen: the files gone counted out, and the statistics as kept
    // (else `None`).
    let stats_kept: std::cell::RefCell<Option<std::result::Result<(usize, usize), String>>> = std::cell::RefCell::new(None);
    let finish = || -> Result<Option<BTreeMap<String, crate::code_rule_dsl::logic::plan::statkeep::RelStats>>> {
        let kept = keeper.borrow_mut().as_mut().and_then(|k| {
            let ended = k.end(&|path, c, key| counted_entry(path, c, key));
            let (counted_in, counted_out) = k.counted;
            if std::env::var_os("RERAIL_STATS_KEEP_TRACE").is_some() {
                eprintln!("statkeep {:02x}{:02x}: in {counted_in} out {counted_out} {:?}", memo_program[0], memo_program[1], ended.as_ref().err());
            }
            crate::code_rule_dsl::logic::profile::decision("statistics kept by file", || match &ended {
                Ok(_) => format!("{counted_in} files counted in, {counted_out} out; the base relations' statistics are read as kept, none measured"),
                Err(why) => format!("not kept this run ({why}): measured, and every file counted in again next run"),
            });
            *stats_kept.borrow_mut() = Some(ended.as_ref().map(|_| (counted_in, counted_out)).map_err(Clone::clone));
            ended.ok()
        });
        Ok(kept)
    };
    let mut finished: Option<Option<BTreeMap<String, crate::code_rule_dsl::logic::plan::statkeep::RelStats>>> = None;
    // Each document this run reads, with its content as the memo knows it (`input_delta::Docs`): the documents'
    // table the run keeps, and what its edits compare.
    let run_docs_held: std::sync::Mutex<input_delta::Docs> = std::sync::Mutex::new(HashMap::new());
    // The files read from the memo this run: where an entry is keyed by more than its file's content and the plan (the
    // settings rows it reads, decision 0705; its probes' rows, decision 0709), only a hit's rows stand as the last
    // run's (`same_docs`): a file of the same content rebuilt under a changed setting made new rows.
    let memo_hit_paths: std::sync::Mutex<HashSet<String>> = std::sync::Mutex::new(HashSet::new());
    let run_docs = &run_docs_held;
    // The cross program's strata identities, read with the cross part's frames (kept as a stored fact, before the
    // first wave): what `Retained::bind_kept` names its frames by.
    drop(psec.take()); psec = Some(crate::code_rule_dsl::logic::profile::span(|| "the parse, before its waves: the waves' closures".into()));
    let mut cross_idents: Vec<(u64, retain::StrataIdents)> = Vec::new();
    // The run's waves: from its first chunk to the cross-file part's last stratum. SQL a wave's thread runs or waits on
    // meanwhile is a hazard in the profile (decision 0104); before is the run's beginning, after its end.
    {
        // The cone of requests' connection and store, opened before the first wave (decision 0104).
        let (slot, _) = handed.cone();
        connections::Cone::ready(&slot, &path, durable.is_some().then(|| store.database_path()), in_memory.then(|| store.atoms_handle()))?;
        // And the kept blocks' rows (decision 0104): the waves bind the kept facts by them, from memory
        // (`preload_kept_state`). The memo's entries are admitted below (decision 0240 §4).
        let preload_at = std::time::Instant::now();
        // The cross program's strata identities and the maintained one's the kept route made, which the part's
        // entries are named by (`Retained::bind_kept_named`), read as stored facts.
        if let Some(maintained) = early_maintained.as_ref() {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "the cross part's strata identities".into());
            let progs = [cross.placed()?, maintained.placed()?];
            let mut named = Vec::new();
            let strata = retain::strata_kept(store, &[&progs[0], &progs[1]], &mut named)?;
            late_sources.lock().expect("the late sources").extend(named);
            cross_idents = progs.iter().map(super::body::Placed::digest).zip(strata).collect();
        }
        let spaces = {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "the kept blocks' rows, before the first wave (decision 0104)".into());
            store.preload_kept_state().map_err(|e| Error::Plan(e.to_string()))?
        };
        let preload_secs = preload_at.elapsed().as_secs_f64();
        // The run's memo entries its waves may look up (a load's files): each path's newest of its plan's space, but
        // the files looked up already (decision 0104: read before the first wave).
        let (entries, entry_bytes, _) = match memo {
            Some(memo::Memo::Stored(_)) if memoised && memo_reads => {
                let _s = crate::code_rule_dsl::logic::profile::span(|| "the memo entries the waves may look up, admitted".into());
                let looked: std::collections::HashSet<&str> = docs.iter().map(|(_, p)| world::store_path(p)).collect();
                store.admit_memo_entries(&crate::content_store::local_space(&memo::plan_digest(&memo_program)), &looked, &|b| memo::hold(store, b.iter().copied())).map_err(|e| Error::Plan(e.to_string()))?
            }
            _ => (0, 0, None),
        };
        if std::env::var_os("RERAIL_STATS_KEEP_TRACE").is_some() && spaces + entries > 0 {
            eprintln!("rerail: read before the first wave: {spaces} kept spaces' rows, {preload_secs:.2} s; {entries} memo entries its waves may look up, {:.1} MB", entry_bytes as f64 / 1048576.0);
        }
        // The tapes the root's last runs named (Q22), of any lane: a lane is the programs' texts, and a rule's edit
        // starts a new one with no run, where the files are as they were. The last few, for the phases' runs over the
        // root record between. One read, before the first wave (decision 0104), for the waves' builds (a load's files,
        // a file the memo misses), and the tapes of the texts the rules parsed (decision 0431 R6).
        if let (Some(cache), Some(tag)) = (
            tapes.as_ref(),
            crate::code_rule_dsl::language::dialect_by_label(label).and_then(crate::code_rule_dsl::language::tape_tag),
        ) {
            let _tapes = crate::code_rule_dsl::logic::profile::span(|| "the root's tapes, by their sources (Q22)".into());
            // And the sources a phase observed by digest (a Git revision's, `phases::observed_source_digests`), which
            // no run of the root may have named yet; a revision's root is named by its fact root.
            let fact_root = crate::git_workspace::snapshot::fact_root(root);
            let named_root = fact_root.as_ref().map(|path| path.to_string_lossy()).unwrap_or_else(|| std::borrow::Cow::Borrowed(canonical_root.as_str()));
            let mut wanted = store.root_sources(&named_root, TAPE_RUNS).map_err(|e| Error::Plan(e.to_string()))?;
            wanted.extend(memo::found_sources(cache, &phases::observed_source_digests())?.into_iter().flatten());
            let mut unique = std::collections::HashSet::new();
            wanted.retain(|&source| unique.insert(source));
            let frames = cache
                .tape_frames_with_hashes(&wanted, i64::from(tag), crate::code_rule_dsl::build_ids::grammar_version(), i64::from(crate::code_rule_dsl::tape::formats::stored_version()))
                .map_err(|e| Error::Plan(e.to_string()))?;
            if std::env::var_os("RERAIL_STATS_KEEP_TRACE").is_some() {
                eprintln!("rerail: tapes before the first wave: {} sources asked, {} tapes", wanted.len(), frames.len());
            }
            if !frames.is_empty() {
                crate::code_rule_dsl::logic::profile::decision("tapes read before the first wave (Q22)", || format!("{} tapes of {} sources, {:.1} MB", frames.len(), wanted.len(), frames.iter().map(|(_, _, f)| f.len()).sum::<usize>() as f64 / 1048576.0));
            }
            let _ = wave_tapes.set(frames.iter().map(|(s, _, f)| (*s, f.clone())).collect());
            let _ = wave_sources.set(frames.iter().map(|(s, h, _)| (*h, *s)).collect());
            by_text = frames.into_iter().map(|(source, hash, frame)| (hash, (source, frame))).collect();
            if embedded {
                let hosts: BTreeSet<u8> = docs
                    .iter()
                    .filter(|(_, p)| host(p))
                    .filter_map(|(_, p)| crate::code_rule_dsl::language::label_of_path(p).and_then(crate::code_rule_dsl::language::dialect_by_label).and_then(crate::code_rule_dsl::language::tape_tag))
                    .collect();
                for t in hosts {
                    let frames = cache
                        .tape_frames_with_hashes(&wanted, i64::from(t), crate::code_rule_dsl::build_ids::grammar_version(), i64::from(crate::code_rule_dsl::tape::formats::stored_version()))
                        .map_err(|e| Error::Plan(e.to_string()))?;
                    host_text.extend(frames.into_iter().map(|(source, hash, frame)| (hash, (source, frame))));
                }
            }
            // The texts the rules parse in other grammars (decision 0431 R6): the tags the program's requests name, or
            // every tag where a request's grammar is not a constant. The run's own are `by_text`'s.
            let (gv, fv) = (crate::code_rule_dsl::build_ids::grammar_version(), i64::from(crate::code_rule_dsl::tape::formats::stored_version()));
            // A program that parses inside its fixpoint (decision 0431 §8) names its grammars in its own requests.
            let tags = if parsing { guests::grammar_tags(&prepared_placed.v) } else { Some(BTreeSet::new()) };
            let found: Vec<(crate::content_store::SourceId, crate::content_store::HashKey, i64, crate::content_store::TapeFrame)> = match tags {
                Some(tags) => {
                    let mut all = Vec::new();
                    for t in tags.into_iter().filter(|&t| t != i64::from(tag)) {
                        all.extend(cache.tape_frames_with_hashes(&wanted, t, gv, fv).map_err(|e| Error::Plan(e.to_string()))?.into_iter().map(|(s, h, f)| (s, h, t, f)));
                    }
                    all
                }
                None => cache.tape_frames_any_grammar(&wanted, gv, fv).map_err(|e| Error::Plan(e.to_string()))?.into_iter().filter(|(_, _, t, _)| *t != i64::from(tag)).collect(),
            };
            value_frames = found.into_iter().map(|(source, hash, t, frame)| ((hash, t), (source, frame))).collect();
        }
    }
    let guest_parses = guests::Parses::new(tapes.as_ref().map(|cache| guests::ValueStore { cache, run_tag, by_text: &by_text, others: value_frames, late: &late_sources }));
    // The roots its requests may read, watched before the first wave (`World::watch`): a `World` made inside the
    // fixpoint would otherwise read the observer's store there (decision 0104; Q150).
    if loading.is_some() {
        world::World::watch(root, head);
    }
    let mut waves = Some(crate::code_rule_dsl::logic::profile::waves());
    // A file's memo entry when the run is memoised and the memo has it, else its document, built. An entry keeps
    // no base rows: the cross part reads them off the corpus batch (decision 0458).
    // And an asked phase's held relations, which a later round's partial hits read (decision 0705).
    let memo_rows: BTreeSet<String> = split.exports.iter().cloned().chain(asked_held_rels.iter().cloned()).collect();
    let memo_row_needed = |r: &str| r == OWN_DOCS || r == memo::COVERED || memo_rows.contains(r)
        || (memo_tree_stats && (r == OWN_KINDS || r == OWN_EDGES || r == OWN_FIELDS || r.starts_with(OWN_POSTINGS)));
    crate::code_rule_dsl::logic::profile::decision("memo consumer projection", || format!(
        "{} demanded relations; tree distributions {}", memo_rows.len(), if memo_tree_stats { "retained" } else { "omitted" }));
    let has_counts = |e: &memo::Entry| e.rows.contains_key(OWN_DOCS);
    // The relations an entry does not hold under their identities now (decision 0225 §2): a rule's edit reached them.
    let missing_of = |e: &memo::Entry, path: &str| -> BTreeSet<String> {
        let covered = memo::covered(e);
        ids_for(path, e).iter().filter(|(_, id)| !covered.contains(&memo::covered_words(id))).map(|(r, _)| r.clone()).collect()
    };
    // Allocation-free fast completeness check for memo hits using a batch-interned path atom.
    let is_complete_atom = |e: &memo::Entry, atom: i64| -> bool {
        let covered = memo::covered(e);
        let ids = ids_of_atom(atom);
        if stage_digests.is_empty() {
            ids.values().all(|id| covered.contains(&memo::covered_words(id)))
        } else {
            stage_digests.identities(&ids, e).values().all(|id| covered.contains(&memo::covered_words(id)))
        }
    };
    // A window's files resolved together: as found before the first wave, or (a load's) looked up now. A hit's
    // entry is decoded here; a miss's file is read here, and is a new content if it changed since it was found.
    /// A file to build: its text, its content as the memo knows it, the text's digest and its tape, when they are
    /// known.
    struct Unbuilt {
        text: std::sync::Arc<crate::code_rule_dsl::tape::Text>,
        content: Option<memo::Content>,
        digest: Option<[u8; 32]>,
        tape: Option<crate::content_store::TapeFrame>,
        /// Its entry, when it holds some of the relations (`missing_of`): the file is built and its chunk derives the
        /// others (decision 0225 §2).
        partial: Option<memo::Entry>,
    }
    type Resolved = (Option<memo::Content>, std::result::Result<memo::Entry, Unbuilt>);
    let resolve = |window: &[(i64, String, Option<Arc<str>>)]| -> Result<Vec<Option<Resolved>>> {
        let _parse = crate::code_rule_dsl::logic::profile::span(|| "worker parse".into());
        let mut taken: Vec<Option<Before>> = {
            let mut before = before.lock();
            window.iter().map(|(_, p, _)| before.remove(p)).collect()
        };
        let late: Vector<usize> = (0..window.len()).filter(|i| taken[*i].is_none()).collect();
        if !late.is_empty() {
            let asked: Vec<(i64, String, Option<Arc<str>>)> = late.iter().map(|i| window[*i].clone()).collect();
            if std::env::var_os("RERAIL_STATS_KEEP_TRACE").is_some() {
                eprintln!("statkeep looked up in the waves: {} of {} ({})", asked.len(), window.len(), asked.first().map_or("", |a| a.1.as_str()));
            }
            for (i, b) in late.into_iter().zip(look_up(&asked, true)?) {
                taken[i] = Some(b);
            }
        }
        // Batch-intern window paths once when per-file settings are active, avoiding per-file atom-table lock acquisitions.
        let path_atoms: Vec<i64> = if memoised && !settings_scopes.is_empty() {
            let refs: Vec<&str> = window.iter().map(|(_, p, _)| p.as_str()).collect();
            store.intern_atoms(&refs).map(|v| v.into_iter().map(i64::from).collect()).unwrap_or_else(|_| vec![i64::MIN; window.len()])
        } else {
            vec![i64::MIN; window.len()]
        };
        let resolve_one = |(i, b): (usize, Before)| -> Result<(Option<Resolved>, Option<(String, (memo::Content, i64, memo::Found))>)> {
            let (d, path, _) = &window[i];
            let atom = path_atoms[i];
            // An unchanged file on the kept route: its outputs, its rows the kept inputs' (decision 0117 step 1).
            if let (true, true, Some(found), Some(content)) = (memoised, b.outputs, b.found.as_ref(), b.content) {
                let _decode = crate::code_rule_dsl::logic::profile::span(|| "memo decode: the outputs".into());
                // Check `r:own:covered` and `StageDigests` probes directly on the mapped image without decoding
                // `o:rr_probe_*` into `output::Rows`, and decode only `OWN_DOCS`, `GUESTS`, `call_reads`,
                // non-probe outputs, and (when demanded) tree distributions.
                let keep_r = |r: &str| r == OWN_DOCS || r == memo::GUESTS
                    || (memo_tree_stats && (r == OWN_KINDS || r == OWN_EDGES || r == OWN_FIELDS || r.starts_with(OWN_POSTINGS)))
                    || call_reads.contains(r);
                let keep_out = |o: &str| !phases::is_probe(o);
                let ids = ids_of_atom(atom);
                if let Some(entry) = found.projected_outputs_if_complete(*d, &keep_r, &keep_out, &ids, &stage_digests).map_err(|e| Error::Plan(e.to_string()))? {
                    return Ok((Some((b.content, Ok(entry))), Some((path.clone(), (content, *d, found.clone())))));
                }
            }
            // A file evaluated again whose entry is found (a rule's edit reached some of its relations, or all):
            // its matchers' roots, read for themselves alone (`matcher_roots`).
            if let (true, Some(found)) = (memoised && syntax::matcher_roots::saved(), b.found.as_ref()) {
                let _decode = crate::code_rule_dsl::logic::profile::span(|| "memo decode: the matchers' roots".into());
                if let Some(e) = found.projected(*d, &|r| r == syntax::matcher_roots::ROOTS).map_err(|e| Error::Plan(e.to_string()))?
                    && let Some((1, rows)) = e.rows.get(syntax::matcher_roots::ROOTS)
                {
                    syntax::matcher_roots::load(path, rows);
                }
            }
            let mut partial = None;
            // A file on the kept route whose outputs missed (one reading a setting at its own path that changed,
            // an asked phase's next round) is looked at whole: its entry may hold the other relations, and a
            // partial hit derives only those it misses (decision 0225 §2). Its `Found` is the one a whole lookup
            // gives (`Memo::found_outputs_all`).
            if let (true, Some(found)) = (memoised, b.found) {
                let _decode = crate::code_rule_dsl::logic::profile::span(|| "memo decode".into());
                let entry = found.projected(*d, &memo_row_needed).map_err(|e| Error::Plan(e.to_string()))?;
                if std::env::var_os("RERAIL_STATS_KEEP_TRACE").is_some() && entry.as_ref().is_some_and(|e| !has_counts(e)) {
                    eprintln!("rerail: memo entry of {path} unused: it holds no tree counts");
                }
                match entry {
                    Some(entry) if has_counts(&entry) && is_complete_atom(&entry, atom) => return Ok((Some((b.content, Ok(entry))), None)),
                    Some(entry) if missing_of(&entry, path).len() < memo_ids.len() => partial = Some(entry),
                    // Found, and built again whole: why, for the profile (a partial hit derives only what is missing).
                    other => crate::code_rule_dsl::logic::profile::decision("per-file memo: an entry found and built again whole", || match &other {
                        Some(e) if !has_counts(e) && missing_of(e, path).is_empty() => "it holds no tree counts".to_owned(),
                        Some(e) => format!("all {} relations missing: {:?}", memo_ids.len(), missing_of(e, path)),
                        None => "its projection held none of the relations".to_owned(),
                    }),
                }
            }
            let (text, content, digest, tape) = match b.text {
                Some(text) => (text, b.content, b.digest, b.tape),
                None => {
                    let _read = crate::code_rule_dsl::logic::profile::span(|| "read".into());
                    // Held from the run's digests (decision 0300), as of the stat it was read at.
                    let held = source_texts.text(&root.join(path), true);
                    // Read straight into its home: a slab's room where a device reads sources (decision 0353 step 7).
                    let text = match held.map_or_else(|| crate::code_rule_dsl::tape::placed::read_text(&root.join(path)).map(std::sync::Arc::new), Ok) {
                        Ok(text) => text,
                        // A text file that is not UTF-8 (an image, an archive) is no document.
                        Err(e) if e.kind() == std::io::ErrorKind::InvalidData && text_document(root, path, label) => return Ok((None, None)),
                        Err(e) => return Err(Error::Plan(format!("{path}: {e}"))),
                    };
                    crate::code_rule_dsl::logic::profile::work(crate::code_rule_dsl::logic::profile::Unit::Byte, text.len() as u64);
                    let now = if looking { crate::git_workspace::snapshot::file_stat(root.join(path)) } else { None };
                    if crate::git_workspace::snapshot::contains(&root.join(path)) || (now.is_some() && now == b.stat) {
                        (text, b.content, b.digest, b.tape)
                    } else {
                        // Changed since it was found: a new content, by this text's digest.
                        use sha2::{Digest as _, Sha256};
                        let d: [u8; 32] = Sha256::digest(text.as_bytes()).into();
                        let content = match memo {
                            Some(memo::Memo::Stored(_)) if looking => Some(memo::Content::Unstored(d)),
                            _ => None,
                        };
                        (text, content, Some(d), None)
                    }
                }
            };
            // A partial entry is of the content it was found for: a file changed since is a miss.
            let partial = partial.filter(|_| content == b.content);
            Ok((Some((content, Err(Unbuilt { text, content, digest, tape, partial }))), None))
        };
        let ready: Vec<Before> = taken.into_iter().map(|b| b.expect("every file looked up")).collect();
        let pairs: Vec<_> = if ready.len() >= 16 {
            use rayon::prelude::*;
            crate::code_rule_dsl::logic::profile::on_cores(|| ready.into_par_iter().enumerate().carried().map(resolve_one).collect::<Result<Vec<_>>>())?
        } else {
            ready.into_iter().enumerate().map(resolve_one).collect::<Result<Vec<_>>>()?
        };
        let mut out = Vec::with_capacity(pairs.len());
        let mut hits_batch = Vec::new();
        for (res, hit) in pairs {
            out.push(res);
            if let Some(h) = hit {
                hits_batch.push(h);
            }
        }
        if !hits_batch.is_empty() {
            let mut kh = kept_hits.lock();
            kh.extend(hits_batch);
        }
        Ok(out)
    };
    // The matchers a chunk runs (decision 0106). A chunk's documents keep their tapes for them, and for a program that
    // reads W's values, f-string trees or string annotations (`syntax::taped`).
    // A matcher whose relation only the rules the program's cut left out read (decision 0734: the stage's run derived
    // what they make, and the program reads it from the stage's entries) is not run again: the stage's ran it.
    let cut_matchers: Vec<(String, String, Vec<String>)>;
    if let Some(sh) = &stage_shared {
        sh.inner.lock().matchers = matchers.iter().map(|(_, text, _)| text.clone()).collect();
    }
    let matchers: &[(String, String, Vec<String>)] = if shared_taken.is_empty() {
        matchers
    } else {
        let reads_of = |v: &crate::code_rule_dsl::logic::program_image::Version| -> BTreeSet<String> { v.rules().flat_map(|r| r.reads().map(|a| v.rel_name(a.rel()).to_owned()).collect::<Vec<_>>()).collect() };
        let (before, after, across) = (reads_of(&local_v), reads_of(&local.version), reads_of(&cross.version));
        cut_matchers = matchers.iter().filter(|(rel, _, _)| !before.contains(rel) || after.contains(rel) || across.contains(rel)).cloned().collect();
        crate::code_rule_dsl::logic::profile::decision("ast matchers the stage ran for the program (decision 0734)", || {
            let stage: BTreeSet<String> = read_shared.iter().flat_map(|sh| sh.inner.lock().matchers.clone()).collect();
            let again: Vec<&str> = cut_matchers.iter().filter(|(_, text, _)| stage.contains(text)).map(|(rel, _, _)| rel.as_str()).collect();
            format!("{} of {} not run again; of the {} run, {} the stage ran too: {}", matchers.len() - cut_matchers.len(), matchers.len(), cut_matchers.len(), again.len(), again.join(", "))
        });
        &cut_matchers
    };
    let demand = { let _s = crate::code_rule_dsl::logic::profile::span(|| "the matchers' demand by roots".into()); matchers::demanded_by_roots(source, matchers) };
    let narrowed = demand.iter().filter(|by| by.is_some()).count();
    if narrowed > 0 {
        crate::code_rule_dsl::logic::profile::decision("ast matchers bound only at other matchers' roots (decision 0459)", || {
            demand.iter().zip(matchers.iter()).filter_map(|(by, (rel, _, _))| Some(format!("{rel} by {}", by.as_ref()?.iter().map(|k| matchers[*k].0.as_str()).collect::<Vec<_>>().join("+")))).collect::<Vec<_>>().join(", ")
        });
    }
    let chunk_matchers = { let _s = crate::code_rule_dsl::logic::profile::span(|| "the chunks' matchers, compiled".into()); matchers::compiled(matchers, &demand, &ProgramFields::policies(head)).map_err(Error::Plan)? };
    let keep_tapes = !chunk_matchers.is_empty() || read.iter().any(|rel| syntax::taped(rel)) || w_graph.is_some();
    if !chunk_matchers.is_empty() {
        crate::code_rule_dsl::logic::profile::decision("ast matchers (decision 0106)", || format!("{} matchers run by the transducer over each chunk's tapes", chunk_matchers.len()));
    }
    // The partial hits' entries (`Unbuilt::partial`), by document key, until their chunk takes them.
    let partials: parking_lot::Mutex<HashMap<i64, memo::Entry>> = parking_lot::Mutex::new(HashMap::new());
    // Every document built this run (a miss or a partial hit): its rows of each export are this run's, those none of
    // its rows name too (`patch_owners`' evaluated owners).
    let built_docs: parking_lot::Mutex<rustc_hash::FxHashSet<i64>> = Default::default();
    let partial_hits = std::sync::atomic::AtomicUsize::new(0);
    let partial_rules = std::sync::atomic::AtomicUsize::new(0);
    let guests_unseen = std::sync::atomic::AtomicUsize::new(0);
    let programs_counted = (std::sync::atomic::AtomicUsize::new(0), std::sync::atomic::AtomicUsize::new(0));
    let values_admitted = std::sync::atomic::AtomicUsize::new(0);
    // A stage's held relations a guest's rows may reach, made once, the held set being fixed before the chunks: each
    // one with a node column (a guest's rows name its nodes), its location, its node columns, its words in an entry's
    // note (`memo::GUESTS`), and whether an entry the run keeps or a hit's found its rows reaching a guest. Those found
    // are not held for the program, at the run's end.
    struct GuestRel {
        name: String,
        at: usize,
        nodes: Vec<usize>,
        words: [i64; 2],
        found: std::sync::atomic::AtomicBool,
    }
    let guest_table: Vec<GuestRel> = stage_shared.as_ref().map_or_else(Vec::new, |sh| {
        sh.inner.lock().held.keys().filter_map(|rel| {
            let at = split.locations.get(rel).and_then(|l| l.first().copied())?;
            let nodes: Vec<usize> = pf.types(rel).iter().enumerate().filter(|(_, t)| **t == "node").map(|(c, _)| c).collect();
            (!nodes.is_empty()).then(|| GuestRel { name: rel.clone(), at, nodes, words: memo::guest_words(rel), found: Default::default() })
        }).collect()
    });
    let guest_by_words: HashMap<[i64; 2], &GuestRel> = guest_table.iter().map(|g| (g.words, g)).collect();
    // The words of the relations of `e`, document `d`'s entry, a guest's rows reach, each noted for the run's end.
    let note_guests = |e: &memo::Entry, d: i64| -> Vector<i64> {
        let mut words = Vector::new();
        for g in guest_table.iter().filter(|g| guest_rows(e, &g.name, d, g.at, &g.nodes)) {
            g.found.store(true, std::sync::atomic::Ordering::Relaxed);
            words.extend(g.words);
        }
        words
    };
    // A hit's: those its entry noted when it was made (`memo::GUESTS`), its other rows not decoded here.
    let note_hit_guests = |e: &memo::Entry| {
        let Some((_, words)) = e.rows.get(memo::GUESTS) else { return };
        for w in words.as_chunks::<2>().0 {
            if let Some(g) = guest_by_words.get(w) {
                g.found.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        }
    };
    // The strings asked as tape values, by grammar (decision 0597 rule 8's measure): values made (one per text in a
    // chunk), places added to a value made before in the chunk, and the texts' digests over the run. A text made in
    // several chunks is made, and its context's strata run, once in each.
    let tape_texts: parking_lot::Mutex<BTreeMap<String, (usize, usize, std::collections::HashSet<[u8; 32]>)>> = Default::default();
    // The file-local program pruned to each set of relations partial hits miss (`cone_of`), made once a run.
    let cones: parking_lot::Mutex<HashMap<BTreeSet<String>, Arc<lower::Lowered>>> = parking_lot::Mutex::new(HashMap::new());
    // A file's facts and tape, built once for the run's paths of one text and grammar (a host file's own grammar is
    // its path's): the paths that share them take them. The durable store keys them by the full tape key.
    type BuiltSource = (Arc<core::Facts>, Option<crate::code_rule_dsl::tape::TapeDoc>);
    let built_sources = crate::content_store::working_set::WorkingSet::default();
    let claims: [parking_lot::Mutex<()>; 64] = std::array::from_fn(|_| parking_lot::Mutex::new(()));
    let build_doc = |d: &i64, path: &String, module: Option<Arc<str>>, unbuilt: Unbuilt| -> Result<(Option<memo::Content>, Option<[u8; 32]>, syntax::Document)> {
        let Unbuilt { text: source, content: source_id, digest, tape, partial } = unbuilt;
        // The content's digest, which names its memo entry: the writer is given it, not left to read it (decision 0104).
        // A stored source the stat index knew was not hashed to look it up: its text, in hand, is hashed here.
        let digest = match (digest, source_id) {
            (None, Some(memo::Content::Stored(_))) => {
                use sha2::{Digest as _, Sha256};
                Some(Sha256::digest(source.as_bytes()).into())
            }
            (d, _) => d,
        };
        let content_digest = digest;
        built_docs.lock().insert(*d);
        if let Some(entry) = partial {
            partials.lock().insert(*d, entry);
            partial_hits.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        let _build = crate::code_rule_dsl::logic::profile::span(|| "tree-sitter and facts".into());
        // Its own work: the file's input made from its source (the build's parts charge their own).
        crate::code_rule_dsl::logic::profile::work(crate::code_rule_dsl::logic::profile::Unit::Byte, source.len() as u64);
        // A file of no grammar is here because `.scope text` reads it (`scoped`): text only, no tree, its lines W's
        // for a file of no language (`core::text`).
        if text_document(root, path, label) && !host(path) {
            let facts = Arc::new(core::text(source));
            let digest = core::digest(&facts);
            return Ok((source_id, content_digest, syntax::Document { key: *d as u32, path: path.clone(), core: format!("/c#core:{path}"), digest, facts, guest: None, module, tape: None, unpackaged: unpackaged.contains(path) }));
        }
        let own = if host(path) { crate::code_rule_dsl::language::label_of_path(path).unwrap_or(label) } else { label };
        let file = core::Source { language: own.to_owned(), source };
        let source_digest = digest.unwrap_or_else(|| {
            use sha2::{Digest as _, Sha256};
            Sha256::digest(file.source.as_bytes()).into()
        });
        // A claim spans the lookup and construction: another path of the same text and grammar takes the built facts,
        // even before the wave's writer publishes the tape.
        let shared: [u8; 32] = {
            use sha2::{Digest as _, Sha256};
            let mut key = Sha256::new();
            key.update(source_digest);
            key.update(own.as_bytes());
            key.finalize().into()
        };
        let held = {
            let _claim = claims[usize::from(shared[0]) % claims.len()].lock();
            if let Some(held) = built_sources.tape(shared) {
                held.downcast::<BuiltSource>().expect("the corpus's built source")
            } else {
                // Tapes kept across runs where the run has the persistent store (`tape_cache`).
                let (built, tape) = match &tapes {
                    // In the waves no SQL is read or written (decision 0104): the tape was found before the first wave, or
                    // the file is parsed and its source and tape are the writer's, behind the run; the manifest names the
                    // sources it stores (`late_sources`).
                    Some(cache) => {
                        // Else by its text and grammar, among the root's last runs' tapes (Q22): a file whose content the
                        // run has no source id for (no memo, or one named by digest in a wave). Its source is named in the
                        // manifest.
                        let tape = match tape {
                            Some(t) => Some(t),
                            None => {
                                let held = if host(path) { &host_text } else { &by_text }.get(&crate::content_store::HashKey::from_sha256_digest(source_digest));
                                if let Some((source, _)) = held {
                                    late_sources.lock().expect("the late sources").push(*source);
                                }
                                held.map(|(_, f)| f.clone())
                            }
                        };
                        if tape.is_some() { &file_tapes.0 } else { &file_tapes.1 }.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        core::build_in_wave_with_tape(&file, cache, Some(source_digest), tape.as_ref(), true, keep_tapes)
                    }
                    None => core::build_with_tape(&file, keep_tapes),
                }
                .map_err(|e| Error::Plan(format!("{path}: {e:?}")))?;
                let Built::Facts(facts) = built else { return Err(Error::Plan(format!("{path} did not parse"))) };
                let bytes = facts.tape_bytes() + facts.source.len() + std::mem::size_of::<BuiltSource>();
                let result = Arc::new((Arc::new(facts), tape));
                built_sources.put_tape(shared, result.clone(), bytes);
                result
            }
        };
        let (facts, tape) = held.as_ref();
        let tape = tape.as_ref();
        if let Some(w) = &w_graph
            && own == "python"
        {
            let doc = tape.ok_or_else(|| Error::Plan(format!("{path}: no tape for W's reference graph")))?;
            w.add(path, &file.source, facts, doc)?;
        }
        // The tape, in the file's context: kept only for a program that reads W's values, f-string trees or string
        // annotations off it, or runs matchers over it (decision 0106).
        let tape = tape.cloned().map(|doc| (doc, Arc::new(file) as Arc<dyn crate::code_rule_dsl::facts::core::SourceFile>));
        let digest_span = crate::code_rule_dsl::logic::profile::span(|| "digest".into());
        let digest = core::digest(facts);
        drop(digest_span);
        Ok((source_id, content_digest, syntax::Document { key: *d as u32, path: path.clone(), core: format!("/c#core:{path}"), digest, facts: Arc::clone(facts), guest: None, module, tape, unpackaged: unpackaged.contains(path) }))
    };
    // Files resolved a window at a time (`resolve`), each window decoded in parallel across the pool so large
    // warm/incremental corpora saturate all cores instead of serializing 256 files at a time.
    const WINDOW: usize = 1024;
    let resolver = parking_lot::Mutex::new(resolve);

    // A document: a memo hit, or built from its source; `None` for a file that is no document.
    type Made = Result<Option<(Option<memo::Content>, std::result::Result<memo::Entry, (syntax::Document, Option<[u8; 32]>)>)>>;
    // A chunk's sources, and where its fixpoint parses the grower its values are admitted with (decision 0431 §8).
    type Sources = (Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)>, Option<syntax::Grower>);
    // A chunk's documents, hits and kept documents while it is projected.
    type Cutting = (usize, Vec<(i64, String, Option<memo::Content>, u64, usize, Option<[u8; 32]>)>, Vec<(String, memo::Entry, Option<memo::Content>, Option<Arc<str>>)>, Vec<syntax::Document>);
    let build = |docs: &Docs, i: usize| -> Made {
        // A window that failed resolves none of its files: its first holds the error, which ends the builder.
        let resolved = docs.resolved.lock().remove(&i).ok_or_else(|| Error::Plan("a file of a window that failed".to_owned()))?;
        let Some((content, outcome)) = resolved else { return Ok(None) };
        let (d, path, module) = &docs.asked[i];
        match outcome {
            Ok(entry) => Ok(Some((content, Ok(entry)))),
            Err(u) => {
                // A memo miss: the document's file-local part is evaluated again (`RERAIL_WARM`).
                if memoised {
                    crate::code_rule_dsl::logic::profile::warm_fault("a document missed the memo", || path.clone());
                }
                build_doc(d, path, module.clone(), u).map(|(c, digest, doc)| Some((c, Err((doc, digest)))))
            }
        }
    };
    // A chunk of partial hits' projection (decision 0225 §2): the relations its cone's rules read, and those the
    // run takes from every chunk (the base rows the cross-file part reads, the tree counts' constants and nodes, the
    // text tests' columns where the cone reads a test); none of the rest is made for its files.
    let cone_projections: parking_lot::Mutex<HashMap<BTreeSet<String>, Arc<syntax::Projection>>> = parking_lot::Mutex::new(HashMap::new());
    let cone_projection = |wanted: &BTreeSet<String>| -> Arc<syntax::Projection> {
        if let Some(p) = cone_projections.lock().get(wanted) {
            return Arc::clone(p);
        }
        let program = Arc::clone(cones.lock().entry(wanted.clone()).or_insert_with(|| Arc::new(wanted_cone(&local, wanted, &asked_bounds))));
        let v = &program.version;
        let mut reads: BTreeSet<String> = v.rules().flat_map(|r| r.reads().map(|a| v.rel_name(a.rel()).to_owned())).collect();
        // Not the cross part's base relations (`stored`): it reads them off the corpus batch (decision 0458), so they
        // are not made for the chunk's files. (Nor the text relations for a text test's rows: no entry keeps those.)
        reads.extend(constants.keys().map(|(r, _)| r.clone()));
        reads.extend(["node", "child", "doc"].map(str::to_owned));
        let mut narrowed = projection.clone();
        let derived = &narrowed.derived;
        narrowed.reads = Some(reads.into_iter().filter(|r| !derived.contains(r) && projection.reads.as_ref().is_none_or(|all| all.contains(r))).collect());
        let narrowed = Arc::new(narrowed);
        cone_projections.lock().insert(wanted.clone(), Arc::clone(&narrowed));
        narrowed
    };
    // What the program sees of guests (`guests::guests_seen`), every part of it: a file's programs it cannot see are not
    // made.
    let local_seen = { let _s = crate::code_rule_dsl::logic::profile::span(|| "the guests the local part sees".into()); guests::guests_seen(&prepared_placed.v).max(guests::guests_seen(&local.version)) };
    // A chunk keeps its documents where its rules read guests: its fixpoint's parses, or a guest relation
    // its rules read (a file's programs are made with the batch, and the memo files their rows by their files).
    // And where the cross part reads base relations: they are read off every file's document (decision 0458).
    // Under `.embedded on` too: the files' programs in the run's language are what it reads (decision 0470 step 2).
    let keep_docs = !stored.is_empty() || parsing || local_seen == guests::Seen::All || embedded;
    // A chunk's projection, and the programs its files hold (made with it), for the documents it keeps.
    let project = |mut docs: Vec<syntax::Document>| -> (Result<(Sources, Vec<syntax::Document>)>, (f64, f64)) {
        let from = thread_usage();
        // A test's chunk that fails (Q224): one holding a document of this file name.
        #[cfg(any(test, feature = "test-hooks"))]
        if docs.iter().any(|d| d.path.ends_with(FAILS_ITS_CHUNK)) {
            // Late, so that the cone posts the requests an earlier answer led to before this one's error is read.
            std::thread::sleep(std::time::Duration::from_millis(300));
            return (Err(Error::Plan(format!("{FAILS_ITS_CHUNK}: its chunk fails (a test's)"))), (0.0, 0.0));
        }
        let built = {
            let _batch = crate::code_rule_dsl::logic::profile::span(|| "worker batch".into());
            let coned = {
                let held = partials.lock();
                let keys: Vector<i64> = docs.iter().map(|d| i64::from(d.key)).collect();
                (!keys.is_empty() && keys.iter().all(|k| held.contains_key(k))).then(|| docs.iter().flat_map(|d| missing_of(&held[&i64::from(d.key)], &d.path)).collect::<BTreeSet<String>>())
            };
            // The programs each file's language declares it holds (decision 0431 §4, step 3), made from its tape at its
            // load: the batch is built once with them, and no round asks for them. A chunk of partial hits makes those
            // its cone can see.
            let seen = match &coned {
                Some(wanted) => guests::guests_seen(&Arc::clone(cones.lock().entry(wanted.clone()).or_insert_with(|| Arc::new(wanted_cone(&local, wanted, &asked_bounds)))).version),
                None => local_seen,
            };
            // A host file's text and tree were taken one after the other (`Builder::split`): the batch is in key order.
            if !docs.is_sorted_by_key(|d| d.key) {
                docs.sort_by_key(|d| d.key);
            }
            let programs = if keep_docs {
                let _programs = crate::code_rule_dsl::logic::profile::span(|| "the files' programs".into());
                let mut made = guests::Guests::new(label, projection.shape, Arc::clone(&guest_keys)).seeing(seen);
                // Documents projected before (a chunk projected again) hold theirs already.
                made.seed(&docs);
                let programs = made.programs(&docs);
                programs_counted.0.fetch_add(made.programs_read, std::sync::atomic::Ordering::Relaxed);
                programs_counted.1.fetch_add(made.programs_made, std::sync::atomic::Ordering::Relaxed);
                match programs {
                    Ok(programs) => programs,
                    Err(e) => return (Err(Error::Plan(e)), (0.0, 0.0)),
                }
            } else {
                Vec::new()
            };
            if !programs.is_empty() {
                // A batch's documents ascend by key (`Batch::doc` searches them so).
                docs.extend(programs.iter().cloned());
                docs.sort_by_key(|d| d.key);
            }
            let narrowed = coned.map(|wanted| cone_projection(&wanted));
            let projection = narrowed.as_deref().unwrap_or(&projection);
            if parsing {
                syntax::Grower::start(store, docs, sets, &chunk_matchers, &vocabulary, binding, projection, &HashMap::new()).map(|(s, g)| (s, Some(g)))
            } else {
                syntax::with_matchers(store, docs, sets, &chunk_matchers, &vocabulary, binding, projection, &HashMap::new()).map(|s| (s, None))
            }
            // Its documents made here, ahead of its evaluation, not inside its joins.
            .inspect(|(sources, _)| {
                if let Some(batch) = sources.iter().find_map(|(_, s)| s.python_batch()) {
                    batch.make_every();
                }
            })
            .map(|sources| (sources, programs))
            .map_err(|e| Error::Plan(e.to_string()))
        };
        let now = thread_usage();
        (built, (now.0 - from.0, now.1 - from.1))
    };
    /// A batch of documents the builder reads (the corpus's, then each load's): its files, its windows resolved so
    /// far (one at a time), and each document built and not yet taken.
    struct Docs {
        asked: Vec<(i64, String, Option<Arc<str>>)>,
        resolved: parking_lot::Mutex<BTreeMap<usize, Option<Resolved>>>,
        /// Files up to here are resolved; a window's job is running.
        resolved_to: std::sync::atomic::AtomicUsize,
        resolving: std::sync::atomic::AtomicBool,
        built: parking_lot::Mutex<BTreeMap<usize, Made>>,
    }
    /// A chunk cut, on its way to the main thread: handed on in the order cut, once its projection is done.
    enum Out {
        Ready(Box<Result<Chunk>>),
        Projecting(usize, Cutting),
    }
    /// The builder's own state: the batch it cuts, the next document it takes, what it has cut, and what waits for
    /// the main thread (one message, as a channel of one).
    struct Cut {
        docs_in: std::sync::mpsc::Receiver<Vec<(i64, String, Option<Arc<str>>)>>,
        docs: Option<Arc<Docs>>,
        next: usize,
        spawned: usize,
        pending: Vec<syntax::Document>,
        pending_docs: Vec<(i64, String, Option<memo::Content>, u64, usize, Option<[u8; 32]>)>,
        hits: Vec<(String, memo::Entry, Option<memo::Content>, Option<Arc<str>>)>,
        pending_nodes: usize,
        /// Whether the documents pending are partial hits (decision 0225 §2), or misses; `None` while none is.
        pending_partial: Option<bool>,
        out: std::collections::VecDeque<Out>,
        posted: usize,
        handed: std::collections::VecDeque<Result<Option<Chunk>>>,
        /// A document failed: its error is the batch's last message, and the builder ends.
        failed: bool,
        /// No batch will come: the builder has ended.
        ended: bool,
        /// A chunk or the memo's hits have been handed on: a corpus with no document hands on one empty chunk.
        sent: bool,
        read_sources: Vec<crate::content_store::SourceId>,
        /// The contents read that are named by their digests (`memo::named_digests`).
        read_unstored: Vector<[u8; 32]>,
        parse: (f64, f64),
        batch: (f64, f64),
    }
    impl Cut {
        /// A document's content, for the run's manifest: its source, or its digest where the store was not asked.
        fn read(&mut self, content: Option<memo::Content>) {
            match content {
                Some(memo::Content::Stored(id)) => self.read_sources.push(id),
                Some(memo::Content::Unstored(d)) => self.read_unstored.push(d),
                None => {}
            }
        }
    }
    /// The chunk builder (decision 0100 §12): no thread of its own. Each window's files are resolved, each document
    /// built, and each chunk projected, as a job on the machine's pool; whichever job ends, or the main thread when it asks
    /// for a chunk, advances the builder: the documents taken in order and cut into chunks, handed on as cut.
    struct Builder<'a, B, P, R> {
        cut: parking_lot::Mutex<Cut>,
        /// Something may have changed since the builder last advanced (a job ended, or a chunk was taken).
        dirty: std::sync::atomic::AtomicBool,
        /// The main thread stopped (its error, or its end): nothing more is started.
        stopped: std::sync::atomic::AtomicBool,
        projected: parking_lot::Mutex<BTreeMap<usize, std::thread::Result<(Result<(Sources, Vec<syntax::Document>)>, (f64, f64))>>>,
        /// The documents' and windows' jobs' CPU: parse time.
        jobs_cpu: parking_lot::Mutex<(f64, f64)>,
        build_jobs: std::sync::atomic::AtomicUsize,
        ready_hits: std::sync::atomic::AtomicUsize,
        /// At most this many documents built ahead of the next taken, and chunks projected at once beside the one
        /// waiting for the main thread.
        ahead: usize,
        /// Chunks projected ahead at most: the chunks allowed at once (Q74), and one more.
        in_flight: &'a std::sync::atomic::AtomicUsize,
        /// Without the memo, two (the one evaluating and the next); with it, the allowed count's.
        fixed_in_flight: Option<usize>,
        resolve: &'a parking_lot::Mutex<R>,
        build: &'a B,
        project: &'a P,
        run_docs: &'a std::sync::Mutex<input_delta::Docs>,
        /// The chunks' sizes, by their order (Q314): a cut waits for its size.
        schedule: &'a parking_lot::Mutex<sizing::Schedule>,
        keep_docs: bool,
        /// A built document as the documents it is (decision 0512): a file read for its programs is its text and its
        /// tree, split as it is taken, so its chunk, the chunk's projection and the corpus batch hold the same two.
        split: &'a (dyn Fn(syntax::Document) -> Vec<syntax::Document> + Sync),
        /// Whether a document built is a partial hit (its entry held until its chunk takes it): a chunk holds partial
        /// hits alone or misses alone, as only a chunk of partial hits alone derives no more than their cone.
        partial: &'a (dyn Fn(i64) -> bool + Sync),
        doing: &'a crate::code_rule_dsl::logic::profile::Activity,
        /// Signals progress to the outer sequencer, which begins and files the chunks in order.
        bell: rerail_accel::exec::Bell,
    }
    impl<'a, B, P, R> Builder<'a, B, P, R>
    where
        B: Fn(&Docs, usize) -> Made + Sync,
        P: Fn(Vec<syntax::Document>) -> (Result<(Sources, Vec<syntax::Document>)>, (f64, f64)) + Sync,
        R: FnMut(&[(i64, String, Option<Arc<str>>)]) -> Result<Vec<Option<Resolved>>> + Send,
    {
        /// Advances the builder as far as it goes now. A caller that finds another advancing leaves it to them: they
        /// look again before they let go.
        fn advance<'s>(&'s self, jobs: &crate::threads::Jobs<'s, '_>)
        where
            'a: 's,
        {
            use std::sync::atomic::Ordering::SeqCst;
            self.dirty.store(true, SeqCst);
            while self.dirty.load(SeqCst) {
                let Some(mut c) = self.cut.try_lock() else { return };
                let mut moved = false;
                while self.dirty.swap(false, SeqCst) {
                    let from = thread_usage();
                    while self.step(&mut c, jobs) {
                        moved = true;
                    }
                    let now = thread_usage();
                    c.parse.0 += now.0 - from.0;
                    c.parse.1 += now.1 - from.1;
                }
                drop(c);
                // Rung only when a step changed something: the main thread's wait polls by `advance`, and a ring for
                // nothing woke it at once, every time (Bell::wait_as sleeps only when nothing rang): a wait of 33 s on
                // the device's first pipeline spun on its core for 17 s of CPU (2026-11-17), one of 280 s 263 s.
                if moved {
                    self.bell.ring();
                }
            }
        }

        /// An outer sequencer leaves parser jobs to the pool. Nested sequencers can occupy every
        /// worker simultaneously, so each helps the pool while waiting for its own chunk.
        fn main_wait<T>(&self, site: &'static str, poll: impl FnMut() -> Option<T>) -> T {
            // A timeline (dev, `RERAIL_TIMELINE`): what the main thread waits for, and for how long.
            let timeline = crate::code_rule_dsl::logic::profile::setting(|| std::env::var_os("RERAIL_TIMELINE").is_some());
            if timeline {
                crate::code_rule_dsl::logic::profile::timeline_mark(&format!("main waits: {site}"));
            }
            let got = if crate::threads::max() >= 2 && runs_under_way() <= 1 {
                self.bell.wait_as(site, poll)
            } else {
                rerail_accel::exec::help_until_as(site, poll)
            };
            if timeline {
                crate::code_rule_dsl::logic::profile::timeline_mark(&format!("main waited: {site}"));
            }
            got
        }

        /// The main thread's next message: a chunk, a batch's end (`None`) or an error; `Err` once the builder has
        /// ended. `None` when `file` holds first (the chunk at the front is evaluated): the main thread files it, as
        /// the builder may wait for the size its filing decides. [`Builder::main_wait`] lets nested callers advance
        /// queued document work.
        fn next<'s>(&'s self, jobs: &crate::threads::Jobs<'s, '_>, file: &dyn Fn() -> bool) -> Option<std::result::Result<Result<Option<Chunk>>, ()>>
        where
            'a: 's,
        {
            self.main_wait("the main thread: its next chunk", || {
                // A stopped builder (a chunk's error) steps no more, so nothing it holds will ever be handed on: it
                // has ended. A load asked after a load's chunk failed waited here for ever, the pool idle (Q224: the
                // cone posts its requests ahead of their answers, and the next was answered before the error was read).
                if self.stopped.load(std::sync::atomic::Ordering::Relaxed) {
                    return Some(Some(Err(())));
                }
                self.advance(jobs);
                let mut c = self.cut.lock();
                if let Some(r) = c.handed.pop_front() {
                    drop(c);
                    self.advance(jobs);
                    return Some(Some(Ok(r)));
                }
                if c.ended && c.out.is_empty() {
                    return Some(Some(Err(())));
                }
                drop(c);
                file().then_some(None)
            })
        }

        fn add(acc: &mut (f64, f64), from: (f64, f64)) {
            let now = thread_usage();
            acc.0 += now.0 - from.0;
            acc.1 += now.1 - from.1;
        }

        /// One step; whether it changed anything.
        fn step<'s>(&'s self, c: &mut Cut, jobs: &crate::threads::Jobs<'s, '_>) -> bool
        where
            'a: 's,
        {
            use std::sync::atomic::Ordering::{Acquire, Relaxed, Release};
            if self.stopped.load(Relaxed) {
                return false;
            }
            // Hand on what is ready at the front, in order: one message waits for the main thread at a time.
            let mut progress = false;
            while c.handed.is_empty() {
                match c.out.front() {
                    None => break,
                    Some(Out::Ready(_)) => {
                        let Some(Out::Ready(r)) = c.out.pop_front() else { unreachable!("the front is ready") };
                        c.handed.push_back((*r).map(Some));
                    }
                    Some(Out::Projecting(id, _)) => {
                        let Some(done) = self.projected.lock().remove(id) else { break };
                        let Some(Out::Projecting(_, (n, docs_of, hits_of, kept))) = c.out.pop_front() else { unreachable!("the front is projecting") };
                        c.handed.push_back(match done {
                            Ok((built, (user, sys))) => {
                                c.batch.0 += user;
                                c.batch.1 += sys;
                                // The programs the projection made are the chunk's documents too.
                                built.map(|(sources, programs)| {
                                    let mut kept = kept;
                                    if !kept.is_empty() {
                                        kept.extend(programs);
                                    }
                                    Some((n, sources, docs_of, hits_of, kept))
                                })
                            }
                            Err(_) => Err(Error::Plan("the chunk builder panicked".to_owned())),
                        });
                    }
                }
                progress = true;
            }
            if c.failed || c.ended {
                if c.failed && c.out.is_empty() {
                    c.ended = true;
                }
                return progress;
            }
            // A batch to cut: the next one sent; none until one is, and the builder ends when the channel closes.
            let Some(docs) = c.docs.clone() else {
                return match c.docs_in.try_recv() {
                    Ok(asked) => {
                        c.docs = Some(Arc::new(Docs { asked, resolved: Default::default(), resolved_to: 0.into(), resolving: false.into(), built: Default::default() }));
                        (c.next, c.spawned) = (0, 0);
                        true
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => progress,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        c.ended = true;
                        self.doing.set("done");
                        true
                    }
                };
            };
            let len = docs.asked.len();
            // Ready memo rows can be consumed before the resolver publishes its
            // new horizon. They need no job when that horizon becomes visible.
            c.spawned = c.spawned.max(c.next);
            let horizon = (c.next + self.ahead).min(len);
            // The next window, once the last is resolved, while a document within `ahead` needs it.
            let to = docs.resolved_to.load(Acquire);
            if to < horizon && !docs.resolving.swap(true, Acquire) {
                let docs = Arc::clone(&docs);
                jobs.spawn("a window of files resolved", move |jobs| {
                    let from = thread_usage();
                    let end = (to + WINDOW).min(docs.asked.len());
                    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (*self.resolve.lock())(&docs.asked[to..end]))).map_err(rerail_accel::exec::abort_over_budget);
                    Self::add(&mut self.jobs_cpu.lock(), from);
                    match r {
                        Ok(Ok(r)) => {
                            let (mut resolved, mut built) = (docs.resolved.lock(), docs.built.lock());
                            for (i, row) in (to..end).zip(r) {
                                match row {
                                    Some((content, Ok(entry))) => {
                                        self.ready_hits.fetch_add(1, Relaxed);
                                        built.insert(i, Ok(Some((content, Ok(entry)))));
                                    }
                                    None => { built.insert(i, Ok(None)); }
                                    miss => { resolved.insert(i, miss); }
                                }
                            }
                        }
                        Ok(Err(e)) => {
                            docs.built.lock().insert(to, Err(e));
                        }
                        Err(_) => {
                            docs.built.lock().insert(to, Err(Error::Plan("the chunk builder panicked".to_owned())));
                        }
                    }
                    docs.resolved_to.store(end, Release);
                    docs.resolving.store(false, Release);
                    self.advance(jobs);
                });
                progress = true;
            }
            // Each document within `ahead` whose window is resolved, built as a job: the longest first (by its
            // source's bytes; a memo hit is none). Other threads take a thread's jobs oldest first, and a wait takes
            // its own thread's newest: the long builds start soonest, on other threads, and a waiting thread runs the
            // short ones, so it is not held long past what it waits for (`rerail_accel::exec::waits`).
            let to = docs.resolved_to.load(Acquire);
            let mut ready: Vec<(usize, usize)> = {
                let (resolved, built) = (docs.resolved.lock(), docs.built.lock());
                (c.spawned..horizon.min(to).max(c.spawned))
                    .filter(|i| !built.contains_key(i))
                    .map(|i| (resolved.get(&i).and_then(Option::as_ref).map_or(0, |(_, r)| r.as_ref().err().map_or(0, |u| u.text.len())), i))
                    .collect()
            };
            c.spawned = c.spawned.max(horizon.min(to));
            ready.sort_by(|a, b| b.cmp(a));
            for (_, i) in ready {
                let docs = Arc::clone(&docs);
                self.build_jobs.fetch_add(1, Relaxed);
                jobs.spawn("a document built", move |jobs| {
                    let from = thread_usage();
                    let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (self.build)(&docs, i))).unwrap_or_else(|p| { rerail_accel::exec::abort_over_budget(p); Err(Error::Plan("the chunk builder panicked".to_owned())) });
                    Self::add(&mut self.jobs_cpu.lock(), from);
                    docs.built.lock().insert(i, made);
                    self.advance(jobs);
                });
                progress = true;
            }
            // The next document is taken unless the front of what is cut holds the builder: ready and waiting for the
            // main thread, or more than `in_flight` chunks projecting.
            let projecting = c.out.iter().filter(|o| matches!(o, Out::Projecting(..))).count();
            // Projected ahead of the main thread at most as many as evaluate at once (Q74): before a chunk is measured
            // that is one, so the chunks are not all cut to the probe's size, each a whole batch held.
            let in_flight = self.fixed_in_flight.unwrap_or_else(|| self.in_flight.load(std::sync::atomic::Ordering::Relaxed) + 1);
            let held = match c.out.front() {
                None => false,
                Some(Out::Ready(_)) => true,
                Some(Out::Projecting(id, _)) => projecting > in_flight || self.projected.lock().contains_key(id),
            };
            if held {
                self.doing.set(if matches!(c.out.front(), Some(Out::Projecting(..))) && projecting > in_flight { "wait for a chunk's projection" } else { "hand on (a chunk)" });
                return progress;
            }
            // The next chunk's size is decided by the chunks filed before it (Q314): until it is, no document is taken.
            if c.next < len && self.schedule.lock().next_size().is_none() {
                self.doing.set("wait for the next chunk's size");
                return progress;
            }
            if c.next < len {
                let Some(made) = docs.built.lock().remove(&c.next) else {
                    self.doing.set("parse");
                    return progress;
                };
                let i = c.next;
                c.next += 1;
                self.take(c, jobs, &docs, i, made);
                return true;
            }
            // A corpus with no document still runs, over empty base relations: its outputs are what the program
            // derives from none (no rows, for a rule that reads a document), not an error.
            if !c.sent {
                self.cut_chunk(c, jobs);
                return true;
            }
            // Every document taken: the batch ends once all it cut is handed on.
            if c.out.is_empty() && c.handed.is_empty() {
                c.handed.push_back(Ok(None));
                c.docs = None;
                return true;
            }
            progress
        }

        /// Takes document `i`: a hit, or a document for the next chunk, which is cut once it is large enough.
        fn take<'s>(&'s self, c: &mut Cut, jobs: &crate::threads::Jobs<'s, '_>, docs: &Docs, i: usize, made: Made)
        where
            'a: 's,
        {
            let last = i + 1 == docs.asked.len();
            let (d, path, module) = &docs.asked[i];
            match made {
                Ok(Some((source_id, Ok(entry)))) => {
                    c.read(source_id);
                    if let Some(content) = source_id {
                        self.run_docs.lock().expect("the run's documents").insert(path.clone(), (content, *d));
                    }
                    c.hits.push((path.clone(), entry, source_id, module.clone()));
                }
                Ok(Some((source_id, Err((doc, digest))))) => {
                    // A partial hit after misses, or a miss after partial hits, starts a chunk of its own: one chunk
                    // of the two derived every relation for every file in it (a moved definition's 25 unchanged
                    // files, partial hits, ran their whole file-local part beside the 2 changed).
                    let partial = (self.partial)(*d);
                    if c.pending_partial.is_some_and(|p| p != partial) && !c.pending.is_empty() {
                        self.cut_chunk(c, jobs);
                    }
                    c.pending_partial = Some(partial);
                    c.read(source_id);
                    if let Some(content) = source_id {
                        self.run_docs.lock().expect("the run's documents").insert(path.clone(), (content, *d));
                    }
                    c.pending_docs.push((*d, path.clone(), source_id, doc.facts.len() as u64, doc.facts.source.len(), digest));
                    for doc in (self.split)(doc) {
                        c.pending_nodes += doc.facts.len();
                        c.pending.push(doc);
                    }
                }
                Ok(None) => {}
                Err(e) => {
                    // The error is the last message: what was cut and not yet handed on is dropped.
                    c.out.clear();
                    c.out.push_back(Out::Ready(Box::new(Err(e))));
                    c.failed = true;
                    return;
                }
            }
            if c.pending.is_empty() {
                // Only hits so far: handed on in batches, and at the end.
                if !c.hits.is_empty() && (c.hits.len() >= 1024 || last) {
                    c.sent = true;
                    c.out.push_back(Out::Ready(Box::new(Ok((0, (Vec::new(), None), Vec::new(), std::mem::take(&mut c.hits), Vec::new())))));
                }
                return;
            }
            if c.pending_nodes < self.schedule.lock().next_size().unwrap_or(usize::MAX) && !last {
                return;
            }
            self.cut_chunk(c, jobs);
        }

        /// Cuts the documents pending into a chunk, projected as a job.
        fn cut_chunk<'s>(&'s self, c: &mut Cut, jobs: &crate::threads::Jobs<'s, '_>)
        where
            'a: 's,
        {
            c.sent = true;
            c.pending_partial = None;
            // A chunk whose rules ask for guests keeps its documents: the guests are made from them (decision 0055). So
            // does a chunk whose documents the corpus batch reads (decision 0458).
            let kept_docs = if self.keep_docs { c.pending.clone() } else { Vec::new() };
            let n = std::mem::take(&mut c.pending_nodes);
            // A chunk of documents is the schedule's next (its order is the filing's: the main thread files them so).
            if n > 0 {
                self.schedule.lock().cut();
            }
            let (docs_of, hits_of) = (std::mem::take(&mut c.pending_docs), std::mem::take(&mut c.hits));
            let pending = std::mem::take(&mut c.pending);
            let id = c.posted;
            c.posted += 1;
            jobs.spawn("a chunk projected", move |jobs| {
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (self.project)(pending))).map_err(rerail_accel::exec::abort_over_budget);
                self.projected.lock().insert(id, r);
                self.advance(jobs);
            });
            c.out.push_back(Out::Projecting(id, (n, docs_of, hits_of, kept_docs)));
        }

        /// Stops it: the main thread's error or end. Jobs running finish; nothing more starts.
        fn stop(&self) {
            self.stopped.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
    struct Stopper<'b>(&'b std::sync::atomic::AtomicBool);
    impl Drop for Stopper<'_> {
        fn drop(&mut self) {
            self.0.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
    let (chunks_at_once, plan_window) = (chunks_at_once(), plan_window());
    // The chunks' sizes (decision 0435 §4, Q314): the first `probe_nodes()`, each next decided from the chunks
    // filed before it in their order, by what their blocks wrote, against the limit less the run's count now; the
    // builder holds a cut until its size is decided, so every run cuts the same chunks. `RERAIL_RUN_MB` (a
    // measurement aid: "the memory line lifted") replaces the limit; `RERAIL_CHUNK_NODES` (another) sizes every chunk
    // after the first, whatever was measured (Q88).
    let size_limit = std::env::var("RERAIL_RUN_MB").ok().and_then(|v| v.parse::<usize>().ok()).map_or_else(rerail_accel::budget::limit, |mb| mb << 20);
    let start = rerail_accel::budget::written();
    crate::code_rule_dsl::logic::profile::decision("chunk size: the count at the chunks' start", || {
        let h = crate::code_rule_dsl::facts::rows::held();
        format!(
            "{} MB: the heap {} MB, host blocks {} MB (rows' blocks: a run's {} MB, sources' {} MB, kept rows' {} MB used), the pool's leases {} MB and idle {} MB, the ledger {} MB",
            start.total() >> 20, start.heap >> 20, start.host_blocks >> 20, h[0].1 >> 20, h[1].1 >> 20, h[2].1 >> 20, start.leased >> 20, start.idle >> 20, start.ledger >> 20
        )
    });
    let schedule = parking_lot::Mutex::new(sizing::Schedule::new(
        probe_nodes(),
        chunk_nodes,
        plan_window,
        chunks_at_once,
        size_limit,
        start.total(),
        // The corpus's files, whose nodes the chunks spread over those that evaluate at once (decision 0690).
        docs.len(),
        std::env::var("RERAIL_CHUNK_NODES").ok().and_then(|v| v.parse::<usize>().ok()).map(|n| n.clamp(1, chunk_nodes)),
    ));
    // The chunks begun, numbered in the order they are filed.
    let chunk_seq = std::cell::Cell::new(0usize);
    crate::code_rule_dsl::logic::profile::decision("chunks at once (decision 0254)", || format!("up to {chunks_at_once} chunks evaluate at once, each on a connection of its own, as many as the room holds at the size reached (Q74, decision 0435); the main thread files them in order"));
    // How many may be in flight now (Q74): one while chunks grow, then as many as the room holds at the size reached
    // (`sizing`, decision 0435 §4). The chunks in flight together stay within it: 8 chunks each sized to the whole
    // headroom took a cold run at 300 files to 2.3 GB.
    let at_once_allowed = std::sync::atomic::AtomicUsize::new(1);
    // A timeline (dev, `RERAIL_TIMELINE`): each chunk's size decided, and the room that set how many evaluate at once.
    // The filed chunks' blocks held at their ends, for the timeline: what of them is still held (`Kept::bytes`).
    let filed_kept: std::cell::RefCell<Vec<crate::code_rule_dsl::logic::native::setfix::Kept>> = Default::default();
    let sized_mark = |d: &sizing::Decided, (held, room): (usize, usize), m: &sizing::Measured, kept: Option<&crate::code_rule_dsl::logic::native::setfix::Kept>| {
        if crate::code_rule_dsl::logic::profile::setting(|| std::env::var_os("RERAIL_TIMELINE").is_some()) {
            let mut filed = filed_kept.borrow_mut();
            filed.extend(kept.cloned());
            let live = filed.iter().map(|k| k.bytes()).fold([0; 3], |a, b| [a[0] + b[0], a[1] + b[1], a[2] + b[2]]);
            let (once, resident, blocks) = crate::code_rule_dsl::logic::native::setfix::Kept::resident(&filed);
            crate::code_rule_dsl::logic::profile::timeline_mark(&format!(
                "sized chunk {} nodes {} at_once {} by {:?} per_node {:.0} room_left {} fit {} held {} room {} spread {:?} chunk_held {} chunk_bytes {} live_run {} live_source {} live_kept {} once {} resident {} blocks {}",
                d.chunk, d.nodes, d.at_once, d.by, d.per_node, d.room, d.fit, held, room, d.spread, m.held, m.bytes, live[0], live[1], live[2], once, resident, blocks
            ));
        }
    };
    let builders = crate::threads::max().max(2);
    // A file read for its programs is its text's document and its tree, a guest of it (decision 0512).
    let split_host = |d: syntax::Document| if guests::unsplit_host(&d, &host) { guests::file_and_tree(d, &guest_keys).to_vec() } else { vec![d] };
    drop(psec.take()); psec = Some(crate::code_rule_dsl::logic::profile::span(|| "the parse, before its waves: the builder".into()));
    let builder = Builder {
        cut: parking_lot::Mutex::new(Cut {
            docs_in,
            docs: None,
            next: 0,
            spawned: 0,
            pending: Vec::new(),
            pending_docs: Vec::new(),
            hits: Vec::new(),
            pending_nodes: 0,
            pending_partial: None,
            out: Default::default(),
            posted: 0,
            handed: Default::default(),
            failed: false,
            ended: false,
            sent: false,
            read_sources: Vec::new(),
            read_unstored: rerail_blocks::vector::Vector::new(),
            parse: (0.0, 0.0),
            batch: (0.0, 0.0),
        }),
        dirty: false.into(),
        stopped: false.into(),
        projected: Default::default(),
        jobs_cpu: Default::default(),
        build_jobs: 0.into(),
        ready_hits: 0.into(),
        ahead: builders * 8,
        // Beside the one waiting for the main thread, as many projecting as the chunks evaluating at once.
        in_flight: &at_once_allowed,
        fixed_in_flight: t.is_some().then_some(2),
        resolve: &resolver,
        build: &build,
        project: &project,
        partial: &|d| partials.lock().contains_key(&d),
        run_docs,
        schedule: &schedule,
        keep_docs,
        split: &split_host,
        doing: &worker_doing,
        bell: Default::default(),
    };
    let builder = &builder;
    // A chunk's evaluation, from what the main thread hands it (`Task`) to what it hands back (`Evaluated`): its
    // guests' rounds, its sources bound and measured, its file-local program run, and its exports' rows read out of
    // the engine, on the connection it is given. It reads only what the run made before the chunks (unchanged while
    // they run) and its own, and keeps the measurements made once per mix behind their locks: the main thread files
    // what it hands back, in the chunks' order (`process`'s `Finish`), so several chunks evaluate at once, each on a
    // connection of its own (decision 0254).
    struct Task {
        chunk_nodes_built: usize,
        sources: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)>,
        /// What its values are admitted with (decision 0431 §8), where its fixpoint parses.
        grower: Option<syntax::Grower>,
        documents: Vec<syntax::Document>,
        stats: super::Stats,
        mix: String,
        /// The relations a chunk of partial hits derives (decision 0225 §2).
        cone: Option<BTreeSet<String>>,
        /// The tape values its partial hits' files asked inside the fixpoint (`memo::VALUES`), in the order answered.
        asked_before: Vec<memo::Answered>,
        /// Its place in the order the chunks are filed, and its view of the run's plans (Q88).
        seq: usize,
        view: Option<Arc<crate::code_rule_dsl::logic::plan::ChunkView>>,
    }
    /// What the main thread files of a chunk once it is evaluated: its run's outcome, its guests' hosts and askers, its
    /// sources the memo attributes, the base totals it measured, and its exports' rows.
    struct Evaluated {
        got: Outcome,
        host_of: HashMap<i64, i64>,
        askers: HashMap<i64, Vector<i64>>,
        /// The requests the fixpoint answered with tape values (`memo::VALUES`), in the order answered.
        answered: Vec<memo::Answered>,
        totals_add: Vec<(String, usize, Vec<(String, i64, i64, i64, i64)>)>,
        export_rows: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)>,
        /// An asked phase's held relations' rows, for the entries alone (decision 0705): `None`, a relation not held.
        held_rows: Vec<(String, Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>>)>,
        /// A chunk of partial hits' rows of what a callable reads, those its cone derived (`calls::Held`).
        call_rows: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)>,
        /// Its exports' rows measured on its worker (`Totals::measure_rows`), their counts left to the main thread,
        /// which holds them: absorbed into the run's totals there, not measured on its thread.
        export_totals: Totals,
        /// The base relations the cross part reads, counted over its own files' rows (`chunk_base_count`; `None`:
        /// not countable here), and how many own files it counted.
        base_counts: Option<ChunkCounted>,
        /// Its documents, its guests' with them, for the corpus batch the cross part reads its base relations off
        /// (decision 0458); none where the cross part reads none.
        documents: Vec<syntax::Document>,
        /// Their projections as its batch made them, which the corpus batch shares (decision 0683).
        projections: Option<syntax::made::Projections>,
        /// What the chunk's work held at its most (bytes, `rows::Chunk::held_most`, Q203 item 3): a report beside what
        /// its blocks wrote (`written`), which sizes the next (decision 0469).
        held: usize,
        /// What its blocks wrote (`in_chunk_measured`): its next chunks' size (`sizing`).
        written: crate::code_rule_dsl::logic::native::setfix::Written,
        /// The blocks it held when it ended: what of them is still held as later chunks are sized (the timeline's).
        kept: crate::code_rule_dsl::logic::native::setfix::Kept,
        /// The tape values its passes made rows of, each its entry (decision 0597 rule 8, `kept_rows`): key, grammar,
        /// text and rows.
        kept_values: Vec<(i64, String, String, memo::Entry)>,
    }
    /// What the main thread keeps of a chunk between its `Begin` and its `Finish`.
    struct Ctx {
        chunk_nodes_built: usize,
        chunk_docs: Vec<(i64, String, Option<memo::Content>, u64, usize, Option<[u8; 32]>)>,
        chunk_own: Option<Own>,
        /// Chunks evaluating when it began, itself included: the count's growth it saw was theirs.
        at_once: usize,
        /// Its documents' entries, where every one is a partial hit, and the relations it derives (decision 0225 §2).
        chunk_partials: HashMap<i64, memo::Entry>,
        cone: Option<BTreeSet<String>>,
        /// What a callable reads that its cone read as an input (its entries' rows): the cone's own sources, shared.
        cone_inputs: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)>,
    }
    enum Step {
        Begin(Box<Chunk>, usize),
        /// An export handed off during an evaluation on the main thread (a run without the memo), and its rows.
        Hand(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>),
        Finish(Box<(Ctx, Evaluated)>),
    }
    type Hand<'h> = &'h mut dyn FnMut(&str, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>) -> Result<()>;
    let measured_once = parking_lot::Mutex::new(measured_once);
    let evaluate_in = |task: Task, db: &Connection, modules: &Modules, hand: Option<Hand<'_>>| -> Result<Evaluated> {
        let Task { chunk_nodes_built, sources, mut grower, documents, mut stats, mix, cone, asked_before, seq, view: _ } = task;
        // Its batch, whose made documents the corpus batch shares (decision 0683), where the cross part reads any.
        let chunk_batch = if stored.is_empty() { None } else { sources.iter().find_map(|(_, s)| s.python_batch()) };
        // A measurement made once per mix (Q88): taken from a chunk filed before this one began (`plan_window` back),
        // else made here, and kept for the chunks after as the earliest chunk's that made it.
        let once_seen = |by: usize| by + plan_window <= seq;
        let chunk_docs_n = documents.len();
        // The chunk's own files (not their guests): the documents its base counts are of.
        let own_files: rustc_hash::FxHashSet<i64> = documents.iter().filter(|d| d.guest.is_none()).map(|d| i64::from(d.key)).collect();
        // The base relations the cross part reads, as the chunk binds them: counted below, once its exports are known.
        let mut cross_bound: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)> = Vec::new();
        // Guests (decision 0055): a file's programs are made with the batch; a string a rule parses and a value a
        // rule makes are asked inside the fixpoint (decision 0431 §8, Q325).
        let mut host_of: HashMap<i64, i64> = HashMap::new();
        // A value document's files: those whose rules asked for it (decision 0058 §4, O96).
        let mut askers: HashMap<i64, Vector<i64>> = HashMap::new();
        // The chunk's guests and documents, kept where its fixpoint parses strings (decision 0431 §8): each tape value
        // is admitted as it is asked (`answer` below).
        let (kept_guests, documents) = if parsing && !documents.is_empty() {
            let mut made = guests::Guests::new(label, projection.shape, Arc::clone(&guest_keys));
            // A chunk of partial hits admits only the values its cone can see (`guests::guests_seen`), those its
            // rules ask and those its files asked before (`asked_before`).
            if let Some(wanted) = &cone {
                let program = Arc::clone(cones.lock().entry(wanted.clone()).or_insert_with(|| Arc::new(wanted_cone(&local, wanted, &asked_bounds))));
                made = made.seeing(guests::guests_seen(&program.version));
            }
            made.seed(&documents);
            (Some((made, documents)), Vec::new())
        } else {
            host_of = guests::hosts_of(&documents);
            (None, documents)
        };
        // Each source the chunk binds holds the tape values admitted inside its fixpoint, past the batch's rows
        // (decision 0431 §8, `syntax::values`).
        let values = kept_guests.as_ref().map(|_| Arc::new(syntax::values::Values::default()));
        // Decision 0597 rule 8: a pass's kept rows are inputs a tape value's entry fills as it is admitted
        // (`kept_of`): bound empty, and grown with the chunk's values. A chunk that keeps no guests binds them empty
        // too: no value's entry fills them, and an input left unbound has no statistics to plan its readers by.
        let has_kept = local.version.inputs().any(|a| guests::kept_input(local.version.text(a)));
        let keeping = values.is_some() && has_kept;
        // What the chunk's end reads of them (`kept_rows`), held to the end with its exports: each pass's fresh roots
        // and its frontier relations' tape rows.
        let by_name: Vec<String> = if keeping { local.version.inputs().map(|a| local.version.text(a)).filter(|r| guests::kept_input(r)).map(|r| r.replace(guests::KEPT_ROOTS, guests::FRESH_ROOTS).replace(guests::KEPT, guests::TAPE)).collect() } else { Vec::new() };
        let mut sources = sources;
        // Bound in every chunk, empty where it admits no tape value (no request answered in its fixpoint): an input
        // the program declares has a source, and so its statistics. Bound only where values were admitted, a chunk
        // that admits none left a pass's kept rows unbound, and its plan failed ("no statistics for …_rr_kept").
        {
            for rel in local.version.inputs().map(|a| local.version.text(a)).filter(|r| guests::kept_input(r)) {
                if !sources.iter().any(|(r, _)| r == rel) {
                    sources.push((rel.to_owned(), flat_source(local.version.columns_of(rel).map_or(1, |c| c.len()), &[])));
                }
            }
        }
        let sources: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)> = match &values {
            Some(values) => sources.into_iter().map(|(rel, s)| {
                let layered: Arc<dyn crate::code_rule_dsl::facts::vtab::Source> = Arc::new(syntax::values::Layered::new(&rel, s, Arc::clone(values)));
                (rel, layered)
            }).collect(),
            None => sources,
        };
        // The chunk's node cells' documents (decision 0724 §9): its batch's, and where the fixpoint admits tape values
        // its values' batches' too (`Layered::cells`). The per-file program runs over the whole chunk: the file-local
        // split (`typing::file_local`) admits a rule only where its locations join in one component, so no rule of it
        // joins two files' rows.
        let _cells = {
            let batch = sources.iter().find_map(|(_, s)| s.python_batch());
            crate::code_rule_dsl::facts::vtab::bind_cells(db, sources.iter().find_map(|(_, s)| s.cells()).or_else(|| batch.map(|b| b as Arc<dyn crate::code_rule_dsl::facts::vtab::Cells>)));
            Unbound(db)
        };
        let mut totals_add: Vec<(String, usize, Vec<(String, i64, i64, i64, i64)>)> = Vec::new();
        let mut bound: BTreeSet<String> = BTreeSet::new();
        // Each source bound, its failure asked once the chunk has run (below).
        let mut checked: Vec<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> = Vec::new();
        for (rel, source) in sources {
            checked.push(Arc::clone(&source));
            // Not one whose source answers its statistics from its structure (`within`, a nearest axis): the stats
            // phase reads them there, no row made (walking its rows here took 10 s of the chunks' CPU on t50's run).
            if memoised && cone.is_none() && stored.iter().any(|(r, _)| *r == rel) && source.statistics().is_none() {
                cross_bound.push((rel.clone(), Arc::clone(&source)));
            }
            // A relation no rule reads is bound unmeasured: measuring reads every row, and a `py.*`
            // family's first read makes them (decision 0029).
            if !read.contains(&rel) {
                modules.bind(db, &rel, source)?;
                bound.insert(rel);
                continue;
            }
            let key = (mix.clone(), rel.clone());
            let once = measured_once.lock().get(&key).filter(|o| once_seen(o.0)).map(|o| (o.1, o.2.clone()));
            // This chunk's rows of it: a kept measure's are its source's where known with no row made (`known_len`),
            // else the measured chunk's per document. Its `estimated_len` made a sample of each chunk's batch, a
            // matcher wave of its own before the wave that made the rest; and a measure of no rows was made again in
            // each chunk, its sample's wave too. One of no rows scales to none, unless its source knows of rows. Its
            // scan's cost is the kept measure's: a text test's, asked here, made the sample too.
            let kept = once.and_then(|(first, (docs, measured, scan))| {
                let known = source.known_len();
                let rows = known.unwrap_or_else(|| (first as u128 * chunk_docs_n as u128 / docs.max(1) as u128) as usize);
                let scaled = match (first, rows) {
                    (0, 0) => measured,
                    (0, _) => return None,
                    _ => syntax::scaled_statistics(&measured, first, rows),
                };
                crate::code_rule_dsl::logic::profile::decision("a kept measure scaled to a chunk (Q88)", || format!("{rel}: {}", if known.is_some() { "by its rows, known with none made" } else { "by its documents" }));
                Some((scaled, rows, scan))
            });
            let (measured, rows, scan) = match kept {
                Some(kept) => kept,
                None => {
                    let _measure = crate::code_rule_dsl::logic::profile::span(|| format!("measure {rel} ({mix})"));
                    let measured = sampled_statistics_unanswered(&rel, source.as_ref(), &super::shapes::Shapes::for_run(std::sync::Arc::clone(&base_shapes)), stats.counts());
                    let (rows, scan) = (source.estimated_len(), source.scan_cost());
                    once_keep(&mut measured_once.lock(), key, Once(seq, rows, (chunk_docs_n, measured.clone(), scan)));
                    (measured, rows, scan)
                }
            };
            // The relations the batches make (T has no statistics of them): the transducer's and the tree axes',
            // containment, and the text tests' and regexes'.
            let made_here = |rel: &str| {
                crate::code_rule_dsl::logic::front::is_transduced(rel)
                    || rel == syntax::WITHIN
                    || rel == syntax::SPAN_WITHIN
                    || [crate::code_rule_dsl::logic::strings::RELATION, crate::code_rule_dsl::logic::strings::MATCHES, crate::code_rule_dsl::logic::strings::GROUPS]
                        .iter()
                        .any(|p| rel.starts_with(p))
            };
            // A memoised run measures the base relations the cross-file part reads once, over every file's rows (below).
            if split.base.contains(&rel) && !(memoised && stored.iter().any(|(r, _)| *r == rel)) && (own || !t_stats.knows(&rel) || made_here(&rel)) {
                totals_add.push((rel.clone(), rows, measured.clone()));
            }
            stats.measured(&rel, measured.into_iter().map(|(c, rows, ndv, sq, sqd)| (c, [rows, ndv, sq, sqd])), []);
            stats.lookup_costs(&rel, source.as_ref(), scan);
            modules.bind(db, &rel, source)?;
            bound.insert(rel);
        }
        let coned: Option<Arc<lower::Lowered>> = cone.as_ref().map(|wanted| {
            Arc::clone(cones.lock().entry(wanted.clone()).or_insert_with(|| Arc::new(wanted_cone(&local, wanted, &asked_bounds))))
        });
        if let Some(wanted) = &cone {
            partial_rules.fetch_max(coned.as_ref().map_or(0, |c| c.version.size()), std::sync::atomic::Ordering::Relaxed);
            crate::code_rule_dsl::logic::profile::decision("partial memo hits (decision 0225 §2)", || {
                format!("a chunk of {chunk_docs_n} documents derives {} of {} memoised relations ({} rules of {})", wanted.len(), memo_ids.len(), coned.as_ref().map_or(0, |c| c.version.size()), local_v.size())
            });
        }
        let local = coned.as_deref().unwrap_or(&local);
        // A declared input nothing gives (no source bound for it: `node-resolve.rerail`'s proposed `spec_resolved`) is
        // empty, as the cross-file part binds a base relation of no documents: its readers read no row, and the
        // planner has its statistics.
        for rel in local.version.input_names() {
            if crate::code_rule_dsl::facts::vtab::bound_source(db, &rel).is_some() {
                continue;
            }
            let Some(width) = local.version.columns_of(&rel).map(|c| c.len()) else { continue };
            let names: Vec<String> = (0..width).map(|c| super::sql_col(&rel, c)).collect();
            stats.measured(&rel, names.iter().map(|name| (name.clone(), [0, 0, 0, 0])), []);
            let empty = crate::code_rule_dsl::logic::native::component::columns_source(names, vec![Some(Vector::new()); width], rerail_blocks::order::Order::on(0, &[]));
            modules.bind(db, &rel, empty)?;
        }
        let running = crate::code_rule_dsl::logic::profile::span(|| "run".into());
        // Without the memo (which attributes each row to its file once the run ends), an export the engine holds is
        // handed to the main thread (`Hand`) as soon as no later stratum reads it, and dropped: the chunk's exports
        // are not all held to its end.
        // `rr_embed_req`'s answer inside the fixpoint (decision 0431 §8, 0065 §2a): each string asked is made a tape
        // value, or given a place more, and admitted (`Grower::admit`): its rows a part of each source the chunk binds,
        // its `parsed` rows the answer. Its tape is found by its text's sha, or parsed once a run (`guests::Parses`).
        let mut kept_guests = kept_guests;
        let admit_projection = cone.as_ref().map(cone_projection);
        let atoms = store.atoms_handle();
        let asked_here = guests::answering(&local_v);
        // Each request answered with a value, in order: the chunk's entries keep them (`memo::VALUES`).
        let mut answered: Vec<memo::Answered> = Vec::new();
        // Decision 0597 rule 8: tape value `key`'s entry, where an earlier chunk or run made its passes' rows of it:
        // its rows, as the kept inputs' parts (`R_rr_kept`, `rr_kept_roots_<pass>`), so the strata over it hold none.
        let kept_of = |made: &guests::Guests, key: u32| -> Result<Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)>> {
            let (true, Some(m)) = (keeping, memo) else { return Ok(Vec::new()) };
            let Some((grammar, text)) = made.tape_text(i64::from(key)) else { return Ok(Vec::new()) };
            let (content, path) = value_entry(m, grammar, text, i64::from(key));
            let found = m.found_all(&memo_plan, &[(content, path.as_str())]).map_err(|e| Error::Plan(e.to_string()))?;
            let Some(Some(found)) = found.into_iter().next() else { return Ok(Vec::new()) };
            let Some(entry) = found.entry(i64::from(key)).map_err(|e| Error::Plan(e.to_string()))? else { return Ok(Vec::new()) };
            // Its nodes are kept located (`kept_rows`): read as this chunk's cells.
            let cells = crate::code_rule_dsl::facts::vtab::cells_of(db);
            Ok(entry
                .rows
                .into_iter()
                .map(|(rel, (width, flat))| {
                    let rel = if guests::kept_input(&rel) { rel } else { format!("{rel}{}", guests::KEPT) };
                    let flat: Vec<i64> = match &cells {
                        Some(c) => {
                            let nodes = kept_nodes(&local_v, &rel, width);
                            flat.iter().enumerate().map(|(i, &x)| if nodes[i % width.max(1)] { c.cell_of(x) } else { x }).collect()
                        }
                        None => flat.to_vec(),
                    };
                    (rel, flat_source(width, &flat))
                })
                .collect())
        };
        // A set of values asked together, admitted together (decision 0431 §8): their documents made as one batch
        // (`Grower::admit`), its sources one part of each of the chunk's sources (`Values::add`), found by the values' own
        // keys and the host nodes their rows name (their places' hosts' documents apart); then the fresh values' kept rows (rule 8), one part each, added at once. Each
        // entry is a value's key, its place's or node's document (`owner`) and whether it was made here. The sources
        // added, for the answer's given rows.
        let admit_values = |made: &guests::Guests, docs: &[syntax::Document], grower: &mut syntax::Grower, values: &syntax::values::Values, admitted: &[(u32, Option<u32>, bool)]| -> Result<Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)>> {
            if admitted.is_empty() {
                return Ok(Vec::new());
            }
            let wanted: BTreeSet<u32> = admitted.iter().map(|a| a.0).collect();
            let documents: Vec<syntax::Document> = docs.iter().filter(|d| wanted.contains(&d.key)).cloned().collect();
            if documents.len() != wanted.len() {
                let had: BTreeSet<u32> = documents.iter().map(|d| d.key).collect();
                return Err(Error::Plan(format!("tape values {:?} are not the chunk's", wanted.difference(&had).collect::<Vec<_>>())));
            }
            let own: Vec<u32> = wanted.iter().copied().collect();
            let mut hosts: Vec<u32> = admitted.iter().filter_map(|a| a.1).collect();
            hosts.sort_unstable();
            hosts.dedup();
            let made_rows = grower.admit(store, documents, sets, &vocabulary, binding, admit_projection.as_deref().unwrap_or(&projection)).map_err(|e| Error::Plan(e.to_string()))?;
            let mut added = made_rows.clone();
            values.add(&own, &hosts, made_rows);
            let mut fresh: Vec<u32> = admitted.iter().filter(|a| a.2).map(|a| a.0).collect();
            fresh.sort_unstable();
            fresh.dedup();
            let mut kept = Vec::new();
            for &k in &fresh {
                kept.extend(kept_of(made, k)?);
            }
            if !kept.is_empty() {
                added.extend(kept.iter().cloned());
                values.add(&fresh, &[], kept);
            }
            Ok(added)
        };
        // The values a chunk of partial hits' files answered before (`memo::VALUES`), admitted before its run where its
        // cone can see them (`made.admit` asks `seen`). No entry keeps their rows (decision 0458 step 4): they are made
        // again, each found by its text's sha or parsed once a run.
        if let (false, Some((made, docs)), Some(values), Some(grower)) = (asked_before.is_empty(), kept_guests.as_mut(), values.as_ref(), grower.as_mut()) {
            let _span = crate::code_rule_dsl::logic::profile::span(|| "tape values asked before, admitted".into());
            let mut admitted: Vec<(u32, Option<u32>, bool)> = Vec::new();
            for asked in &asked_before {
                // Its value, the keys of the nodes its rows hold, and whether it was made here, as `parse_answer` admits it.
                let entry = match asked {
                    memo::Answered::Embed { at, grammar, .. } => match made.admit(docs, *at, grammar, &guest_parses).map_err(Error::Plan)? {
                        guests::Got::New(d) => {
                            values_admitted.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            tape_text_made(&tape_texts, grammar, &d);
                            (d.key, Some(rerail_blocks::located::Located(*at).key()), true)
                        }
                        guests::Got::Placed(key, _) => {
                            tape_texts.lock().entry(grammar.clone()).or_default().1 += 1;
                            (key, Some(rerail_blocks::located::Located(*at).key()), false)
                        }
                        guests::Got::Not => continue,
                    },
                    memo::Answered::Value(request) => {
                        let Some(d) = made.admit_value(docs, request.clone(), &guest_parses).map_err(Error::Plan)? else { continue };
                        values_admitted.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let owner = match request {
                            guests::Request::Parse { .. } => None,
                            guests::Request::Splice { node, .. } => Some(rerail_blocks::located::Located(*node).key()),
                        };
                        (d.key, owner, false)
                    }
                };
                answered.push(asked.clone());
                admitted.push(entry);
            }
            admit_values(made, docs, grower, values, &admitted)?;
        }
        let mut parse_answer = |req: &str, rows: &crate::code_rule_dsl::logic::native::component::Asked| -> Result<Vec<(String, crate::code_rule_dsl::logic::native::component::Given)>> {
            let (Some((made, docs)), Some(values), Some(grower)) = (kept_guests.as_mut(), values.as_ref(), grower.as_mut()) else {
                return Err(Error::Plan(format!("{req}: a request, and no one to answer it")));
            };
            let Some((_, given)) = asked_here.get(req) else {
                return Err(Error::Plan(format!("{req}: a request the chunk does not answer")));
            };
            let _span = crate::code_rule_dsl::logic::profile::span(|| "tape values admitted".into());
            let text = |a: i64| atoms.value(a as _).map_err(|e| Error::Plan(e.to_string()));
            let mut given_rows: BTreeMap<String, Vec<Vector<i64>>> = given.iter().map(|g| (g.clone(), Vec::new())).collect();
            // Every row's value asked, answered (`made.admit`), then all of them admitted at once (`admit_values`).
            let mut admitted: Vec<(u32, Option<u32>, bool)> = Vec::new();
            // A request's node leaves the chunk for the guests (decision 0724 §9): located by the chunk's cells. A
            // parse's asker is its document's key (`rr::lower`'s `demand`), no cell: a key is in the cells' range.
            let cells = crate::code_rule_dsl::facts::vtab::cells_of(db);
            let located = |v: i64| cells.as_deref().map_or(v, |c| c.located(v));
            for row in rows.iter() {
                // The value asked, the keys of the nodes its rows hold (its own, and its place's or its node's
                // document's, `Values::add`), and whether it was made here.
                let row: Vec<i64> = match req {
                    guests::DEMAND | guests::SPLICE => row.iter().enumerate().map(|(c, &v)| if c == 0 { located(v) } else { v }).collect(),
                    _ => row.to_vec(),
                };
                let entry = match (req, &row[..]) {
                    (guests::DEMAND, &[at, g]) => {
                        let Some(grammar) = text(g)? else { continue };
                        let (key, fresh) = match made.admit(docs, at, &grammar, &guest_parses).map_err(Error::Plan)? {
                            guests::Got::New(d) => {
                                values_admitted.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                tape_text_made(&tape_texts, &grammar, &d);
                                (d.key, true)
                            }
                            guests::Got::Placed(key, _) => {
                                tape_texts.lock().entry(grammar.clone()).or_default().1 += 1;
                                (key, false)
                            }
                            guests::Got::Not => continue,
                        };
                        answered.push(memo::Answered::Embed { at, grammar, source: made.value_source(key) });
                        (key, Some(rerail_blocks::located::Located(at).key()), fresh)
                    }
                    (guests::PARSE, &[at, g, x]) => {
                        let (Some(grammar), Some(text)) = (text(g)?, text(x)?) else { continue };
                        let request = guests::Request::Parse { at, grammar, text };
                        let Some(d) = made.admit_value(docs, request.clone(), &guest_parses).map_err(Error::Plan)? else { continue };
                        values_admitted.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        answered.push(memo::Answered::Value(request));
                        (d.key, None, false)
                    }
                    (guests::SPLICE, &[node, t2]) => {
                        let Some(with) = text(t2)? else { continue };
                        let request = guests::Request::Splice { node, with };
                        let Some(d) = made.admit_value(docs, request.clone(), &guest_parses).map_err(Error::Plan)? else { continue };
                        values_admitted.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        answered.push(memo::Answered::Value(request));
                        (d.key, Some(rerail_blocks::located::Located(node).key()), false)
                    }
                    _ => continue,
                };
                admitted.push(entry);
            }
            // `parsed` is an input too (a program's rows, the batch's): its rows are bound as the values' part, as
            // every relation's are, and given as the answer, which a stratum above the request leaves to the binding.
            for (name, p) in admit_values(made, docs, grower, values, &admitted)?.iter().filter(|(name, _)| given.contains(name)) {
                let width = p.columns().len();
                given_rows.entry(name.clone()).or_default().extend((0..p.len()).map(|r| (0..width).map(|c| p.value(r, c)).collect()));
            }
            Ok(std::mem::take(&mut given_rows).into_iter().map(|(r, rows)| (r, rows.into())).collect())
        };
        let answering = values.is_some();
        let got = match hand {
            None => super::run_atoms_native_hooked(local, db, "main", stats, split.exports.iter().filter(|r| cone.as_ref().is_none_or(|c| c.contains(*r))).cloned().chain(by_name.iter().cloned()).chain(asked_held_rels.iter().filter(|r| cone.as_ref().is_none_or(|c| c.contains(*r) && call_reads.contains(*r))).cloned()).collect(), modes, super::Hooks { texts: Some(Arc::clone(&vocabulary)), answer: answering.then_some(&mut parse_answer as super::Answer<'_>), ..Default::default() })?,
            Some(file) => {
                let mut hand = |rel: &str| -> Result<bool> {
                    // An asked phase's held relation is read at the chunk's end, for the entries (decision 0705).
                    if asked_held_rels.contains(rel) {
                        return Ok(false);
                    }
                    if !split.exports.iter().any(|e| e == rel) {
                        return Ok(true);
                    }
                    let _span = crate::code_rule_dsl::logic::profile::span(|| "hand off an export (copy, statistics)".into());
                    let rows = crate::code_rule_dsl::logic::native::component::derived(db, rel).ok_or_else(|| Error::Plan(format!("{rel} is not held")))?;
                    let rows = located_rows(crate::code_rule_dsl::facts::vtab::cells_of(db).as_deref(), &pf.types(rel), rows);
                    file(rel, rows).map(|()| true)
                };
                super::run_atoms_native_hooked(local, db, "main", stats, split.exports.iter().cloned().chain(by_name.iter().cloned()).chain(asked_held_rels.iter().filter(|r| cone.as_ref().is_none_or(|c| c.contains(*r) && call_reads.contains(*r))).cloned()).collect(), modes, super::Hooks { hand_off: Some(&mut hand), texts: Some(Arc::clone(&vocabulary)), answer: answering.then_some(&mut parse_answer as super::Answer<'_>), ..Default::default() })?
            }
        };
        drop(running);
        drop(parse_answer);
        // Its outputs' nodes leave the chunk located (decision 0724 §9): a node column's cells by the chunk's.
        let mut got = got;
        if let Some(cells) = crate::code_rule_dsl::facts::vtab::cells_of(db) {
            for (rel, rows) in got.outputs.iter_mut() {
                if let Some(cols) = got.nodes.get(rel).filter(|c| !c.is_empty()) {
                    std::sync::Arc::make_mut(rows).map_columns(cols, |v| cells.located(v));
                }
            }
        }
        // The tape values' files, for the memo: each value's askers, each program's host. Where the fixpoint parsed
        // strings, the chunk's documents were held with them (`kept_guests`), the values admitted among them.
        let mut documents = documents;
        let mut kept_values = Vec::new();
        if let Some((mut made, docs)) = kept_guests.take() {
            if keeping {
                kept_values = kept_rows(db, &local.version, &made);
            }
            host_of.extend(std::mem::take(&mut made.host_of));
            askers = made.askers();
            documents = docs;
        }
        // Handed on to the corpus batch (decision 0458): the same documents, not their rows.
        let documents = if stored.is_empty() { Vec::new() } else { documents };
        // Its documents' projections, its rounds' with them (the grower's last batch holds every one).
        let projections = grower.as_ref().and_then(syntax::Grower::batch).or(chunk_batch.as_ref()).map(|b| b.projections());
        drop(chunk_batch);
        // The rows of its exports not handed off, read out before its relations are forgotten. A relation the engine
        // holds is read from it (an output is not written to a table to be read back); one a SQL stratum derived is in
        // its table.
        let mut export_rows: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)> = Vec::new();
        for rel in split.exports.iter().filter(|r| !got.handed.contains(*r) && cone.as_ref().is_none_or(|c| c.contains(*r))) {
            // One the chunk took from an earlier stage's entries (decision 0734) is an input here, bound to its name.
            let held = crate::code_rule_dsl::logic::native::component::derived(db, rel).or_else(|| crate::code_rule_dsl::facts::vtab::bound_source(db, rel).filter(|_| shared_taken.contains(rel)));
            let rows: Arc<dyn crate::code_rule_dsl::facts::vtab::Source> = match held {
                Some(rows) => rows,
                None if got.kept.contains(rel) => return Err(Error::Plan(format!("{rel} is not held"))),
                None => Arc::new(Rows::of(db, rel, &format!("temp.{}", crate::code_rule_dsl::logic::sql::ident(rel)))?),
            };
            let rows = located_rows(crate::code_rule_dsl::facts::vtab::cells_of(db).as_deref(), &pf.types(rel), rows);
            export_rows.push((rel.clone(), rows));
        }
        // An asked phase's held relations (decision 0705), for the entries alone, read as the exports are: a chunk
        // that derives them all (no partial hits). `None`: not held here, so no entry of the chunk is kept.
        let mut held_rows: Vec<(String, Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>>)> = Vec::new();
        // What a callable reads that a chunk of partial hits derived (its cone): held for calls where its engine
        // made it, as a whole chunk's are (`calls::Held`).
        let mut call_rows: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)> = Vec::new();
        if let Some(cone) = &cone {
            for rel in call_reads.iter().filter(|r| cone.contains(*r)) {
                let rows: Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> = crate::code_rule_dsl::logic::native::component::derived(db, rel)
                    .or_else(|| crate::code_rule_dsl::facts::vtab::bound_source(db, rel).filter(|_| shared_taken.contains(rel)))
                    .or_else(|| Rows::of(db, rel, &format!("temp.{}", crate::code_rule_dsl::logic::sql::ident(rel))).ok().map(|r| Arc::new(r) as Arc<dyn crate::code_rule_dsl::facts::vtab::Source>));
                if let Some(rows) = rows {
                    call_rows.push((rel.clone(), rows));
                }
            }
        }
        if cone.is_none() {
            for rel in asked_held_rels.iter() {
                // A held relation the chunk took from an earlier stage's entries (decision 0734) is an input here, bound
                // to its name: its rows are those, not a table's (one read by SQL inside the waves, decision 0104).
                let rows: Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> = crate::code_rule_dsl::logic::native::component::derived(db, rel)
                    .or_else(|| crate::code_rule_dsl::facts::vtab::bound_source(db, rel).filter(|_| shared_taken.contains(rel)))
                    .or_else(|| Rows::of(db, rel, &format!("temp.{}", crate::code_rule_dsl::logic::sql::ident(rel))).ok().map(|r| Arc::new(r) as Arc<dyn crate::code_rule_dsl::facts::vtab::Source>));
                let rows = rows.map(|r| located_rows(crate::code_rule_dsl::facts::vtab::cells_of(db).as_deref(), &pf.types(rel), r));
                held_rows.push((rel.clone(), rows));
            }
        }
        // A source that failed while the chunk ran (decision 0494: a batch relation whose rows read are not the count
        // its kept statistics gave, which its readers took for its length) fails the chunk. SQL's reads asked it at
        // each scan; the native engine's reads never did, and ran on with a length that changed under them: the
        // conditions of a wrong result, and of a paired walk's left row past its seed's (one profiled M3 run, ab218,
        // whose cause the lanes' tests ruled out).
        if let Some(why) = checked.iter().find_map(|s| s.failure()) {
            return Err(Error::Plan(why));
        }
        // Each export's rows measured here, on the chunk's worker, as they lie.
        let mut export_totals = Totals::new(&tested_values);
        {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "the exports measured".into());
            for (rel, rows) in &export_rows {
                export_totals.measure_rows(rel, rows.as_ref(), &pf.types(rel));
            }
        }
        // The base relations the cross part reads, counted over the chunk's own files where its rows lie (decision
        // 0458's statistics): the run's stats phase merges them, and walks no corpus batch for them.
        let base_counts = (!cross_bound.is_empty()).then(|| {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "the base relations counted".into());
            // The documents handed on to the corpus batch that this chunk counts: its files, and each guest no chunk
            // counted before it.
            let mine: Arc<rustc_hash::FxHashSet<i64>> = Arc::new(documents.iter().map(|d| i64::from(d.key)).collect());
            let counting: Arc<rustc_hash::FxHashSet<i64>> = Arc::new({
                let mut claimed = counted_docs_claimed.lock();
                documents.iter().map(|d| i64::from(d.key)).filter(|k| claimed.insert(*k)).collect()
            });
            // A text test's rows are strings, which name no document: its distinct values, unioned as chunks are filed.
            let unions: Vec<(String, Vec<i64>)> = cross_bound
                .iter()
                .filter(|(rel, source)| rel.starts_with(crate::code_rule_dsl::logic::strings::RELATION) && source.columns().len() == 1)
                .map(|(rel, source)| {
                    let mut values: Vec<i64> = Vec::with_capacity(source.len());
                    source.for_rows(&[0], &mut |_, row| values.push(row[0]));
                    values.sort_unstable();
                    values.dedup();
                    (rel.clone(), values)
                })
                .collect();
            let counts = cross_bound
                .iter()
                .filter(|(rel, _)| !unions.iter().any(|(u, _)| u == rel))
                .map(|(rel, source)| {
                    // Counted where it lies: handed on, its columns' orders read by the run's count (`placed_stats`).
                    if let Some(placed) = source.placed() {
                        let columns = source.columns();
                        let names = stored.iter().find(|(r, _)| r == rel).map(|(_, n)| n.clone()).unwrap_or_default();
                        let from: Vec<usize> = (0..columns.len()).filter(|&c| names.contains(&columns[c])).collect();
                        let names = from.iter().map(|&c| columns[c].clone()).collect();
                        return (rel.clone(), Some(Counted::Placed(Placed { rel: placed, names, from, mine: Arc::clone(&mine), own: Arc::clone(&counting) })));
                    }
                    let _s = crate::code_rule_dsl::logic::profile::span(|| format!("count {rel}"));
                    let names = stored.iter().find(|(r, _)| r == rel).map(|(_, n)| n.clone()).unwrap_or_default();
                    (rel.clone(), chunk_base_count(source.as_ref(), &names, &mine, &counting).map(Counted::Kept))
                })
                .collect();
            ChunkCounted { files: own_files.len(), counts, unions }
        });
        drop(cross_bound);
        // What its relations hold as it ends (those its runs let go after their last reader are gone already), against
        // its nodes: the rows a chunk's memory is made of.
        crate::code_rule_dsl::logic::profile::decision("a chunk's relations at its end", || {
            let held = crate::code_rule_dsl::logic::native::setfix::held_on(db);
            let nodes = chunk_nodes_built.max(1);
            let (rows, bytes): (usize, [usize; 3]) = held.iter().fold((0, [0; 3]), |(r, b), h| (r + h.1, [b[0] + h.3[0], b[1] + h.3[1], b[2] + h.3[2]]));
            let total = bytes.iter().sum::<usize>();
            let mut top: Vec<&(String, usize, usize, [usize; 3])> = held.iter().collect();
            top.sort_by_key(|h| std::cmp::Reverse(h.3.iter().sum::<usize>()));
            let named = top.iter().take(12).map(|h| format!("{} {} rows x{} {} KB ({} values, {} levels, {} index)", h.0, h.1, h.2, h.3.iter().sum::<usize>() >> 10, h.3[0] >> 10, h.3[1] >> 10, h.3[2] >> 10)).collect::<Vec<_>>().join("; ");
            format!(
                "{} relations, {rows} rows ({:.1} a node), {} MB ({:.0} bytes a node: values {} MB, levels {} MB, sets and indexes {} MB) over {nodes} nodes; the most: {named}",
                held.len(), rows as f64 / nodes as f64, total >> 20, total as f64 / nodes as f64, bytes[0] >> 20, bytes[1] >> 20, bytes[2] >> 20
            )
        });
        // The chunk's native relations are forgotten, and its sources dropped before the connection's next chunk.
        crate::code_rule_dsl::logic::native::component::forget_derived(db);
        for rel in &bound {
            if let Some(b) = modules.get(rel) {
                b.clear();
            }
        }
        crate::code_rule_dsl::logic::native::forget_inputs(db);
        let held = crate::code_rule_dsl::facts::rows::chunk_held_most().unwrap_or(0);
        crate::code_rule_dsl::logic::profile::decision("tape values by grammar so far, at each chunk's end (decision 0597 rule 8)", || {
            let t = tape_texts.lock();
            if t.is_empty() {
                return "none".to_owned();
            }
            t.iter().map(|(g, (made, placed, texts))| format!("{g}: {made} made in chunks, {placed} places more, {} texts in the run", texts.len())).collect::<Vec<_>>().join("; ")
        });
        Ok(Evaluated { got, host_of, askers, answered, totals_add, export_rows, held_rows, call_rows, export_totals, base_counts, documents, projections, held, written: Default::default(), kept: Default::default(), kept_values })
    };
    // A chunk's relations go in blocks of its own, given back with it (Q58): not in blocks every chunk at once
    // shares, which a few rows of each kept whole and the memory line counted whole.
    // Within its view of the run's plans (Q88): what it planned, learnt and observed comes back with it.
    let evaluate = |mut task: Task, db: &Connection, modules: &Modules, hand: Option<Hand<'_>>| -> (Result<Evaluated>, crate::code_rule_dsl::logic::plan::ChunkPlans) {
        let view = task.view.take();
        let ((mut got, plans), written, kept) = crate::code_rule_dsl::logic::native::setfix::in_chunk_kept(|| {
            
            match view {
                Some(v) => crate::code_rule_dsl::logic::plan::in_view(&v, || evaluate_in(task, db, modules, hand)),
                None => (evaluate_in(task, db, modules, hand), Default::default()),
            }
        });
        if let Ok(ev) = &mut got {
            ev.written = written;
            ev.kept = kept;
        }
        (got, plans)
    };
    // The connections chunks evaluate on beside the main thread's, each opened as the run's is (its atoms, the
    // engine's functions, `x` attached when SQL first runs) and given the run's inputs bound before the chunks.
    let worker_inputs: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)> = cross_inputs.clone();
    let attach_worker = format!("{attach_x} PRAGMA x.journal_mode = OFF; PRAGMA x.synchronous = OFF; PRAGMA temp_store = MEMORY;");
    let by_shift = t.is_none();
    let open_worker = || -> Result<(Connection, Modules)> {
        let _span = crate::code_rule_dsl::logic::profile::span(|| "open a chunk connection".into());
        let mut wdb = Connection::open(&path)?;
        if in_memory {
            crate::content_store::atoms::Atoms::share_memory(&wdb, store.atoms_handle())?;
        }
        crate::content_store::install_atoms(&mut wdb)?;
        crate::code_rule_dsl::facts::vtab::defer_setup(&wdb, "PRAGMA synchronous=OFF;");
        super::ready_native(&wdb)?;
        if by_shift {
            super::docs_by_shift(&wdb);
        }
        crate::code_rule_dsl::logic::native::forget_inputs(&wdb);
        crate::code_rule_dsl::facts::vtab::defer_setup_undone(&wdb, &attach_worker, "DETACH x;");
        let wmodules = Modules::default();
        for (rel, source) in &worker_inputs {
            wmodules.bind(&wdb, rel, Arc::clone(source))?;
        }
        Ok((wdb, wmodules))
    };
    drop(psec.take()); psec = Some(crate::code_rule_dsl::logic::profile::span(|| "the parse, before its waves: the worker connections".into()));
    let worker_conns: parking_lot::Mutex<Vec<(Connection, Modules)>> = parking_lot::Mutex::new(Vec::new());
    // What the run wrote before its waves is a wave: the combined program, the prepared sources, the plan holds.
    crate::content_store::write_back::end_wave(crate::content_store::write_back::Boundary::Before);
    drop(psec.take());
    // W's reference graph's relations (`w_references`), linked inside the scope once every file is built.
    let mut w_relations: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)> = Vec::new();
    let worker_cpu = crate::threads::scope(|jobs| -> Result<((f64, f64), (f64, f64), Vec<crate::content_store::SourceId>, Vector<[u8; 32]>)> {
    // The main thread's error or end stops the builder: no job it starts after is left running.
    let _stop = Stopper(&builder.stopped);
    // A chunk's file-local part: its memo hits replayed, its documents evaluated, its exports written to `x`.
    let mut process = |step: Step| -> Result<Option<(Task, Ctx)>> {
        let (ctx, ev) = match step {
            Step::Hand(rel, rows) => {
                let _s = crate::code_rule_dsl::logic::profile::span(|| "an export handed on".into());
                let types: Vec<&str> = pf.types(&rel);
                let inserted = exports.borrow_mut().add(&rel, types.len(), rows.as_ref());
                totals.add_rows(&rel, inserted, rows.as_ref(), &types);
                return Ok(None);
            }
            Step::Finish(done) => *done,
            Step::Begin(built, at_once) => {
                let (chunk_nodes_built, (sources, grower), chunk_docs, hits, documents) = *built;
                main_doing.set("local run");
                // The previous chunk's freed pages go back to the system: without this the footprint settles about 170 MB
                // over the live heap on the full corpus (550 MB against 300 to 350 MB), and the peak is 80 MB higher.
                {
                    let _release = crate::code_rule_dsl::logic::profile::span(|| "release freed pages".into());
                    crate::code_rule_dsl::prof::release();
                }
                // `RERAIL_PROF_CHUNKS=1`: the memory held as each chunk arrives (footprint, live heap, cross-file rows).
                if std::env::var_os("RERAIL_PROF_CHUNKS").is_some() {
                    let live = crate::code_rule_dsl::prof::live_heap_mb();
                    eprintln!(
                        "chunk {chunks}: footprint {} MB (max {}), heap live {live} MB, outputs {} lines",
                        crate::code_rule_dsl::prof::footprint_mb(),
                        crate::code_rule_dsl::prof::max_footprint_mb(),
                        outputs.values().map(|v| v.len()).sum::<usize>()
                    );
                }
                phase("wait", statements.count());
                statements.enter("local");
                // Memo hits: their rows go to `x` and their lines to the outputs as an evaluated chunk's would.
                if !hits.is_empty() {
                    let _replay = crate::code_rule_dsl::logic::profile::span(|| "memo replay".into());
                    memo_hits += hits.len();
                    memo_hit_paths.lock().expect("the memo's hits").extend(hits.iter().map(|(path, ..)| path.clone()));
                    // The held relations a guest's rows reach in a hit's entry, as it noted them when made.
                    for (_, e, ..) in &hits {
                        note_hit_guests(e);
                    }
                    // A hit whose file asked tape values made guests when it was evaluated, as an admission here would.
                    if hits.iter().any(|(_, e, ..)| e.outputs.get(memo::VALUES).is_some_and(|(_, rows)| !rows.is_empty())) {
                        values_admitted.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    }
                    // `RERAIL_DUMP_MEMO=<file>`: each file read from the memo, one per line, appended (a debugging aid).
                    if let Some(to) = std::env::var_os("RERAIL_DUMP_MEMO") {
                        use std::io::Write as _;
                        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(to) {
                            for (path, ..) in &hits {
                                let _ = writeln!(f, "{path}");
                            }
                        }
                    }
                    // What an edit's run restores of the files it did not change (t31 step 0.3): every hit's rows, today.
                    crate::code_rule_dsl::logic::profile::decision("memo replay", || {
                        let values: usize = hits.iter().map(|(_, e, ..)| e.rows.values().map(|(_, v)| v.len()).sum::<usize>()).sum();
                        format!("{} entries replayed, {:.1} MB of values", hits.len(), values as f64 * 8.0 / 1e6)
                    });
                    // What the replay's values are: each relation's share, and whether the cross part reads it as an
                    // export, a callable reads it, or the asked phase holds it.
                    crate::code_rule_dsl::logic::profile::decision("memo replay: the biggest relations (MB; export, call, held)", || {
                        let mut by: BTreeMap<&str, usize> = BTreeMap::new();
                        for (_, e, ..) in &hits {
                            for (r, (_, v)) in &e.rows {
                                *by.entry(r.as_str()).or_default() += v.len();
                            }
                        }
                        let mut v: Vec<(&str, usize)> = by.into_iter().collect();
                        v.sort_by_key(|a| std::cmp::Reverse(a.1));
                        v.iter().take(8).map(|(r, n)| format!("{r} {:.1} {}{}{}", *n as f64 * 8.0 / 1e6, if split.exports.iter().any(|x| x == r) { "e" } else { "" }, if call_reads.contains(*r) { "c" } else { "" }, if asked_held_rels.contains(*r) { "h" } else { "" })).collect::<Vec<_>>().join(", ")
                    });
                    // Each accepted frame contains its own statistics. Do not also add a scaled chunk estimate:
                    // that counted the same warm files twice, and loaded statistics no consumer requested.
                    // Each hit's rows of each export, read where the entry holds them (`Exports::add_rows`): a row of its
                    // own document, which no other file's entry holds, is appended to the export unchecked; the others
                    // (a value document's, kept by each file that asked for it) are kept once, through the export's set.
                    // With the statistics kept by file failed, every row goes through the set and is measured.
                    let unchecked = keeper.borrow().as_ref().is_some_and(|k| !k.failed());
                    let exported: std::collections::HashSet<&str> = split.exports.iter().map(String::as_str).collect();
                    // Measured, each export's rows over the batch as columns, its new rows counted: one measurement a
                    // relation, as each value's rows per document are summed over every entry that holds them.
                    let mut measured: BTreeMap<String, (usize, Vec<Vector<i64>>)> = BTreeMap::new();
                    for (path, mut entry, content, module) in hits {
                        // The statistics kept by file (decision 0096 §3): a content new to the keeper is counted in.
                        if let (Some(k), Some(memo)) = (keeper.borrow_mut().as_mut(), memo) {
                            let _ = memo;
                            k.file(&path, content, entry.key, &entry, &|c, key| counted_entry(&path, c, key));
                        }
                        // Read for its outputs alone: its export and base rows are the kept inputs' (decision 0117 step 1).
                        if kept_route && kept_hits.lock().contains_key(&path) {
                            hits_unmeasured = true;
                            memo_kept.0 += 1;
                            memo_kept.1 += entry.rows.iter().filter(|(r, _)| !r.starts_with("own:")).map(|(_, (_, v))| v.len()).sum::<usize>();
                        }
                        nodes += entry.nodes as usize;
                        own_totals.add_rows(&entry.rows);
                        // Its document, for the corpus batch (decision 0458): made from its tape once the chunks are done.
                        // Its tape values' requests (`memo::VALUES`): not an output.
                        let values = entry.outputs.remove(memo::VALUES).map(|(_, rows)| rows);
                        if !stored.is_empty() {
                            corpus_hits.push(CorpusHit { key: entry.key, path: path.clone(), module: module.clone(), values });
                        } else if let Some(rows) = &values {
                            // No corpus batch admits its values again (`with_values`, which names their tapes' sources as
                            // it finds them): each value's source is named here, found by the digest its row keeps among
                            // the tapes read before the waves, as `parse` finds it. Its entry hit, the manifest names what
                            // the run that made it did.
                            for asked in memo::Answered::read(rows) {
                                if let Some((grammar, digest)) = asked.source() {
                                    guest_parses.name_kept(grammar, digest);
                                }
                            }
                        }
                        let _append = crate::code_rule_dsl::logic::profile::span(|| "exports appended".into());
                        // What a callable reads of the file, held for calls (`calls::Held`): its entry's rows, moved.
                        if !call_reads.is_empty() {
                            let rels: Vec<(String, (usize, Vector<i64>))> = call_reads.iter().filter_map(|r| entry.rows.remove(r).map(|rows| (r.clone(), rows))).collect();
                            call_held.borrow_mut().add_entry(entry.key, rels);
                        }
                        for (rel, (width, values)) in entry.rows {
                            if values.is_empty() || !exported.contains(rel.as_str()) {
                                continue;
                            }
                            let at = split.locations.get(&rel).and_then(|l| l.first().copied()).filter(|a| *a < width && unchecked);
                            let inserted = exports.borrow_mut().add_rows(&rel, width, &values, at.map(|a| (a, entry.key)));
                            if unchecked {
                                hits_unmeasured = true;
                            } else {
                                gather_measured(&mut measured, &rel, width, &values, inserted);
                            }
                        }
                        for (rel, (columns, rows)) in entry.outputs.into_iter() {
                            outputs.entry(rel.clone()).or_default().push(Arc::new(rows));
                            node_columns.insert(rel, columns);
                        }
                    }
                    for (rel, (inserted, cols)) in measured {
                        let types: Vec<&str> = pf.types(&rel);
                        let rows = crate::code_rule_dsl::logic::native::component::columns_source((0..cols.len()).map(|c| format!("c{c}")).collect(), cols.into_iter().map(Some).collect(), rerail_blocks::order::Order::on(0, &[]));
                        totals.add_rows(&rel, inserted, rows.as_ref(), &types);
                    }
                    // Of the hits' export rows: their own document's, another's, and of those another entry gave already
                    // (what a count kept with each row would hold beyond one).
                    let tally = exports.borrow_mut().take_tally();
                    crate::code_rule_dsl::logic::profile::decision("memo replay: export rows own, other, other given already", || {
                        let sum = tally.values().fold([0u64; 3], |a, t| [a[0] + t[0], a[1] + t[1], a[2] + t[2]]);
                        let mut v: Vec<(&String, &[u64; 3])> = tally.iter().filter(|(_, t)| t[2] > 0).collect();
                        v.sort_by(|a, b| b.1[2].cmp(&a.1[2]));
                        format!("all: {sum:?}; most given already: {}", v.iter().take(6).map(|(r, t)| format!("{r} {t:?}")).collect::<Vec<_>>().join(", "))
                    });
                }
                // A chunk of memo hits alone builds no document: its sources are a projection of nothing, and its local program
                // run over them derives nothing a hit does not already hold (`RERAIL_WARM` found it planned and run, its tree
                // counts measured and written, on every warm run).
                if sources.is_empty() || chunk_docs.is_empty() {
                    // A chunk of documents is filed in the schedule all the same (its order is the cuts', Q314).
                    if chunk_nodes_built > 0 {
                        let mut s = schedule.lock();
                        let n = s.counts().1;
                        let m = sizing::Measured { nodes: chunk_nodes_built, files: chunk_docs.len(), ..Default::default() };
                        let d = s.file(n, m);
                        sized_mark(&d, s.held(), &m, None);
                        at_once_allowed.store(d.at_once, std::sync::atomic::Ordering::Relaxed);
                    }
                    phase("local", statements.count());
                    statements.enter("wait");
                    // Its replayed hits' writes are the chunk's wave (decision 0259).
                    crate::content_store::write_back::end_wave(crate::content_store::write_back::Boundary::Chunk);
                    return Ok(None);
                }
                // Documents to evaluate: the prices are read beside them (`costs::begin_read`), before their first
                // wave asks. A chunk of memo hits alone prices nothing (decision 0285).
                crate::code_rule_dsl::logic::costs::begin_read();
                // A warm run's documents are all memo hits: a chunk evaluated is a file-local part computed again (`RERAIL_WARM`).
                crate::code_rule_dsl::logic::profile::warm_fault("a chunk's file-local part evaluated", || {
                    format!("{} documents, {chunk_nodes_built} nodes: {}", chunk_docs.len(), chunk_docs.iter().take(4).map(|(_, p, ..)| p.as_str()).collect::<Vec<_>>().join(", "))
                });
                nodes += chunk_nodes_built;
                chunks += 1;
                let mut stats = t_stats.clone();
                repository_stats(&mut stats);
                let mix = chunk_mix(chunk_docs.iter().map(|(_, path, _, _, bytes, _)| (path.as_str(), *bytes)));
                let mut chunk_own: Option<Own> = None;
                if own {
                    // An asked phase's later round reads the mix's constants as its first round measured them
                    // (`phases::RoundsMeasured`, decision 0705): the same prepared program over the same tree.
                    let rounds_key = format!("constants\0{}\0{mix}", prepared_key.iter().map(|b| format!("{b:02x}")).collect::<String>());
                    if !own_once.contains_key(&mix) && let Some(kept) = phases::RoundsMeasured::get::<(usize, Own)>(&rounds_key) {
                        own_once.insert(mix.clone(), kept);
                    }
                    let chunk = match own_once.get(&mix) {
                        Some((first, measured)) if *first > 0 => measured.scaled(chunk_nodes_built as f64 / *first as f64),
                        _ => {
                            let _measure = crate::code_rule_dsl::logic::profile::span(|| format!("measure constants ({mix})"));
                            let measured = Own::measure(&sources, &constants);
                            constants_measured += 1;
                            own_once.insert(mix.clone(), (chunk_nodes_built, measured.clone()));
                            phases::RoundsMeasured::put(rounds_key, (chunk_nodes_built, measured.clone()));
                            measured
                        }
                    };
                    chunk.apply(&mut stats);
                    // Counted over a sample of the mix's first chunk: a constant missing there is unknown here.
                    stats.estimated = stats.estimated.with(constants.keys().map(|(rel, _)| rel.as_str()));
                    own_totals.add(&chunk);
                    chunk_own = Some(chunk);
                }
                // A chunk whose every document is a partial hit derives only what their entries do not hold (decision
                // 0225 §2): the cone of the relations a rule's edit reached. Their other relations are the entries'
                // (`Finish`).
                let chunk_partials: HashMap<i64, memo::Entry> = if memoised {
                    let mut held = partials.lock();
                    chunk_docs.iter().filter_map(|(d, ..)| held.remove(d).map(|e| (*d, e))).collect()
                } else {
                    HashMap::new()
                };
                let cone: Option<BTreeSet<String>> = (!chunk_partials.is_empty() && chunk_partials.len() == chunk_docs.len())
                    .then(|| chunk_docs.iter().filter_map(|(d, path, ..)| chunk_partials.get(d).map(|e| missing_of(e, path))).flatten().collect());
                phase("local", statements.count());
                statements.enter("wait");
                // The tape values its partial hits' files asked inside the fixpoint (`memo::VALUES`), in file order.
                let asked_before: Vec<memo::Answered> = match &cone {
                    Some(_) => chunk_docs.iter().filter_map(|(d, ..)| chunk_partials.get(d)).filter_map(|e| e.outputs.get(memo::VALUES)).flat_map(|(_, rows)| memo::Answered::read(rows)).collect(),
                    None => Vec::new(),
                };
                // An asked phase's held relations, and the exports its asks' rules read, that its cone does not derive
                // (decision 0705): its entries' rows, in file order, read as the cone's inputs (`wanted_cone`).
                let mut sources = sources;
                let mut cone_inputs: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)> = Vec::new();
                if let Some(cone) = &cone {
                    // An entry's nodes are located (they left their chunk so, decision 0724 §9): read as this chunk's
                    // cells, which its own rows name them by.
                    let cells = sources.iter().find_map(|(_, s)| s.cells());
                    for rel in asked_bounds.iter().filter(|r| !cone.contains(*r)) {
                        let columns = local_v.columns_of(rel);
                        let width = columns.as_ref().map_or(1, |c| c.len());
                        let nodes: Vec<bool> = columns.iter().flatten().map(|(_, t)| t == "node").collect();
                        let mut flat: Vec<i64> = Vec::new();
                        for (d, ..) in &chunk_docs {
                            if let Some((w, values)) = chunk_partials.get(d).and_then(|e| e.rows.get(rel)) && *w == width {
                                match &cells {
                                    Some(c) if nodes.contains(&true) => flat.extend(values.iter().enumerate().map(|(i, &v)| if nodes.get(i % width) == Some(&true) { c.cell_of(v) } else { v })),
                                    _ => flat.extend_from_slice(values),
                                }
                            }
                        }
                        let source = flat_source(width, &flat);
                        if call_reads.contains(rel) {
                            cone_inputs.push((rel.clone(), Arc::clone(&source)));
                        }
                        sources.push((rel.clone(), source));
                    }
                }
                // The relations the program takes (decision 0734): each the stage's rows of the chunk's files, read
                // where their entries were decoded, a part a file. An entry's nodes are located (they left the stage's
                // chunk so, decision 0724 §9): its node columns are read as this chunk's cells, which its own rows name
                // them by, rewritten where they were decoded (the load from disk, 0353), as an asked phase's are above.
                if !shared_taken.is_empty() {
                    let _s = crate::code_rule_dsl::logic::profile::span(|| "the stage's rows bound (decision 0734)".into());
                    let cells = sources.iter().find_map(|(_, s)| s.cells());
                    let node_columns: BTreeMap<&str, Vec<bool>> = shared_taken
                        .iter()
                        .map(|rel| (rel.as_str(), local_v.columns_of(rel).iter().flatten().map(|(_, t)| t == "node").collect()))
                        .collect();
                    // Each relation's columns among its stage's (`projection_of`): this run's preparation may keep
                    // fewer of them under the relation's name; None where they are the stage's own.
                    let picks: BTreeMap<&str, Option<Vec<usize>>> = read_shared
                        .iter()
                        .zip(&taken_from)
                        .flat_map(|(sh, taken)| {
                            let inner = sh.inner.lock();
                            taken.iter().map(|rel| (rel.as_str(), projection_of(inner.held[rel].as_deref(), local_v.columns_of(rel).as_deref()).expect("taken"))).collect::<Vec<_>>()
                        })
                        .collect();
                    let mut parts: BTreeMap<&str, Vec<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>>> = BTreeMap::new();
                    for (entries, taken) in shared_entries.iter().zip(&taken_from).filter(|(_, t)| !t.is_empty()) {
                    let mut by_doc = entries.lock();
                    for (d, path, ..) in chunk_docs.iter() {
                        let Some(mut rows) = by_doc.remove(d) else { return Err(Error::Plan(format!("decision 0734: the stage's run left no entry for {path}"))) };
                        for rel in taken {
                            if let Some((w, values)) = rows.remove(rel) {
                                let (w, mut values) = match &picks[rel.as_str()] {
                                    None => (w, values),
                                    Some(pick) => (pick.len(), project_rows(w, &values, pick)),
                                };
                                let nodes = &node_columns[rel.as_str()];
                                if let (Some(c), true) = (&cells, nodes.contains(&true)) {
                                    if nodes.len() != w {
                                        return Err(Error::Plan(format!("decision 0734: {rel}'s entry for {path} has {w} columns, the program's {}", nodes.len())));
                                    }
                                    // A per-file relation's node is one of its file's: one that stays located (no
                                    // document of the chunk's) would bind rows no rule of the chunk joins. A span of
                                    // its file (`docof`'s rows hold them too) stays located, as `cell_of` leaves a
                                    // span, and is that file's, as the program names it.
                                    for (i, v) in values.iter_mut().enumerate() {
                                        if nodes[i % w] {
                                            let cell = c.cell_of(*v);
                                            let located = rerail_blocks::located::Located(cell);
                                            let own_span = located.key() as i64 == *d && crate::code_rule_dsl::facts::vtab::syntax::granules::span_of(located.low()).is_some();
                                            if rerail_blocks::located::is_located(cell) && !own_span {
                                                return Err(Error::Plan(format!("decision 0734: {rel}'s entry for {path} (document {d:#x}) names node {cell:#x}, of no document of the chunk's")));
                                            }
                                            *v = cell;
                                        }
                                    }
                                }
                                parts.entry(rel.as_str()).or_default().push(Arc::new(calls::Flat::new(w, values)));
                            }
                        }
                    }
                    }
                    for rel in &shared_taken {
                        let width = local_v.columns_of(rel).map_or(1, |c| c.len());
                        sources.push((rel.clone(), Arc::new(calls::Parts::new(width, parts.remove(rel.as_str()).unwrap_or_default()))));
                    }
                }
                let task = Task { chunk_nodes_built, sources, grower, documents, stats, mix, cone: cone.clone(), asked_before, seq: 0, view: None };
                return Ok(Some((task, Ctx { chunk_nodes_built, chunk_docs, chunk_own, at_once, chunk_partials, cone, cone_inputs })));
            }
        };
        phase("wait", statements.count());
        statements.enter("local");
        let Ctx { chunk_nodes_built, chunk_docs, chunk_own, at_once, mut chunk_partials, cone, cone_inputs } = ctx;
        let Evaluated { got, host_of, askers, answered, totals_add, export_rows, held_rows, call_rows, export_totals, base_counts, documents, projections, held, written, kept, kept_values } = ev;
        chunk_counts.add(base_counts);
        totals.absorb(&export_totals);
        drop(export_totals);
        corpus_docs.extend(documents);
        corpus_projections.extend(projections);
        for (rel, rows, measured) in &totals_add {
            totals.add(rel, *rows, measured);
        }
        // The files a row is attributed to: its document's (a guest's is its host file's), or every file that asked
        // for its value document. Rows are sets, so a value's rows kept by each of its files restore as one.
        // Lent where they lie, or the one file: a list made a run of rows was 7.4 M on cold PostHog.
        let owners = |v: i64| -> Owners<'_> {
            let d = memo::document_of(v);
            match askers.get(&d) {
                Some(files) => Owners::Of(files),
                None => Owners::One([host_of.get(&d).copied().unwrap_or(d)]),
            }
        };
        // What a callable reads of the chunk's files, held for calls where the chunk's engine made it (`calls::Held`).
        // A chunk of partial hits (decision 0225 §2) holds each such relation where it read it: those its cone derived,
        // where its engine made them, and the others where the cone read them, its entries' rows (the cone's own
        // inputs, shared). A stage's rows its files' probes read change their entries' identities (decision 0709),
        // so an edit that changes a staged name makes most files partial hits: refused, every edit of a program
        // with a callable failed ("a call into document …, a partial memo hit"). A relation it holds neither way
        // leaves the chunk's files unheld, and a call into one is refused.
        if !call_reads.is_empty() {
            let rels: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)> = match &cone {
                None => held_rows.iter().filter(|(r, _)| call_reads.contains(r)).filter_map(|(r, rows)| rows.as_ref().map(|rows| (r.clone(), Arc::clone(rows)))).collect(),
                Some(_) => call_rows.into_iter().chain(cone_inputs).collect(),
            };
            if cone.is_none() || call_reads.iter().all(|r| rels.iter().any(|(h, _)| h == r)) {
                call_held.borrow_mut().add(chunk_docs.iter().map(|(d, ..)| *d), rels);
            } else {
                call_held.borrow_mut().add_unheld(chunk_docs.iter().map(|(d, ..)| *d));
            }
        }
        if chunk_nodes_built > 0 {
            // What the chunk's blocks wrote and its scopes' heap at their most size a later chunk, in the chunks' order
            // (decisions 0435 §4, 0469; Q314).
            // At most one scope a thread runs at once: its largest peaks, one a thread, bound what the chunk held at once.
            let threads = crate::threads::max();
            let d = {
                let mut s = schedule.lock();
                let n = s.counts().1;
                let m = sizing::Measured { nodes: chunk_nodes_built, bytes: written.measure(threads), held: written.held, files: chunk_docs.len() };
                let d = s.file(n, m);
                sized_mark(&d, s.held(), &m, Some(&kept));
                d
            };
            at_once_allowed.store(d.at_once, std::sync::atomic::Ordering::Relaxed);
            // What the chunk's own work held at its most (`rows::Chunk::held_most`, Q203 item 3): a report beside what its
            // blocks wrote, which sizes the chunks.
            let held_mb = held.div_ceil(1 << 20);
            // The device pool's share of what the chunk was sized under: its blocks leased and idle, the rows' blocks.
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            crate::code_rule_dsl::logic::profile::decision("chunk size: the device pool", || {
                let (live, idle) = rerail_accel::gpu::shared::held_bytes();
                let h = crate::code_rule_dsl::facts::rows::held();
                format!(
                    "{} MB leased, {} MB idle; rows' blocks: a run's {} ({} MB written of {} MB), sources' {} ({} MB of {} MB), kept rows' {} ({} MB of {} MB); {} MB of dead relations' pages given back; {} moved out of a full block ({} MB copied); the footprint {} MB",
                    live >> 20,
                    idle >> 20,
                    h[0].0, h[0].1 >> 20, h[0].2 >> 20,
                    h[1].0, h[1].1 >> 20, h[1].2 >> 20,
                    h[2].0, h[2].1 >> 20, h[2].2 >> 20,
                    crate::code_rule_dsl::facts::rows::given_back() >> 20,
                    crate::code_rule_dsl::facts::rows::moved().0,
                    crate::code_rule_dsl::facts::rows::moved().1 >> 20,
                    crate::code_rule_dsl::prof::footprint_mb(),
                )
            });
            crate::code_rule_dsl::logic::profile::decision("probe paths", || {
                let counts = crate::code_rule_dsl::logic::native::setfix::run_counts();
                let ms = counts.index_path_ns.iter().map(|x| format!("{:.0}", x.load(std::sync::atomic::Ordering::Relaxed) as f64 / 1e6)).collect::<Vec<_>>().join(" ");
                format!("{}; ms: {ms}", counts.index_paths.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed).to_string()).collect::<Vec<_>>().join(" "))
            });
            crate::code_rule_dsl::logic::profile::decision("frozen orders", || {
                let counts = crate::code_rule_dsl::logic::native::setfix::run_counts();
                let k = &counts.orders_kept;
                let at = |i: usize| k[i].load(std::sync::atomic::Ordering::Relaxed);
                let sk = &counts.sorted_kept;
                format!(
                    "{} in their relation's block directory, {} read in an older relation's, {} kept as they were (decision 0478 step 5b); known-sorted ranges of {} relations in their block, {} not (5c); dead rows of {} relations their block relation's, {} not (5d)",
                    at(0), at(1), at(2), sk[0].load(std::sync::atomic::Ordering::Relaxed), sk[1].load(std::sync::atomic::Ordering::Relaxed),
                    counts.dead_kept[0].load(std::sync::atomic::Ordering::Relaxed),
                    counts.dead_kept[1].load(std::sync::atomic::Ordering::Relaxed)
                )
            });
            crate::code_rule_dsl::logic::profile::decision("chunk size", || {
                let by = match d.by {
                    sizing::By::First => "the first's",
                    sizing::By::Grown => "grown from this",
                    sizing::By::Most => "the caller's most",
                    sizing::By::Room => "what the room holds",
                    sizing::By::Spread => "the corpus spread over the chunks at once, decision 0690",
                };
                format!(
                    "a chunk of {chunk_nodes_built} nodes ({at_once} at once) wrote {} MB in its blocks and its scopes' heap rose {} MB at their most, {} MB of it on {threads} threads at once ({} MB of it kept past its scope) ({:.0} bytes a node), {} MB of the blocks' held past it; its own work held {held_mb} MB at its most; chunk {} is {} nodes ({by}; {} MB of room left of a limit of {} MB holds {}; the spread {}), {} at once",
                    written.bytes >> 20,
                    written.heap >> 20,
                    written.heap_at_once(threads) >> 20,
                    written.kept >> 20,
                    d.per_node,
                    written.held >> 20,
                    d.chunk,
                    d.nodes,
                    d.room >> 20,
                    size_limit >> 20,
                    d.fit,
                    d.spread.map_or("not estimated".to_owned(), |n| format!("{n} nodes")),
                    d.at_once
                )
            });
            // The memory limit, not the caller's most, set it: every stratum and matcher launch runs per chunk, so a
            // held chunk is a smaller grain for the device and more runs for the same work (the profile's warnings).
            if d.by == sizing::By::Room {
                crate::code_rule_dsl::logic::profile::decision("chunk cut by the run's memory line", || format!("chunk {} held to {} nodes by the {} MB of room {} MB leaves", d.chunk, d.nodes, d.room >> 20, size_limit >> 20));
            }
        }
        let outputs_of = |rel: &str| head_outputs.iter().any(|o| o == rel);
        // Per document of the chunk, what it hands on (`memo::Entry`), when the run is memoised. A row is its
        // document's by its first location column.
        let mut entries: HashMap<i64, memo::Entry> = if memoised { chunk_docs.iter().map(|(d, _, _, n, _, _)| (*d, memo::Entry { nodes: *n, ..memo::Entry::default() })).collect() } else { HashMap::new() };
        // Each file's matchers' roots, saved with its entry (`matcher_roots`): a later run that evaluates the file
        // again reads them, and runs no matcher whose identity they name.
        if memoised && syntax::matcher_roots::saved() && !chunk_matchers.is_empty() {
            let of = chunk_matchers.identities();
            for (d, path, ..) in &chunk_docs {
                let rows = syntax::matcher_roots::rows_of(path, &of);
                if !rows.is_empty() {
                    entries.get_mut(d).expect("made").rows.insert(syntax::matcher_roots::ROOTS.to_owned(), (1, rows.into_iter().collect()));
                }
            }
        }
        let mut attributable = memoised && chunk_own.is_some();
        if memoised && chunk_own.is_none() {
            memo_why.insert("no tree counts measured for the chunk".to_owned());
        }
        if let (true, Some(chunk)) = (attributable, &chunk_own) {
            // Each document's share of the chunk's tree statistics, by its nodes, as a chunk mix is scaled.
            for entry in entries.values_mut() {
                let share = entry.nodes as f64 / chunk_nodes_built.max(1) as f64;
                if memo_tree_stats {
                    chunk.scaled(share).put(&mut entry.rows);
                } else {
                    entry.rows.insert(OWN_DOCS.into(), (1, rerail_blocks::vector![((chunk.docs as f64 * share).round() as i64).max(1)]));
                }
            }
        }
        if memoised {
            for (rel, rows) in got.outputs.iter().filter(|(rel, _)| outputs_of(rel)) {
                let at = split.locations.get(rel).and_then(|l| l.first().copied());
                // A memo entry holds a file's output as its rows, typed: each row in the entry of the document its
                // location's node is of.
                let mut cells: Vec<output::Cell<'_>> = Vec::with_capacity(rows.width());
                for i in 0..rows.len() {
                    let files = at.filter(|&c| c < rows.width()).and_then(|c| match rows.cell(i, c) { output::Cell::Int(v) => Some(v), output::Cell::Text(_) => None }).map(owners).unwrap_or(Owners::Of(&[]));
                    if files.is_empty() || !files.iter().all(|d| entries.contains_key(d)) {
                        memo_why.insert(format!("output {rel}: {}", if files.is_empty() { "no location" } else { "another chunk's document" }));
                        attributable = false;
                        continue;
                    }
                    cells.clear();
                    cells.extend((0..rows.width()).map(|c| rows.cell(i, c)));
                    for &d in files.iter() {
                        let e = entries.get_mut(&d).expect("checked");
                        e.outputs.entry(rel.clone()).or_insert_with(|| (got.nodes[rel].clone(), output::Rows::new(rows.types().to_vec()))).1.push(&cells);
                    }
                }
            }
        }
        // The requests the fixpoint answered with tape values (decision 0431 §8), each kept by the files that own its
        // string (a value's, by its askers), in the order answered: a chunk reading the entry makes the values from them.
        if attributable && !answered.is_empty() {
            let mut by_file: HashMap<i64, output::Rows> = HashMap::new();
            for asked in &answered {
                let files = owners(asked.at());
                if files.is_empty() || !files.iter().all(|d| entries.contains_key(d)) {
                    memo_why.insert(format!("a tape value: {}", if files.is_empty() { "asked at no document" } else { "asked at another chunk's document" }));
                    attributable = false;
                    break;
                }
                for &d in files.iter() {
                    asked.push(by_file.entry(d).or_insert_with(memo::Answered::rows));
                }
            }
            if attributable {
                for (d, rows) in by_file {
                    entries.get_mut(&d).expect("checked").outputs.insert(memo::VALUES.to_owned(), (rerail_blocks::vector::Vector::new(), rows));
                }
            }
        }
        native.extend(gather(got, &mut outputs, &mut node_columns, &outputs_of).into_iter().map(|k| format!("local:{k}")));
        let _export = crate::code_rule_dsl::logic::profile::span(|| "export to cross".into());
        // The chunk's own files: their documents' rows no other chunk gives.
        let own_docs: rustc_hash::FxHashSet<i64> = chunk_docs.iter().map(|(d, ..)| *d).collect();
        // Each export's rows by file, for the entries (`attribute`): found on the pool, an export a job, rows coming in
        // runs of one document, so a run's owners are found once. Each run is a range of the export's rows and a file
        // that owns it, in the rows' order: the entries take the rows from where they lie, once (no list a file a
        // relation made first: 3.7 M on cold PostHog). `Err` names why the chunk's rows cannot be attributed.
        let by_file_of = |rel: &str, rows: &dyn crate::code_rule_dsl::facts::vtab::Source| -> std::result::Result<Vec<(i64, u32, u32)>, String> {
            let Some(&at) = split.locations.get(rel).and_then(|l| l.first()) else {
                return Err(format!("export {rel}: no location column"));
            };
            let mut runs: Vec<(i64, u32, u32)> = Vec::new();
            // The run under way: its document, its owners, and its first row.
            let mut run: Option<(i64, Owners<'_>, u32)> = None;
            let close = |runs: &mut Vec<(i64, u32, u32)>, run: &Option<(i64, Owners<'_>, u32)>, end: u32| {
                if let Some((_, files, lo)) = run {
                    runs.extend(files.iter().map(|&f| (f, *lo, end)));
                }
            };
            for r in 0..rows.len() {
                let v = rows.value(r, at);
                let d = memo::document_of(v);
                if run.as_ref().is_none_or(|(rd, ..)| *rd != d) {
                    let files = owners(v);
                    if files.is_empty() || !files.iter().all(|d| entries.contains_key(d)) {
                        return Err(format!("export {rel}: {}", if files.is_empty() { "a row naming no document" } else { "a row naming another chunk's document" }));
                    }
                    close(&mut runs, &run, r as u32);
                    run = Some((d, files, r as u32));
                }
            }
            close(&mut runs, &run, rows.len() as u32);
            Ok(runs)
        };
        // Exports remain in native memory; this boundary performs no SQL writes. Rows another chunk wrote too (a
        // file-local relation without a location column) are kept once; a kept export is measured in place.
        for (rel, rows) in &export_rows {
            let types: Vec<&str> = pf.types(rel);
            // A row of one of the chunk's own files no other chunk gives: held unchecked.
            let own_at = split.locations.get(rel).and_then(|l| l.first().copied());
            let mine = |d: i64| own_docs.contains(&d);
            let inserted = { let _s = crate::code_rule_dsl::logic::profile::span(|| "hold the export".into()); exports.borrow_mut().add_owned(rel, types.len(), rows.as_ref(), own_at.map(|at| (at, &mine as &dyn Fn(i64) -> bool))) };
            // Measured on the chunk's worker (`export_totals`, absorbed above): only the rows it added are counted here.
            totals.held(rel, inserted);
        }
        // The rows by file, every export's side by side on the pool, then handed to the entries in the exports' order.
        if attributable {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "attribute to files".into());
            use rayon::prelude::*;
            let carry = crate::code_rule_dsl::logic::run_state::Carry::here();
            let found: Vec<std::result::Result<Vec<(i64, u32, u32)>, String>> = crate::code_rule_dsl::logic::profile::on_cores(|| {
                export_rows.par_iter().carried().map(|(rel, rows)| {
                    let _in = carry.enter();
                    by_file_of(rel, rows.as_ref())
                }).collect()
            });
            for ((rel, rows), found) in export_rows.iter().zip(found) {
                match found {
                    Ok(runs) => {
                        let width = rows.columns().len();
                        for (f, lo, hi) in runs {
                            let held = &mut entries.get_mut(&f).expect("checked").rows;
                            if !held.contains_key(rel.as_str()) {
                                held.insert(rel.clone(), (width, Vector::new()));
                            }
                            let out = &mut held.get_mut(rel.as_str()).expect("inserted").1;
                            out.reserve((hi - lo) as usize * width);
                            for r in lo as usize..hi as usize {
                                out.extend((0..width).map(|c| rows.value(r, c)));
                            }
                        }
                    }
                    Err(why) => {
                        memo_why.insert(why);
                        attributable = false;
                        break;
                    }
                }
            }
        }
        // An asked phase's held relations (decision 0705) and a callable's reads, into the entries alone: never handed
        // to the cross part. Written in place: read where they lie, a batch at a time, each document's run of rows
        // put in its files' entries at once (no rows by file gathered first, decision 0353). Rows that cannot be
        // attributed leave the chunk's entries unwritten (`attributable`), so a relation put in part is never kept.
        if attributable {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "the held relations, into their files' entries".into());
            for (rel, rows) in &held_rows {
                let put = match (rows, split.locations.get(rel).and_then(|l| l.first().copied())) {
                    (None, _) => Err(format!("held {rel}: not held at the chunk's end")),
                    (_, None) => Err(format!("export {rel}: no location column")),
                    (Some(rows), Some(at)) => held_into_entries(rel, rows.as_ref(), at, &owners, &mut entries),
                };
                if let Err(why) = put {
                    memo_why.insert(why);
                    attributable = false;
                    break;
                }
            }
            // What each held relation put in the entries: its rows held, and the values the entries took (a row of a
            // value document is put in each file that asked for it).
            if crate::code_rule_dsl::logic::profile::on() {
                crate::code_rule_dsl::logic::profile::decision("held relations put in the files' entries (decision 0705)", || {
                    held_rows
                        .iter()
                        .map(|(rel, rows)| {
                            let values: usize = entries.values().filter_map(|e| e.rows.get(rel)).map(|(_, v)| v.len()).sum();
                            format!("{rel} ({} rows held, {values} values put)", rows.as_ref().map_or(0, |r| r.len()))
                        })
                        .collect::<Vec<_>>()
                        .join(", ")
                });
            }
        }
        // A partial hit's relations its chunk did not derive: its entry's rows and lines, handed on as an evaluated
        // file's are, and kept in its new entry (decision 0225 §2).
        if let Some(cone) = &cone {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "the partial hits' rows".into());
            // As a full hit's (`memo replay`): a row of its own document is appended unchecked, the others (a value
            // document's, which each file that asked for it holds) kept once through the export's set.
            let unchecked = keeper.borrow().as_ref().is_some_and(|k| !k.failed());
            // In the chunk's order, as a hit's rows are: the export's rows, and so its digest, as an earlier run's.
            let docs: Vector<i64> = chunk_docs.iter().map(|(d, ..)| *d).filter(|d| chunk_partials.contains_key(d)).collect();
            for rel in split.exports.iter().filter(|r| !cone.contains(*r)) {
                let types: Vec<&str> = pf.types(rel);
                let width = types.len();
                let at = split.locations.get(rel).and_then(|l| l.first().copied()).filter(|a| *a < width && unchecked);
                // Moved out of the old entry into the new one: only the cone's relations are read of the old entry
                // after this (`standing`). Each entry's rows read where it holds them (`Exports::add_rows`).
                let mut measured: BTreeMap<String, (usize, Vec<Vector<i64>>)> = BTreeMap::new();
                for d in &docs {
                    let Some((w, values)) = chunk_partials.get_mut(d).and_then(|e| e.rows.remove(rel)) else { continue };
                    if w != width {
                        return Err(Error::Plan(format!("{rel}: a memo entry's rows are {w} wide, its declaration {width}")));
                    }
                    if !values.is_empty() {
                        let inserted = exports.borrow_mut().add_rows(rel, width, &values, at.map(|a| (a, *d)));
                        if unchecked {
                            hits_unmeasured = true;
                        } else {
                            gather_measured(&mut measured, rel, width, &values, inserted);
                        }
                    }
                    if let Some(entry) = entries.get_mut(d) {
                        entry.rows.insert(rel.clone(), (width, values));
                    }
                }
                // Measured once over the chunk's partial hits, as a full hit's rows are over its batch.
                for (inserted, cols) in measured.into_values() {
                    let rows = crate::code_rule_dsl::logic::native::component::columns_source((0..width).map(|c| format!("c{c}")).collect(), cols.into_iter().map(Some).collect(), rerail_blocks::order::Order::on(0, &[]));
                    totals.add_rows(rel, inserted, rows.as_ref(), &types);
                }
            }
            // Its held relations' rows (decision 0705), which the cone read and did not derive: kept in the new entries.
            for d in &docs {
                for rel in asked_held_rels.iter().filter(|r| !cone.contains(*r)) {
                    if let Some(rows) = chunk_partials.get_mut(d).and_then(|e| e.rows.remove(rel)) && let Some(entry) = entries.get_mut(d) {
                        entry.rows.insert(rel.clone(), rows);
                    }
                }
            }
            // Their outputs' rows, as a hit's are (`memo replay`): into the run's outputs, and kept in the new entries.
            for d in &docs {
                let Some(e) = chunk_partials.get_mut(d) else { continue };
                let moved: Vec<String> = e.outputs.keys().filter(|r| !cone.contains(*r) && r.as_str() != memo::VALUES).cloned().collect();
                for rel in moved {
                    let (columns, rows) = e.outputs.remove(&rel).expect("listed");
                    let rows = Arc::new(rows);
                    outputs.entry(rel.clone()).or_default().push(Arc::clone(&rows));
                    node_columns.insert(rel.clone(), columns.clone());
                    if let Some(entry) = entries.get_mut(d) {
                        entry.outputs.insert(rel, (columns, Arc::unwrap_or_clone(rows)));
                    }
                }
                // The values its file asked before (`memo::VALUES`) stay the entry's, those the cone did not see
                // too, so the next edit's cone may see them: first, as answered then, and the cone's new ones after
                // (a string inside a value waits for that value).
                if let (Some((columns, old)), Some(entry)) = (e.outputs.remove(memo::VALUES), entries.get_mut(d)) {
                    let request = |rows: &output::Rows, i: usize| match (rows.cell(i, 0), rows.cell(i, 1)) {
                        (output::Cell::Int(at), output::Cell::Text(g)) => Some((at, g.to_owned())),
                        _ => None,
                    };
                    let merged = match entry.outputs.remove(memo::VALUES) {
                        None => old,
                        Some((_, new)) => {
                            let had: std::collections::HashSet<(i64, String)> = (0..old.len()).filter_map(|i| request(&old, i)).collect();
                            let mut merged = old;
                            for (at, g) in (0..new.len()).filter_map(|i| request(&new, i)).filter(|r| !had.contains(r)) {
                                merged.push(&[output::Cell::Int(at), output::Cell::Text(&g)]);
                            }
                            merged
                        }
                    };
                    entry.outputs.insert(memo::VALUES.to_owned(), (columns, merged));
                }
            }
        }
        // A stage chunk that leaves no entries leaves the program to derive every relation itself (decision 0734).
        if let Some(sh) = &stage_shared
            && !(memoised && attributable)
        {
            let mut inner = sh.inner.lock();
            inner.complete = false;
            inner.why.extend(memo_why.iter().cloned());
            if memo_why.is_empty() {
                inner.why.insert("a chunk not memoised, with no reason recorded".to_owned());
            }
        }
        if memoised && attributable {
            let _remember = crate::code_rule_dsl::logic::profile::span(|| "memo remember".into());
            // The chunk's entries are written as one wave, not one transaction per document.
            let mut publish: Vec<(memo::Content, String, i64, memo::Entry, bool, Option<[u8; 32]>)> = Vec::with_capacity(chunk_docs.len());
            // A partial hit whose relations the chunk derived came out as its entry held them: its stored rows frame
            // stands, and only the identities they now hold are written (decision 0225 §2).
            let standing = |d: &i64, entry: &memo::Entry| cone.as_ref().zip(chunk_partials.get(d)).is_some_and(|(cone, was)| cone.iter().all(|r| memo::same_relation(entry, was, r)));
            if let (Some(k), Some(_)) = (keeper.borrow_mut().as_mut(), memo) {
                for (d, path, source_id, _, _, _) in &chunk_docs {
                    if let Some(entry) = entries.get(d) {
                        let rows: usize = entry.rows.values().map(|(_, v)| v.len()).sum();
                        let _keep = crate::code_rule_dsl::logic::profile::span(|| format!("keep a file's entry ({rows} values)"));
                        k.file(path, *source_id, *d, entry, &|c, key| counted_entry(path, c, key));
                    }
                }
            }
            let work: Vec<(i64, &str, Option<memo::Content>, Option<[u8; 32]>, memo::Entry)> = chunk_docs
                .iter()
                .filter_map(|(d, path, source_id, _, _, digest)| entries.remove(d).map(|entry| (*d, path.as_str(), *source_id, *digest, entry)))
                .collect();
            let prep = |(d, path, source_id, digest, mut entry): (i64, &str, Option<memo::Content>, Option<[u8; 32]>, memo::Entry)| {
                // Noted for every entry, one not written too: the stage's held rows are the chunk's all the same.
                let guests = note_guests(&entry, d);
                let id = source_id?;
                let ids = ids_for(path, &entry);
                if !guests.is_empty() {
                    entry.rows.insert(memo::GUESTS.to_owned(), (2, guests));
                }
                memo::cover(&mut entry, ids.values());
                let stands = standing(&d, &entry);
                Some((id, world::store_path(path).to_owned(), d, entry, stands, digest))
            };
            if work.len() >= 16 {
                use rayon::prelude::*;
                publish.extend(crate::code_rule_dsl::logic::profile::on_cores(|| work.into_par_iter().carried().filter_map(prep).collect::<Vec<_>>()));
            } else {
                publish.extend(work.into_iter().filter_map(prep));
            }
            // The tape values the chunk's passes made rows of, each kept under its text (decision 0597 rule 8).
            if let Some(m) = memo {
                for (key, grammar, text, entry) in kept_values {
                    let (content, path) = value_entry(m, &grammar, &text, key);
                    publish.push((content, path, key, entry, false, None));
                }
            }
            // Decision 0458 R4: no entry keeps a base relation's rows; the cross part reads them off the corpus batch.
            if let Some((path, rel)) = publish.iter().find_map(|(_, p, _, e, _, _)| e.rows.keys().find(|k| k.starts_with("base:") || stored.iter().any(|(r, _)| r == *k)).map(|k| (p, k))) {
                return Err(Error::Plan(format!("{path}'s memo entry keeps rows of the base relation {rel} (decision 0458 R4)")));
            }
            if let Some(memo) = memo {
                let n = publish.len();
                let _publish = crate::code_rule_dsl::logic::profile::span(|| format!("publish {n} documents' entries"));
                let standing = publish.iter().filter(|e| e.4).count();
                if cone.is_some() {
                    crate::code_rule_dsl::logic::profile::decision("partial memo hits written (decision 0225 §2)", || format!("{standing} of {n} entries' rows stand as stored; the others written again"));
                }
                if let memo::Memo::Stored(store) = memo
                    && !publish.is_empty()
                    && last_unmarked.replace(false)
                {
                    // This run started from what the last run of its program kept (`last_unmarked`): a stop leaves it
                    // valid for the next.
                    memo::set_under_way(store, &memo_program, memo_whole);
                }
                memo.remember_all_but(&memo_plan, publish).map_err(|e| Error::Plan(format!("memo publication of {n} documents: {e}")))?;
                #[cfg(any(test, feature = "test-hooks"))]
                if phases::current().is_none() && STOP_AFTER_ENTRIES.with(|s| s.replace(false)) {
                    // As a run killed after its first entries: they and the marker reach the store, nothing after.
                    let memo::Memo::Stored(store) = memo;
                    store.written().map_err(|e| Error::Plan(e.to_string()))?;
                    return Err(Error::Plan("stopped after its first entries (a test's)".into()));
                }
            }
        } else if memoised {
            memo_unattributed += 1;
            if let Some(k) = keeper.borrow_mut().as_mut() {
                k.fail("a chunk's rows not attributed to its files");
            }
        }
        phase("local", statements.count());
        statements.enter("wait");
        // The chunk's writes are one wave, sealed as the main thread files it (decision 0259; filed in order, 0254):
        // its tree counts and memo entries, with what the pool queued since the last boundary (the builders' tapes).
        crate::content_store::write_back::end_wave(crate::content_store::write_back::Boundary::Chunk);
        Ok(None)
    };
    // One batch's chunks, to its end; false when the builder has ended. With `parallel`, up to `chunks_at_once`
    // chunks evaluate at once as jobs, each on a connection of its own, and are filed here in their order; else each
    // evaluates here, on the run's connection. A run without the memo evaluates them at once too: its exports come
    // back with its chunks (`Evaluated::export_rows`) and are filed in order as a memoised run's are. On the 300-file
    // bench one export without a location column (a rank's `rr_rankq`) turned the memo off, and with it every chunk
    // ran alone on the main thread: 2.2 cores busy of 10 (decision 0254, amended 2026-11-25). T's facts are bound on
    // the run's connection alone, so a run over them evaluates here.
    let drain = |process: &mut dyn FnMut(Step) -> Result<Option<(Task, Ctx)>>, parallel: bool| -> Result<bool> {
        let k = if parallel && t.is_none() { chunks_at_once } else { 1 };
        type Slot = Arc<parking_lot::Mutex<Option<(Result<Evaluated>, crate::code_rule_dsl::logic::plan::ChunkPlans)>>>;
        let mut flight: std::collections::VecDeque<(Ctx, Slot)> = std::collections::VecDeque::new();
        // The run's plans as the chunks are filed (Q88): each chunk's view, and what it made taken in in their order.
        let mut ordered = crate::code_rule_dsl::logic::plan::OrderedPlans::begin(plan_window);
        // Files the chunk at the front once it is evaluated, waiting for it (running the pool's jobs meanwhile).
        let file_front = |flight: &mut std::collections::VecDeque<(Ctx, Slot)>, ordered: &mut Option<crate::code_rule_dsl::logic::plan::OrderedPlans>, process: &mut dyn FnMut(Step) -> Result<Option<(Task, Ctx)>>| -> Result<()> {
            let (ctx, slot) = flight.pop_front().expect("a chunk in flight");
            main_doing.set("wait for a chunk evaluated");
            let (ev, made) = builder.main_wait("the main thread: a chunk evaluated", || slot.lock().take());
            if crate::code_rule_dsl::logic::profile::setting(|| std::env::var_os("RERAIL_TIMELINE").is_some()) {
                crate::code_rule_dsl::logic::profile::timeline_mark(&format!("chunk filed, {} in flight", flight.len()));
            }
            if let Some(o) = ordered.as_mut() {
                o.file(made);
            }
            process(Step::Finish(Box::new((ctx, ev?)))).map(drop)
        };
        let got = (|| loop {
            // The chunks evaluated at the front are filed as they are ready: their memory goes back.
            while flight.front().is_some_and(|(_, s)| s.lock().is_some()) {
                file_front(&mut flight, &mut ordered, process)?;
            }
            main_doing.set("wait");
            // Woken to file the chunk at the front once it is evaluated: chunks are cut at the sizes filing decides.
            let front_evaluated = || flight.front().is_some_and(|(_, s)| s.lock().is_some());
            let Some(next) = crate::code_rule_dsl::logic::profile::wait("the worker's next chunk", &worker_doing, || builder.next(jobs, &front_evaluated)) else {
                continue;
            };
            let chunk = match next {
                Err(()) | Ok(Ok(None)) => {
                    while !flight.is_empty() {
                        file_front(&mut flight, &mut ordered, process)?;
                    }
                    return Ok(next.is_ok());
                }
                Ok(Err(e)) => return Err(e),
                Ok(Ok(Some(chunk))) => chunk,
            };
            let Some((mut task, ctx)) = process(Step::Begin(Box::new(chunk), flight.len() + 1))? else { continue };
            task.seq = chunk_seq.get();
            chunk_seq.set(task.seq + 1);
            // A timeline (dev, `RERAIL_TIMELINE`): each chunk begun, evaluated and filed, and the flight then.
            let seq = task.seq;
            let timeline = crate::code_rule_dsl::logic::profile::setting(|| std::env::var_os("RERAIL_TIMELINE").is_some());
            if timeline {
                crate::code_rule_dsl::logic::profile::timeline_mark(&format!("chunk {seq} begun, {} in flight, at most {k}", flight.len() + 1));
            }
            task.view = ordered.as_mut().map(|o| o.next_view());
            if k == 1 {
                let (ev, made) = if memoised {
                    evaluate(task, db, &modules, None)
                } else {
                    evaluate(task, db, &modules, Some(&mut |rel: &str, rows| process(Step::Hand(rel.to_owned(), rows)).map(drop)))
                };
                if let Some(o) = ordered.as_mut() {
                    o.file(made);
                }
                process(Step::Finish(Box::new((ctx, ev?))))?;
                continue;
            }
            let slot: Slot = Arc::default();
            let into = Arc::clone(&slot);
            let (evaluate, open_worker, worker_conns, bell) = (&evaluate, &open_worker, &worker_conns, &builder.bell);
            jobs.spawn("a chunk evaluated", move |_| {
                if timeline {
                    crate::code_rule_dsl::logic::profile::timeline_mark(&format!("chunk {seq} evaluating"));
                }
                let taken = worker_conns.lock().pop();
                // A panic is the chunk's error: the main thread waits for its slot.
                let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match taken.map_or_else(open_worker, Ok) {
                    Err(e) => (Err(e), Default::default()),
                    Ok((wdb, wmodules)) => {
                        // Beside the other chunks: its joins walk whole, the pool is busy with chunks.
                        let r = crate::code_rule_dsl::logic::native::setfix::walks_whole(|| evaluate(task, &wdb, &wmodules, None));
                        worker_conns.lock().push((wdb, wmodules));
                        r
                    }
                }))
                .unwrap_or_else(|p| {
                    rerail_accel::exec::abort_over_budget(p);
                    (Err(Error::Plan("a chunk's evaluation panicked".to_owned())), Default::default())
                });
                *into.lock() = Some(got);
                if timeline {
                    crate::code_rule_dsl::logic::profile::timeline_mark(&format!("chunk {seq} evaluated"));
                }
                bell.ring();
            });
            flight.push_back((ctx, slot));
            // As many evaluating at once as the run's headroom holds (Q74), at most `k`: the chunks still evaluating,
            // not those evaluated and waiting to be filed in order. Counted by the unfiled, a slow chunk at the front
            // held its window while the others ended, and none began: cold PostHog's chunks ran 2-4 at once of 8 in
            // most of the phase, the main thread waiting 25 s on the front. An evaluated chunk holds its rows alone
            // (its scopes' memory is given back, about 2 MB of 40 MB at its most), so the unfiled are bounded apart:
            // by the plans' window, as chunk `n` plans with what was filed `plan_window` before it (Q88).
            let evaluating = |flight: &std::collections::VecDeque<(Ctx, Slot)>| flight.iter().filter(|(_, s)| s.lock().is_none()).count();
            loop {
                while flight.front().is_some_and(|(_, s)| s.lock().is_some()) {
                    file_front(&mut flight, &mut ordered, process)?;
                }
                let allowed = at_once_allowed.load(std::sync::atomic::Ordering::Relaxed).clamp(1, k);
                if flight.len() >= plan_window {
                    file_front(&mut flight, &mut ordered, process)?;
                } else if evaluating(&flight) >= allowed {
                    main_doing.set("wait for a chunk evaluated");
                    builder.main_wait("the main thread: a chunk evaluated", || (evaluating(&flight) < at_once_allowed.load(std::sync::atomic::Ordering::Relaxed).clamp(1, k)).then_some(()));
                } else {
                    break;
                }
            }
        })();
        if got.is_err() {
            builder.stop();
        }
        got
    };
    drain(&mut process, true)?;
    // W's reference graph (`w_references`), every file built: linked once, read by the cone of requests (below) and the
    // cross-file part, each in place of the empty binding the repository gave its relations.
    if let Some(w) = &w_graph {
        let intern = |values: &[&str]| -> Result<Vec<i64>> { Ok(store.intern_atoms(values).map_err(|e| Error::Plan(e.to_string()))?.iter().map(|&a| i64::from(a)).collect()) };
        w_relations = w.relations(&intern, &read)?.into_iter().map(|(rel, columns, values)| (rel.to_owned(), crate::code_rule_dsl::logic::native::component::columns_source(columns, values, rerail_blocks::order::Order::on(0, &[])))).collect();
    }
    let w_relations = &w_relations;
    // The chunks' connections are closed beside the run once the loads' chunks are evaluated too: what follows runs
    // on the run's.
    let close_workers = || for (wdb, wmodules) in std::mem::take(&mut *worker_conns.lock()) {
        drop(wmodules);
        close_beside(wdb);
    };
    // Requests answered inside the fixpoint (decision 0065 §2a). The cone of requests runs on a connection of its
    // own, in a thread of its own, and pauses; this thread answers: a directory's entries and a file's lines from
    // `World`, and a load by sending the document through the chunk path, as any file goes (the memo by content,
    // else parsed), then handing on its rows of the per-file relations the cone reads.
    if let (Some((load, reads)), Some(docs_tx)) = (&loading, &docs_out) {
        let _loading = crate::code_rule_dsl::logic::profile::span(|| "requests answered inside the fixpoint".into());
        let mut world = world::World::new(root, head);
        let corpus: BTreeSet<String> = world.canonical_corpus(docs.iter().map(|(_, p)| p));
        // Read from the cone's version: its answers (by request, in order), widths and inputs.
        let load_placed = super::body::Placed::whole(load.clone());
        let load_f = load_placed.fields()?;
        let load_answers: Vec<(&str, &str)> = load_f.answers().iter().map(|&(q, a)| (load_f.rel_name(q), load_f.rel_name(a))).collect();
        let mut per_file: Vec<String> = load_answers.iter().filter(|(q, a)| *q == world::LOAD && split.exports.iter().any(|e| e == a)).map(|(_, a)| (*a).to_owned()).collect();
        // A cone that loads nothing (its requests the file system's, or a language's) still reads the exports its
        // rules read: the corpus's rows of them, bound as a load's would be. Their requests are keyed by them (a C
        // file's directives asked for each document's path; a phase keying `module_target` by its files' own rows).
        for rel in split.exports.iter().filter(|e| load_f.is_input(e) && !crate::code_rule_dsl::typing::file_local::run_constant(head, e)) {
            if !per_file.contains(rel) {
                per_file.push(rel.clone());
            }
        }
        if !load_answers.iter().any(|(q, _)| *q == world::LOAD) {
            for rel in load.rules().flat_map(|r| r.reads()).map(|a| load.rel_name(a.rel()).to_owned()).filter(|r| split.exports.contains(r)) {
                if !per_file.contains(&rel) {
                    per_file.push(rel);
                }
            }
        }
        let world_rels: Vec<(String, usize)> = load_answers.iter().map(|(_, a)| *a).filter(|r| !split.exports.iter().any(|e| e == r)).filter_map(|r| load_f.arity(r).map(|w| (r.to_owned(), w))).collect();
        // Those the cone takes as inputs start empty; the others are its own tables.
        let world_inputs: Vec<(String, usize)> = world_rels.iter().filter(|(r, _)| load_f.is_input(r)).cloned().collect();
        // What the rest of the cross-file part reads of the cone; what was answered is kept here, as it is given.
        let kept: BTreeSet<String> = reads.clone();
        let mut answered: BTreeMap<String, Vec<Vector<i64>>> = world_rels.iter().map(|(r, _)| (r.clone(), Vec::new())).collect();
        let lowered_load = part_of(load.clone());
        let load_stats = t_stats.clone();
        let (ask_tx, ask_rx) = std::sync::mpsc::channel::<(u64, String, crate::code_rule_dsl::logic::native::component::Asked)>();
        let (reply_tx, reply_rx) = std::sync::mpsc::channel::<(u64, std::result::Result<Vec<(String, crate::code_rule_dsl::logic::native::component::Given)>, String>)>();
        let per_file_in: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)> =
            per_file.iter().map(|r| (r.clone(), exports.borrow().snapshot(r, pf.width(r)))).collect();
        // The constants of the run the cone reads (the observer's facts, an earlier phase's exports), bound in its own
        // connection as the main one binds them.
        let constants_in: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)> = load
            .rules()
            .flat_map(|r| r.reads())
            .map(|a| load.rel_name(a.rel()).to_owned())
            .collect::<BTreeSet<String>>()
            .into_iter()
            .filter(|r| phased.contains_key(r) || w_relations.iter().any(|(w, _)| w == r))
            .map(|r| match w_relations.iter().find(|(w, _)| *w == r) {
                // W's reference graph, as the cross-file part binds it.
                Some((_, source)) => Ok((r.clone(), Arc::clone(source))),
                None => Ok((r.clone(), atoms_source(store, &head.columns_of(&r).expect("a phase's export the program declares"), phased[&r].iter())?)),
            })
            .collect::<Result<_>>()?;
        let (db_path, x_path, kept_in, world_in) = (path.clone(), cross_path.clone(), kept.clone(), world_inputs);
        // The cone's relations are kept like any (t33 K1), in a fact space of their own; its stratum that asks and
        // answers is clean while what it reads and its answers are as they were (K3).
        // The job's own handle on the store: it shares the store's writer.
        let cone_store: Option<std::path::PathBuf> = durable.is_some().then(|| store.database_path().to_path_buf());
        let (cone_slot, cone_kept_conns) = handed.cone();
        let cone_space = kept_strata::part_space(root, "cone");
        // Each of the cone's relations' width, for the job's thread.
        let widths: BTreeMap<String, usize> = load_f.decls().into_iter().map(|d| (load_f.text(d.name()).to_owned(), d.arity())).collect();
        // The cone as rounds of its stratified program, maintained by delta (decision 0145): with a store to keep
        // them in. `RERAIL_CONE_ROUNDS=off` runs the gated fixpoint alone. A callable's requests are among a round's
        // (decision 0725): a round's calls are answered in one call, and a call into a file the memo gave whole keeps
        // the answer the last run's rounds kept (`cone_rounds::On::calls`).
        let rounds_wanted = cone_store.is_some()
            && std::env::var("RERAIL_CONE_ROUNDS").map_or(true, |v| v != "off" && v != format!("off-{}", phases::current().as_deref().unwrap_or("none")));
        let round = rounds_wanted.then(|| cone_rounds::RoundProgram::of(load, &per_file, &lowered.domains)).flatten();
        let lowered_round = round.as_ref().map(|r| part_of(r.placed.v.clone()));
        let per_file_at: Vector<usize> = per_file.iter().map(|rel| split.locations.get(rel).and_then(|l| l.first().copied()).unwrap_or(0)).collect();
        let corpus_docs: std::collections::HashSet<i64> = docs.iter().map(|(k, _)| *k).collect();
        let world_answer_rels: BTreeSet<String> = world_rels.iter().map(|(r, _)| r.clone()).collect();
        // The rounds' frames: a fact space of their own, by phase and program (a phase may run several cones, whose
        // inputs share names), as the cross part's is by phase (`kept_strata::space`).
        let rounds_phase = phases::current().map_or_else(|| "cone/rounds".to_owned(), |phase| format!("cone/{phase}"));
        let rounds_root = root.to_path_buf();
        let rounds_space_of = move |key: &[u8; 32]| kept_strata::part_space(&rounds_root, &format!("{rounds_phase}/{}", crate::content_store::observe::hex(key)));
        // What the journal names as changed since the last run kept its rounds (decision 0105): the roots and cursors
        // recorded with them, the paths named since, and the digest of the file system's answers kept with them.
        // The rounds' key: the cone's round program's digest (`Placed::digest`), made once.
        // A callable's answers are kept with the rounds, made by the callees' rules, which the round program does not
        // hold: their program's digest is the rounds' key's too.
        let callees_digest = callee_program.as_ref().filter(|_| !callees.is_empty() && !calls_in_part).map_or(0, |p| super::body::Placed::whole(p.clone()).digest());
        let rounds_key = round.as_ref().map(|r| retain::key(&[0; 32], r.placed.digest() ^ callees_digest.wrapping_mul(0x9e37_79b9_7f4a_7c15)));
        // A kept manifest names the rounds' key, which keeps their frames (decision 0227); their record names it too,
        // and goes with it (decision 0252, `observe::collect`).
        part_keys.lock().expect("the parts' keys").extend(rounds_key);
        let rounds_record = rounds_key.as_ref().map(|k| format!("cone-rounds:{}", crate::content_store::observe::hex(&rounds_space_of(k))));
        let rounds_journal: Option<(Vec<(std::path::PathBuf, String)>, Vec<std::path::PathBuf>, u64)> = rounds_record.as_ref().and_then(|key| {
            observe(|o| {
                // The record: the cursors and the roots they are of (`reuse::encode_lists`), and the world's digest.
                let (read, world) = o.run_record(key)?;
                // A third list names the plans it goes with: kind, path and digest by turns, as a cutoff's (decision 0252).
                let mut lists = reuse::decode_lists(&read)?.into_iter();
                let (cursors, roots) = (lists.next()?, lists.next()?);
                let roots: Vec<std::path::PathBuf> = roots.into_iter().map(std::path::PathBuf::from).collect();
                let world = u64::from_le_bytes(world.as_slice().try_into().ok()?);
                let named = o.changed_since(key, &roots, &cursors)?;
                Some((roots.into_iter().zip(cursors).collect(), named, world))
            })
        });
        let rounds_world: Arc<std::sync::Mutex<Option<u64>>> = Arc::default();
        let rounds_world_in = Arc::clone(&rounds_world);
        let rounds_withdrawn: Arc<std::sync::Mutex<std::collections::HashSet<i64>>> = Arc::default();
        let rounds_withdrawn_in = Arc::clone(&rounds_withdrawn);
        // The loads answered and taken back, shared with the rounds (decision 0145).
        let load_ledger: Arc<std::sync::Mutex<cone_rounds::LoadLedger>> = Arc::default();
        let load_ledger_in = Arc::clone(&load_ledger);
        let git_root = root.to_path_buf();
        let kept_lookup_reads: Arc<std::sync::Mutex<Vec<(&'static str, String, String, String)>>> = Arc::default();
        let kept_lookup_reads_in = Arc::clone(&kept_lookup_reads);
        let payload_sources = Arc::clone(&late_sources);
        let rounds_journal_in = rounds_journal.clone();
        let still_root = root.to_path_buf();
        // Beside the main thread, which answers its requests: a job of the pool's that takes turns with this one.
        // Callable relations' calls (the spike), answered on a connection of their own over the run's store.
        let mut calls = match callees.is_empty() || calls_in_part {
            true => None,
            false => {
                let at = db.path().ok_or_else(|| Error::Plan("callable relations: the run's store has no path".to_owned()))?;
                let conn = rusqlite::Connection::open(at).map_err(|e| Error::Plan(format!("callable relations: {e}")))?;
                let program = callee_program.as_ref().ok_or_else(|| Error::Plan("callable relations: the callees have no program".to_owned()))?;
                Some(calls::Calls::new(&callees, program, lowered.ops, dialect, conn, modes)?)
            }
        };
        let modes = modes.to_owned();
        // Each relation's column types (`retain::types_of`): the cone's kept inputs are digested by content (decision 0212).
        // Read from the run's cross part's version (`run_placed`): no tree is decoded.
        let decl_types: HashMap<String, Vec<u8>> = run_f.decls_by_name().into_iter().map(|(r, _)| (r.to_owned(), retain::types_of(&run_placed, &lowered.domains, r))).collect();
        let vocabulary_cone = Arc::clone(&vocabulary);
        let arena = in_memory.then(|| store.atoms_handle());
        // The callables' requests as the rounds answer them, and the files the memo gave whole, whose calls keep their
        // kept answers.
        let call_kept: Vec<cone_rounds::CallKept> = callees
            .iter()
            .filter(|_| !calls_in_part)
            .map(|c| cone_rounds::CallKept { request: c.callable.request.clone(), answer: c.callable.rel.clone(), bound_at: c.callable.request_width() - c.callable.bound.len(), bound: c.callable.bound.clone() })
            .collect();
        let call_hits: std::collections::HashSet<i64> = call_held.borrow().hits();
        let cone = crate::threads::beside("the cone of requests", move || -> Result<(Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)>, Option<(usize, usize)>, usize)> {
            let db2 = connections::Cone::take_db(&cone_slot, &db_path, arena)?;
            let statements = Statements::on_as(&db2, ".cone");
            statements.enter("cone");
            // When SQL first runs on it (`vtab::setup_now`), as the run's.
            crate::code_rule_dsl::facts::vtab::defer_setup_undone(&db2, &format!("PRAGMA synchronous=OFF; ATTACH '{}' AS x;", x_path.to_string_lossy().replace('\'', "''")), "DETACH x;");
            super::docs_by_shift(&db2);
            let modules = Modules::default();
            let mut load_stats = load_stats;
            let mut bind = |rel: &str, source: Arc<dyn crate::code_rule_dsl::facts::vtab::Source>| -> Result<()> {
                load_stats.measured(rel, sampled_statistics(source.as_ref()).into_iter().map(|(c, rows, ndv, sq, sqd)| (c, [rows, ndv, sq, sqd])), []);
                modules.bind(&db2, rel, source)?;
                Ok(())
            };
            let mut cone_inputs: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)> = Vec::new();
            // The corpus's rows of each per-file relation, for the rounds.
            let corpus_rows: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, usize)> = per_file_in.iter().zip(&per_file_at).map(|((r, s), at)| (r.clone(), Arc::clone(s), *at)).collect();
            for (rel, source) in per_file_in {
                cone_inputs.push((rel.clone(), Arc::clone(&source)));
                bind(&rel, source)?;
            }
            let constants_at: BTreeMap<String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> = constants_in.iter().map(|(r, s)| (r.clone(), Arc::clone(s))).collect();
            for (rel, source) in constants_in {
                cone_inputs.push((rel.clone(), Arc::clone(&source)));
                bind(&rel, source)?;
            }
            for (rel, width) in &world_in {
                let empty = crate::code_rule_dsl::logic::native::component::columns_source((0..*width).map(|c| format!("c{c}")).collect(), vec![Some(rerail_blocks::vector::Vector::new()); *width], rerail_blocks::order::Order::on(0, &[]));
                cone_inputs.push((rel.clone(), Arc::clone(&empty)));
                bind(rel, empty)?;
            }
            let cone_handle = cone_store.as_deref().map(|p| connections::Cone::take_store(&cone_slot, p)).transpose().map_err(|e| Error::Plan(e.to_string()))?;
            let cone_types = cone_inputs.iter().filter_map(|(r, _)| Some((r.clone(), decl_types.get(r)?.clone()))).collect();
            let load_placed = lowered_load.placed()?;
            let mut cone_kept = cone_handle.as_ref().map(|s| kept_strata::Kept::new(s, cone_space, &cone_inputs, cone_types).typed(&load_placed, &lowered_load.domains));
            // Strata kept for the next run keep each relation's whole rows, as a session's cross-file part does: one
            // computed only for the keys its readers reached (the negation split, a corpus run's choice) would miss a
            // key a later run demands (an edited library's new import) whose derivation no delta touches (spike O125,
            // O-cone-kept-plans).
            let _whole = cone_kept.is_some().then(super::demand::whole_relations);
            // Requests go to the main thread with a ticket, and their answers come back with it (decision 0114 §3).
            let asks = std::cell::RefCell::new(Asks { tx: ask_tx, rx: reply_rx, next: 0, early: BTreeMap::new(), posted: HashMap::new(), recorded: None, unsaid: false });
            // A request answered in place (the rounds, a stratum needed at once): it waits for its own ticket.
            let mut answer = |all: &[(String, crate::code_rule_dsl::logic::native::component::Asked)]| -> Result<Vec<Vec<(String, crate::code_rule_dsl::logic::native::component::Given)>>> { asks.borrow_mut().ask_all(all) };
            // The rounds from the last run's final round, kept in the store.
            let rounds_space = rounds_key.as_ref().map(&rounds_space_of).unwrap_or_default();
            let rounds_in = cone_rounds::Inputs { per_file: &corpus_rows, corpus: &corpus_docs, constants: &constants_at, ledger: &load_ledger_in };
            // Only what the stored frames hold that is current is known here; rows are read when a round needs them.
            let mut from_rounds = None;
            if let (Some(r), Some(store), Some(key)) = (&round, &cone_handle, rounds_key) {
                let _s = crate::code_rule_dsl::logic::profile::span(|| "the cone's rounds, from the frames".into());
                let digests = rounds_in.constant_digests(&store.atoms_handle(), &r.placed, &r.domains);
                let load = |space| retain::Retained::bind_kept(store, space, key, key, &r.placed, r.components(), &digests);
                let k = load(rounds_space)?;
                let missing = r.missing(&k);
                if std::env::var_os("RERAIL_MODE_TRACE").is_some() && !missing.is_empty() {
                    eprintln!("RERAIL_MODE_TRACE *: the cone's rounds: the frames hold no final round: {} of it not current ({:?})", missing.len(), missing.iter().take(8).collect::<Vec<_>>());
                }
                if missing.is_empty() {
                    from_rounds = Some(k);
                } else {
                    crate::code_rule_dsl::logic::profile::decision("the cone's rounds (decision 0145)", || format!("the frames hold no final round: {} of it not current ({})", missing.len(), missing.iter().take(6).cloned().collect::<Vec<_>>().join(", ")));
                }
            }
            let mut keep_rounds: BTreeSet<String> = kept_in.clone();
            if let Some(r) = &round {
                keep_rounds.extend(r.read());
            }
            let rounds_stats = load_stats.clone();
            // A file-system request still answered as the last run kept it: under a root the record holds, and no
            // path the journal names since is it, above it, or (for a directory) an entry of it. Only over the
            // answers the record was kept with.
            let journal = rounds_journal_in.as_ref().filter(|_| std::env::var("RERAIL_CONE_STILL").map_or(true, |v| v != "off")).filter(|(_, _, world)| from_rounds.as_ref().is_some_and(|k| cone_rounds::world_digest(|rel| k.input_digest(rel)) == *world));
            // Immutable object answers stay in the same retained inputs as the other world answers.
            // Check that their object is still available. A failure is requested afresh.
            let git = std::cell::RefCell::new(None::<git::Git>);
            let git_selection = std::cell::OnceCell::new();
            let sym_text = |atom| crate::code_rule_dsl::logic::native::sym_text_of(&db2, atom).ok();
            let still_fn = |req: &str, key: &[i64], rows: &[&Vector<i64>]| -> bool {
                if req == git::OBJECT {
                    let [repo, id] = key else { return false };
                    let Some(stamp) = rows.iter().find_map(|row| {
                        (row.get(2).and_then(|&field| sym_text(field)).as_deref() == Some("storage"))
                            .then(|| row.get(4).and_then(|&value| sym_text(value))).flatten()
                    }).filter(|stamp| stamp.starts_with("readable:")) else { return false };
                    let (Some(repo), Some(id)) = (sym_text(*repo), sym_text(*id)) else { return false };
                    let unchanged = git.borrow_mut().get_or_insert_with(|| git::Git::new(&git_root))
                        .observation(req, &repo, &id).as_ref() == Some(&stamp);
                    if unchanged {
                        kept_lookup_reads_in.lock().unwrap_or_else(|e| e.into_inner()).push((git::OBJECT, repo, id, stamp));
                    }
                    return unchanged;
                }
                if req == git_content::REQUEST {
                    let ([r, id, _, _], [row]) = (key, rows) else { return false };
                    let [_, _, _, _, _, handle, _, _, status, stamp] = row.as_slice() else { return false };
                    let (Some(repo), Some(oid), Some(handle), Some(status), Some(stamp)) =
                        (sym_text(*r), sym_text(*id), sym_text(*handle), sym_text(*status), sym_text(*stamp)) else { return false };
                    if status != "ok" || !stamp.starts_with("readable:") { return false; }
                    if git.borrow_mut().get_or_insert_with(|| git::Git::new(&git_root)).observation(git::OBJECT, &repo, &oid).as_ref() != Some(&stamp) {
                        return false;
                    }
                    let Some(source) = cone_handle.as_ref().and_then(|s| git_content::source(s, &handle).ok().flatten()) else { return false };
                    payload_sources.lock().expect("run sources").push(source);
                    kept_lookup_reads_in.lock().expect("lookup observations").push((git::OBJECT, repo, oid, stamp));
                    return true;
                }
                if req == analysis_history::REQUEST {
                    let [kind, key] = key else { return false };
                    let (Some(kind), Some(key)) = (sym_text(*kind), sym_text(*key)) else { return false };
                    let Some(digest) = analysis_history::kept(&kind, &key, rows, sym_text) else { return false };
                    kept_lookup_reads_in.lock().unwrap_or_else(|e| e.into_inner()).push((analysis_history::REQUEST, kind, key, digest));
                    return true;
                }
                if matches!(req, git::REVISION | git::REPO_REVISION) || req == world::MODULE_REQ {
                    return false;
                }
                if req == git::INVENTORY_CHILD {
                    let [repo, selection, ..] = key else { return false };
                    return git_selection.get_or_init(|| crate::git_workspace::snapshot::inventory_request_key(&git_root)).as_ref()
                        .is_some_and(|(r, s)| sym_text(*repo).as_ref() == Some(r) && sym_text(*selection).as_ref() == Some(s));
                }
                let Some((roots, named, _)) = journal else { return false };
                let Some(text) = key.first().and_then(|&atom| sym_text(atom)) else { return false };
                // A relative path is the run root's, as the world reads it (`World::allowed`).
                let path = still_root.join(&text);
                let path = path.as_path();
                roots.iter().any(|(r, _)| path.starts_with(r)) && named.iter().all(|n| !path.starts_with(n) && !(req == "rr_dir_req" && n.parent() == Some(path)))
            };
            let call_unchanged = |at: i64| call_hits.contains(&memo::document_of(at));
            let on = lowered_round.as_ref().zip(rounds_key).zip(cone_handle.as_ref()).map(|((lowered, key), store)| cone_rounds::On { store, space: rounds_space, db: &db2, modules: &modules, lowered, key, stats: &rounds_stats, keep: &keep_rounds, modes: &modes, still: Some(&still_fn), texts: &vocabulary_cone, calls: (!call_kept.is_empty()).then_some((call_kept.as_slice(), &call_unchanged as &dyn Fn(i64) -> bool)) });
            let mut gave_up = None;
            if let (Some(r), Some(on), Some(k)) = (&round, &on, from_rounds) {
                load_ledger_in.lock().unwrap_or_else(|e| e.into_inner()).rounds = true;
                let ran = r.run(on, &rounds_in, cone_rounds::Start::Kept(k), cone_rounds::Answers::default(), &mut answer);
                load_ledger_in.lock().unwrap_or_else(|e| e.into_inner()).rounds = false;
                match ran {
                    Ok(done) => {
                        let mut out = Vec::new();
                        let round_inputs: BTreeSet<&str> = round.as_ref().map(|r| r.placed.v.inputs().map(|a| r.placed.v.text(a)).collect()).unwrap_or_default();
                        for rel in kept_in.iter().filter(|r| !round_inputs.contains(r.as_str())) {
                            let store = cone_handle.as_ref().expect("rounds run with a store");
                            // Kept, where it lies, or a view of an input the rounds hold in place, made from the
                            // input (`Done::views`): its rows made once into a relation.
                            let source = match done.next.derived_source(store, rel) {
                                Some(source) => source,
                                None => done.views.iter().find(|(v, _)| v == rel).map(|(_, rows)| rows_source(widths[rel.as_str()], rows)).ok_or_else(|| Error::Plan(format!("{rel}: not kept by the cone's rounds")))?,
                            };
                            out.push((rel.clone(), source));
                        }
                        // The answers' relations as the rounds ended: the kept answers that still stand among them.
                        out.extend(done.produced.iter().filter(|(r, _)| kept_in.contains(r) || world_answer_rels.contains(r)).map(|(r, rows)| (r.clone(), rows_source(widths[r.as_str()], rows))));
                        crate::code_rule_dsl::logic::profile::decision("the cone's rounds (decision 0145)", || {
                            format!("{} rounds from the last run's; {} of {} strata run ({} maintained, {} derived again: {:?}); answered: {:?}; {} file-system requests kept as the journal names no change there; {} calls kept, their files given whole by the memo; {} rows written back", done.rounds, done.strata.0, done.strata.1, done.maintained, done.derived_again, done.again_why, done.answered, done.still, done.calls_kept, done.written)
                        });
                        *rounds_world_in.lock().unwrap_or_else(|e| e.into_inner()) = Some(done.world);
                        rounds_withdrawn_in.lock().unwrap_or_else(|e| e.into_inner()).extend(done.withdrawn.iter().copied());
                        return Ok((out, Some(done.strata), done.rounds));
                    }
                    Err(cone_rounds::Gave::Err(e)) => return Err(e),
                    Err(cone_rounds::Gave::Up(why)) => gave_up = Some(why),
                }
            }
            if std::env::var_os("RERAIL_MODE_TRACE").is_some() {
                eprintln!("RERAIL_MODE_TRACE *: the cone's rounds not run: {}", match (&gave_up, &round, &cone_handle) {
                    (Some(why), _, _) => format!("given up ({why})"),
                    (None, None, None) => "no store".to_owned(),
                    (None, None, Some(_)) => "no round program".to_owned(),
                    (None, Some(_), _) => "no final round kept".to_owned(),
                });
            }
            if let Some(why) = &gave_up {
                let mut ledger = load_ledger_in.lock().unwrap_or_else(|e| e.into_inner());
                ledger.restarted = true;
                ledger.relevel = std::mem::take(&mut ledger.bound);
                drop(ledger);
                // What the rounds derived and held on the cone's connection is not the fixpoint's, nor are the inputs
                // they bound there (the corpus's rows with their loads' rows): the fixpoint's are bound again.
                crate::code_rule_dsl::logic::native::component::forget_derived(&db2);
                for (rel, source) in &cone_inputs {
                    modules.bind(&db2, rel, Arc::clone(source))?;
                }
                crate::code_rule_dsl::logic::profile::decision("the cone's rounds (decision 0145)", || format!("given up ({why}): the gated fixpoint runs"));
            }
            // The gated fixpoint, its answers recorded for a closing round.
            asks.borrow_mut().recorded = Some(cone_rounds::Answers::default());
            let mut recording = |rel: &str, rows: &crate::code_rule_dsl::logic::native::component::Asked| -> Result<Vec<(String, crate::code_rule_dsl::logic::native::component::Given)>> { asks.borrow_mut().ask(rel, rows) };
            let mut posting = Posting(&asks);
            let mut fixpoint_keeps = kept_in.clone();
            if let Some(r) = &round {
                fixpoint_keeps.extend(r.asks().cloned());
            }
            load_ledger_in.lock().unwrap_or_else(|e| e.into_inner()).bound = false;
            let mut got = super::run_atoms_native_answering(&lowered_load, &db2, "main", load_stats.clone(), fixpoint_keeps.clone(), &modes, &mut recording, Some(&mut posting), cone_kept.as_mut().map(|k| k as &mut dyn super::KeptStrata), Some(Arc::clone(&vocabulary_cone)))?;
            // Where the budget bound, strata kept from the last run carried its loads, which need not be the nearest
            // ones now: the fixpoint runs again with none kept, its loads in levels (decision 0145).
            let mut cone_strata = cone_kept.as_ref().and_then(|k| k.strata);
            let kept_some = cone_strata.is_some_and(|(ran, all)| ran < all);
            if kept_some && std::mem::take(&mut load_ledger_in.lock().unwrap_or_else(|e| e.into_inner()).bound) {
                crate::code_rule_dsl::logic::profile::decision("the load budget (decision 0145)", || "the budget bound with strata kept from the last run: the cone runs again with none kept".to_owned());
                {
                    let mut ledger = load_ledger_in.lock().unwrap_or_else(|e| e.into_inner());
                    ledger.restarted = true;
                    ledger.relevel = true;
                }
                cone_kept = None;
                asks.borrow_mut().recorded = Some(cone_rounds::Answers::default());
                got = super::run_atoms_native_answering(&lowered_load, &db2, "main", load_stats, fixpoint_keeps, &modes, &mut recording, Some(&mut posting), None, Some(Arc::clone(&vocabulary_cone)))?;
                cone_strata = None;
            }
            let recorded = asks.borrow_mut().recorded.take().unwrap_or_default();
            if let Some(k) = cone_kept {
                k.finish();
            }
            let mut out = Vec::new();
            for rel in &kept_in {
                out.push((rel.clone(), held_source(&db2, &got, rel)?));
            }
            // The closing round over the fixpoint's answers, kept for the next run's rounds; only when the fixpoint
            // ran its strata (a cone kept whole, K3, asked nothing of this run).
            if let (Some(r), Some(on)) = (&round, &on)
                && cone_strata.is_none_or(|(ran, _)| ran > 0)
            {
                let mut asks = BTreeMap::new();
                for ask in r.asks() {
                    asks.insert(ask.clone(), held_rows(&db2, &got, ask, widths[ask.as_str()])?);
                }
                let mut refuse = |all: &[(String, crate::code_rule_dsl::logic::native::component::Asked)]| -> Result<Vec<Vec<(String, crate::code_rule_dsl::logic::native::component::Given)>>> { Err(Error::Plan(format!("the closing round asked {}", all.iter().map(|(r, _)| r.as_str()).collect::<Vec<_>>().join(", ")))) };
                match r.run(on, &rounds_in, cone_rounds::Start::Closing(asks), recorded, &mut refuse) {
                    Ok(done) => {
                        crate::code_rule_dsl::logic::profile::decision("the cone's rounds (decision 0145)", || format!("closing round over the fixpoint's answers kept ({} of {} strata; {} rows written back)", done.strata.0, done.strata.1, done.written));
                        *rounds_world_in.lock().unwrap_or_else(|e| e.into_inner()) = Some(done.world);
                    }
                    Err(cone_rounds::Gave::Up(why)) => crate::code_rule_dsl::logic::profile::decision("the cone's rounds (decision 0145)", || format!("the closing round is not kept: {why}")),
                    Err(cone_rounds::Gave::Err(e)) => crate::code_rule_dsl::logic::profile::decision("the cone's rounds (decision 0145)", || format!("the closing round failed: {e}")),
                }
            }
            drop(statements);
            drop(modules);
            connections::Cone::finish(&cone_slot, cone_kept_conns, &db_path, db2, cone_store.zip(cone_handle));
            Ok((out, cone_strata, 0))
        });
        // The answers turn request atoms back into text, warm runs included (nothing else registers them then).
        crate::code_rule_dsl::logic::native::register_symbols(db)?;
        let text = |atom: i64| -> Result<String> { Ok(crate::code_rule_dsl::logic::native::sym_text_of(db, atom)?) };
        let atoms = |texts: &[&str]| -> Result<Vector<i64>> { Ok(crate::code_rule_dsl::logic::native::intern_batch(db, texts.iter().copied())?) };
        let mut pauses = 0;
        // The load budget's levels (decision 0145): the loads held back until the cone is quiet, and the levels taken.
        let levels = std::env::var("RERAIL_LOAD_LEVELS").map_or(true, |v| v != "off");
        let mut held: std::collections::HashSet<Vector<i64>> = std::collections::HashSet::new();
        let mut load_levels = 0usize;
        // Where an answer's time goes (decision 0114 §6): reported once the cone ends.
        let times = std::cell::RefCell::new(AnswerTimes::default());
        let active_inventory = std::cell::OnceCell::new();
        let mut payloads = git_content::Reader::default();
        let mut answer_one = |rel: &str, rows: &crate::code_rule_dsl::logic::native::component::Asked, process: &mut dyn FnMut(Step) -> Result<Option<(Task, Ctx)>>| -> Result<Vec<(String, crate::code_rule_dsl::logic::native::component::Given)>> {
            pauses += 1;
            let t_call = std::time::Instant::now();
            let _counted = Finally(|| {
                let mut t = times.borrow_mut();
                t.calls += 1;
                t.rows += rows.len();
                t.total += t_call.elapsed().as_secs_f64();
            });
            if rel == git_content::REQUEST {
                let mut out = Vec::with_capacity(rows.len());
                for row in rows.iter() {
                    let [r, id, offset, length] = &row[..] else { return Err(Error::Plan("invalid payload request".into())); };
                    let (repo, oid) = (text(*r)?, text(*id)?);
                    let a = payloads.read(world.git(), store, &late_sources, &repo, &oid, *offset, *length)?;
                    world.consulted_lookup(git::OBJECT, &repo, &oid, a.storage.clone());
                    let values = atoms(&[&a.kind, &a.handle, &a.bytes, a.status, &a.storage])?;
                    out.push(rerail_blocks::vector![*r, *id, *offset, *length, values[0], values[1], a.size, values[2], values[3], values[4]]);
                }
                return Ok(vec![(git_content::ANSWER.to_owned(), out.into())]);
            }
            // A language's answer (`answerers`): the relations of it the program reads, each row led by the request's key.
            if let Some(answerer) = crate::code_rule_dsl::language::answerer(rel) {
                let _s = crate::code_rule_dsl::logic::profile::span(|| format!("answer {rel}"));
                let wanted: Vec<&str> = answerer.produces().iter().copied().filter(|r| world_rels.iter().any(|(w, _)| w == r)).collect();
                use crate::code_rule_dsl::language::Cell;
                struct Files<'w>(&'w mut world::World);
                impl crate::code_rule_dsl::language::Reader for Files<'_> {
                    fn bytes(&mut self, path: &str) -> Option<Vec<u8>> {
                        self.0.bytes(path)
                    }
                }
                let mut cells: Vec<(&'static str, usize, Vec<Cell>)> = Vec::new();
                for (k, row) in rows.iter().enumerate() {
                    let key: Vec<String> = row.iter().map(|a| text(*a)).collect::<Result<_>>()?;
                    let key: Vec<&str> = key.iter().map(String::as_str).collect();
                    answerer.answer(&key, &mut Files(&mut world), &|r| wanted.contains(&r), &mut |r, c| cells.push((r, k, c.to_vec())));
                    language_asked.push((rel.to_owned(), key[0].to_owned()));
                }
                let texts: Vec<&str> = cells.iter().flat_map(|(_, _, c)| c.iter().filter_map(|c| if let Cell::Text(t) = c { Some(t.as_str()) } else { None })).collect();
                let mut atoms = atoms(&texts)?.into_iter();
                let mut out: BTreeMap<&str, Vec<Vector<i64>>> = wanted.iter().map(|r| (*r, Vec::new())).collect();
                for (r, k, c) in &cells {
                    let row = rows.row(*k).iter().copied().chain(c.iter().map(|c| match c { Cell::Int(i) => *i, Cell::Text(_) => atoms.next().expect("an atom a text") })).collect();
                    out.entry(r).or_default().push(row);
                }
                return Ok(out.into_iter().map(|(r, rows)| (r.to_owned(), rows.into())).collect());
            }
            if matches!(rel, git::REVISION | git::REPO_REVISION | git::OBJECT) {
                let mut out = Vec::new();
                for row in rows.iter() {
                    let [repo, arg] = &row[..] else { return Err(Error::Plan(format!("{rel} takes a repository and a key"))); };
                    let key = text(*repo)?;
                    let arg_text = text(*arg)?;
                    if rel != git::OBJECT {
                        let (id, status) = world.git_revision(rel, &key, &arg_text);
                        let values = atoms(&[&id, status])?;
                        out.push(rerail_blocks::vector![*repo, *arg, values[0], values[1]]);
                    } else {
                        for record in world.git_object(&key, &arg_text) {
                            let values = atoms(&[record.field, &record.first, &record.second])?;
                            out.push(rerail_blocks::vector![*repo, *arg, values[0], record.position, values[1], values[2], record.number, record.offset]);
                        }
                    }
                }
                let answer = match rel { git::REVISION => "git_view_revision_of", git::REPO_REVISION => "git_revision_of", _ => "git_object_of" };
                return Ok(vec![(answer.to_owned(), out.into())]);
            }
            if rel == crate::code_rule_dsl::logic::rr::INTERFACE_REQUEST {
                let mut out = Vec::new();
                for row in rows.iter() {
                    if let Some(d) = world.interface(&text(row[0])?) {
                        out.push(rerail_blocks::vector![row[0], atoms(&[d.as_str()])?[0]]);
                    }
                }
                return Ok(vec![(crate::code_rule_dsl::logic::rr::INTERFACE.to_owned(), out.into())]);
            }
            if rel == crate::code_rule_dsl::logic::rr::TAIL_REQUEST {
                // Each module's tail asked, in rank order: its scope's tails, which rank below it, are made first
                // (decision 0639 §6a).
                let _s = crate::code_rule_dsl::logic::profile::span(|| format!("answer {rel}: modules tailed"));
                let mut asked: Vec<_> = rows.iter().collect();
                asked.sort_by_key(|r| r.get(1).copied().unwrap_or_default());
                let mut out = Vec::new();
                for row in asked {
                    let [tail, _, key, files, scope, reached, scope_tails, linked] = &row[..] else { return Err(Error::Plan(format!("{rel} takes a tail key, a rank, a key, files, a scope, its files, its tails and its scope in link order"))); };
                    let tail_text = text(*tail)?;
                    // A module that does not tail is not answered: a program that reads it tails it where it reads
                    // it, and meets the error there.
                    let image = match crate::code_rule_dsl::logic::rr::tail_planned_module(&tail_text, &text(*key)?, &text(*files)?, &text(*scope)?, &text(*reached)?, &text(*scope_tails)?, &text(*linked)?) {
                        Ok(image) => image,
                        Err(e) => {
                            crate::code_rule_dsl::logic::profile::decision("a module phase 0 could not tail (decision 0639 §6a)", || e.to_string());
                            continue;
                        }
                    };
                    world.consulted_lookup(rel, &tail_text, "", "held".to_owned());
                    out.push(rerail_blocks::vector![*tail, atoms(&[image.as_str()])?[0]]);
                }
                return Ok(vec![(crate::code_rule_dsl::logic::rr::TAILED.to_owned(), out.into())]);
            }
            if rel == crate::code_rule_dsl::logic::rr::LOWER_REQUEST {
                // Each module asked, in rank order: its scope's images, which rank below it, are made first
                // (decision 0639 §3).
                let _s = crate::code_rule_dsl::logic::profile::span(|| format!("answer {rel}: modules lowered"));
                let mut asked: Vec<_> = rows.iter().collect();
                asked.sort_by_key(|r| r.get(1).copied().unwrap_or_default());
                let mut out = Vec::new();
                for row in asked {
                    let [key, _, files, scope, reached] = &row[..] else { return Err(Error::Plan(format!("{rel} takes a key, a rank, files, a scope and its files"))); };
                    let key_text = text(*key)?;
                    // A module that does not lower is not answered: a program that reads it lowers it where it
                    // reads it, and meets the error there, in its own place.
                    let image = match crate::code_rule_dsl::logic::rr::lower_planned_module(&key_text, &text(*files)?, &text(*scope)?, &text(*reached)?) {
                        Ok(image) => image,
                        Err(e) => {
                            crate::code_rule_dsl::logic::profile::decision("a module phase 0 could not lower (decision 0639 §3)", || e.to_string());
                            continue;
                        }
                    };
                    world.consulted_lookup(rel, &key_text, "", "held".to_owned());
                    out.push(rerail_blocks::vector![*key, atoms(&[image.as_str()])?[0]]);
                }
                return Ok(vec![(crate::code_rule_dsl::logic::rr::LOWERED.to_owned(), out.into())]);
            }
            if rel == analysis_history::REQUEST {
                let mut out = Vec::new();
                for row in rows.iter() {
                    let [kind, key] = &row[..] else { return Err(Error::Plan("analysis_history_request takes a kind and a key".into())); };
                    let (kind, key) = (text(*kind)?, text(*key)?);
                    let (records, digest) = analysis_history::requested(&kind, &key)?;
                    world.consulted_lookup(rel, &kind, &key, digest);
                    for record in records {
                        out.push(atoms(&record.each_ref().map(String::as_str))?);
                    }
                }
                return Ok(vec![(analysis_history::ANSWER.to_owned(), out.into())]);
            }
            if rel == git::INVENTORY_CHILD {
                let mut out = Vec::new();
                for row in rows.iter() {
                    let [repo, selection, directory, name, mode, encoding] = &row[..] else {
                        return Err(Error::Plan(format!("{rel}: invalid child request")));
                    };
                    let Some((r, s)) = active_inventory.get_or_init(|| crate::git_workspace::snapshot::inventory_request_key(root)) else { continue };
                    if text(*repo)? != *r || text(*selection)? != *s { continue; }
                    if let Some(path) = world.inventory_child(
                        &text(*directory)?, &text(*name)?, *mode, text(*encoding)? == "bytes",
                    ).map_err(Error::Plan)? {
                        let mut found = Vector::from(&row[..]);
                        found.extend(atoms(&[&path])?);
                        out.push(found);
                    }
                }
                return Ok(vec![("git_inventory_child_of".to_owned(), out.into())]);
            }
            if let Some((produced, _)) = WORLD.iter().find(|(_, req)| *req == rel) {
                let _s = crate::code_rule_dsl::logic::profile::span(|| format!("answer {rel}"));
                let mut out = Vec::new();
                for row in rows.iter() {
                    let asked = text(row[0])?;
                    if *produced == "dir_entry" {
                        let entries = world.dir(&asked);
                        let names: Vec<&str> = entries.iter().map(|(n, _)| n.as_str()).collect();
                        for ((_, is_dir), name) in entries.iter().zip(atoms(&names)?) {
                            out.push(rerail_blocks::vector![row[0], name, i64::from(*is_dir)]);
                        }
                    } else if *produced == "module_target" {
                        if let Some(file) = world.module(&asked) {
                            out.push(rerail_blocks::vector![row[0], atoms(&[file.as_str()])?[0]]);
                        }
                    } else if *produced == "file_digest" {
                        if let Some(d) = world.digest(&asked) {
                            out.push(rerail_blocks::vector![row[0], atoms(&[d.as_str()])?[0]]);
                        }
                    } else {
                        let lines = world.file(&asked);
                        let texts: Vec<&str> = lines.iter().map(String::as_str).collect();
                        for (i, line) in atoms(&texts)?.into_iter().enumerate() {
                            out.push(rerail_blocks::vector![row[0], i as i64 + 1, line]);
                        }
                    }
                }
                return Ok(vec![((*produced).to_owned(), out.into())]);
            }
            if rel != world::LOAD {
                return Err(Error::Plan(format!("{rel}: a request this run does not answer")));
            }
            let _s = crate::code_rule_dsl::logic::profile::span(|| format!("answer {rel}"));
            // The load budget's levels (decision 0145): a fresh cone holds back each load the budget bounds until it
            // is otherwise quiet, then takes the loads held back together. The k-th quiet point's loads are those k
            // loads from the corpus, so where the budget binds the loads taken are the nearest, whatever the order
            // they were asked in. The rounds answer at once, and give up where the budget binds (`LoadLedger::bound`).
            // `RERAIL_LOAD_LEVELS=off` answers every load at once.
            let in_rounds = {
                let mut ledger = load_ledger.lock().unwrap_or_else(|e| e.into_inner());
                if std::mem::take(&mut ledger.relevel) {
                    // The cone runs again in levels: what was loaded from beyond the corpus is taken back, and asked
                    // again level by level.
                    held.clear();
                    let n = world.take_back_libraries();
                    crate::code_rule_dsl::logic::profile::decision("the load budget (decision 0145)", || format!("loaded past the budget out of level order: {n} documents taken back, to be loaded again level by level"));
                }
                ledger.rounds
            };
            let mut hold: Vec<Vector<i64>> = Vec::new();
            // The rows answered now, by their place among those asked (decision 0353 step 8: read where they lie).
            let mut now: Vec<usize> = Vec::new();
            // Each request's path, resolved once (`World::resolve`), by its path's atom.
            // Resolved together: their `realpath`s at once on the pool (notes/t40).
            let mut resolved: HashMap<i64, Option<std::path::PathBuf>> = if no_loads {
                HashMap::new()
            } else {
                let asked: Vec<String> = rows.iter().map(|r| text(r[0])).collect::<Result<_>>()?;
                rows.iter().map(|r| r[0]).zip(world.resolve_all(&asked)).collect()
            };
            if levels && !in_rounds && !no_loads {
                let mut quiet = false;
                for (i, row) in rows.iter().enumerate() {
                    let at = resolved.get(&row[0]).cloned().flatten();
                    let bounded = world.bounded(at.as_deref());
                    if !bounded {
                        now.push(i);
                    } else if held.remove(&row[..]) {
                        quiet = true;
                        now.push(i);
                    } else {
                        hold.push(Vector::from(&row[..]));
                    }
                }
                if !hold.is_empty() {
                    held.extend(hold.iter().cloned());
                } else if quiet {
                    load_levels += 1;
                }
            } else {
                now.extend(0..rows.len());
            }
            let over_before = world.over_budget;
            let asked_now = rows;
            let mut out = 'load: {
            let mut fresh = Vec::new();
            let mut fresh_files: Vector<i64> = rerail_blocks::vector::Vector::new();
            let mut again: std::collections::HashSet<i64> = std::collections::HashSet::new();
            let mut loaded_rows = Vec::new();
            // A run of some documents on their own (`phases::maintain`) follows no load: the documents loaded are the
            // last run's, kept.
            // Taken in an order of the requests themselves, not of their atoms: where the load budget binds, a
            // top-level module before a submodule, then by module and path (decision 0145).
            let mut asked_rows: Vec<(String, String, String, crate::code_rule_dsl::facts::rows::Row)> = Vec::new();
            for row in now.iter().filter(|_| !no_loads).map(|&i| asked_now.row(i)) {
                asked_rows.push((text(row[0])?, text(row[1])?, text(row[2])?, row));
            }
            asked_rows.sort_by(|a, b| (a.1.matches('.').count(), &a.1, &a.0).cmp(&(b.1.matches('.').count(), &b.1, &b.0)));
            let t_take = std::time::Instant::now();
            let _taken = Finally(|| times.borrow_mut().take += t_take.elapsed().as_secs_f64());
            // The loads the rounds took back since the last answer free their places in the budget.
            let taken_back = std::mem::take(&mut load_ledger.lock().unwrap_or_else(|e| e.into_inner()).taken_back);
            for file in taken_back {
                world.unload(&text(file)?);
            }
            for (asked, module, grammar, row) in asked_rows {
                let at = resolved.remove(&row[0]).unwrap_or_else(|| world.resolve(&asked));
                // A load asked again (its stratum's requests answered again, t33 K3) is answered alike: the same
                // document, its rows from the exports, not sent again. So is one taken back and asked again.
                if let Some(doc) = world.loaded_as(at.as_deref()).or_else(|| world.reload(at.as_deref())) {
                    if let Some((key, _)) = loaded_docs.iter().find(|(_, p)| *p == doc.path) {
                        let file = atoms(&[doc.path.as_str()])?[0];
                        loaded_rows.push(rerail_blocks::vector![file, row[1], row[2]]);
                        load_ledger.lock().unwrap_or_else(|e| e.into_inner()).documents.insert(file, *key);
                        again.insert(*key);
                    }
                    continue;
                }
                if let Some(doc) = world.load(&asked, at.as_deref(), &module, &grammar, label, &corpus) {
                    let file = atoms(&[doc.path.as_str()])?[0];
                    loaded_rows.push(rerail_blocks::vector![file, row[1], row[2]]);
                    fresh_files.push(file);
                    fresh.push(doc);
                }
            }
            let mut out = vec![(world::LOADED.to_owned(), crate::code_rule_dsl::logic::native::component::Given::from(loaded_rows))];
            if fresh.is_empty() && again.is_empty() {
                out.extend(per_file.iter().map(|r| (r.clone(), crate::code_rule_dsl::logic::native::component::Given::default())));
                break 'load out;
            }
            if fresh.is_empty() {
                for rel in &per_file {
                    let at = split.locations.get(rel).and_then(|l| l.first().copied()).ok_or_else(|| Error::Plan(format!("{rel}: no location column")))?;
                    let width = pf.width(rel);
                    out.push((rel.clone(), exports.borrow().rows_of(rel, width, at, &again)));
                }
                break 'load out;
            }
            // A document's key is its path's in the store (AD-017).
            let keys = memo::doc_keys(&guest_keys, &fresh.iter().map(|d| d.path.clone()).collect::<Vec<_>>());
            loaded_docs.extend(keys.iter().copied().zip(fresh.iter().map(|d| d.path.clone())));
            load_ledger.lock().unwrap_or_else(|e| e.into_inner()).documents.extend(fresh_files.iter().copied().zip(keys.iter().copied()));
            {
                let mut t = times.borrow_mut();
                t.fresh += fresh.len();
                t.again += again.len();
            }
            drop(_taken);
            docs_tx.send(keys.iter().copied().zip(fresh).map(|(k, d)| (k, d.path, Some(Arc::from(d.module.as_str())))).collect()).map_err(|_| Error::Plan("the chunk builder ended".to_owned()))?;
            // The chunks' file-local evaluation, at once on the pool as the run's chunks are (decision 0292 §2), each
            // begun and filed here (`process`), apart from the wait for them to be built and evaluated.
            let t_drain = std::time::Instant::now();
            let mut evaluate = 0.0;
            let drained = drain(&mut |s: Step| {
                let t = std::time::Instant::now();
                let r = process(s);
                evaluate += t.elapsed().as_secs_f64();
                r
            }, true);
            {
                let mut t = times.borrow_mut();
                t.evaluate += evaluate;
                t.built += t_drain.elapsed().as_secs_f64() - evaluate;
            }
            if !drained? {
                return Err(Error::Plan("the chunk builder ended before a load's documents".to_owned()));
            }
            let t_rows = std::time::Instant::now();
            let _rows = Finally(|| times.borrow_mut().rows_of += t_rows.elapsed().as_secs_f64());
            // The new documents' rows of the per-file relations the cone reads, from the exports the chunks added
            // (`exports`, held in memory), by their first location column.
            let mut new: std::collections::HashSet<i64> = keys.iter().copied().collect();
            new.extend(again);
            for rel in &per_file {
                let at = split.locations.get(rel).and_then(|l| l.first().copied()).ok_or_else(|| Error::Plan(format!("{rel}: no location column")))?;
                let width = pf.width(rel);
                out.push((rel.clone(), exports.borrow().rows_of(rel, width, at, &new)));
            }
            out
            };
            if world.over_budget > over_before {
                load_ledger.lock().unwrap_or_else(|e| e.into_inner()).bound = true;
            }
            if !hold.is_empty() {
                out.push((format!("{}{rel}", crate::code_rule_dsl::logic::answers::HELD_BACK), hold.into()));
            }
            Ok(out)
        };
        let mut idle = 0.0;
        let mut held_calls: Vec<(u64, String, crate::code_rule_dsl::logic::native::component::Asked)> = Vec::new();
        while let Some((ticket, rel, rows)) = {
            let t = std::time::Instant::now();
            let got = cone.wait_for("the main thread: the cone's requests", || match ask_rx.try_recv() {
                Ok(asked) => Some(Some(asked)),
                Err(std::sync::mpsc::TryRecvError::Empty) => None,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => Some(None),
            });
            idle += t.elapsed().as_secs_f64();
            got
        } {
            // The rounds gave up: the fresh cone's answers are the run's, not those given to the rounds.
            if std::mem::take(&mut load_ledger.lock().unwrap_or_else(|e| e.into_inner()).restarted) {
                for rows in answered.values_mut() {
                    rows.clear();
                }
            }
            // Callables' requests are held until the cone waits, then answered together (`Calls::answer_all`): one
            // entry of each holder for every callable's requests of its files.
            let replies: Vec<(u64, std::result::Result<Vec<(String, crate::code_rule_dsl::logic::native::component::Given)>, String>)> = if rel == CONE_WAITS {
                if held_calls.is_empty() {
                    continue;
                }
                let held = std::mem::take(&mut held_calls);
                let c = calls.as_mut().expect("a callable's request held");
                let state = call_held.borrow();
                let unheld = held.iter().find_map(|(_, r, rows)| state.unheld_of(rows).map(|at| (r.clone(), at)));
                let given = match unheld {
                    Some((r, at)) => Err(format!("{r}: a call into document {}, a partial memo hit (decision 0225 §2), whose rows are not held for calls", memo::document_of(at))),
                    None => c.answer_all(&held.iter().map(|(_, r, rows)| (r.as_str(), rows)).collect::<Vec<_>>(), &*state).map_err(|e| e.to_string()),
                };
                match given {
                    Ok(given) => held.iter().map(|(t, _, _)| *t).zip(given.into_iter().map(Ok)).collect(),
                    Err(e) => held.iter().map(|(t, _, _)| (*t, Err(e.clone()))).collect(),
                }
            } else if calls.as_ref().is_some_and(|c| c.answers(&rel)) {
                held_calls.push((ticket, rel, rows));
                continue;
            } else {
                vec![(ticket, answer_one(&rel, &rows, &mut process).map_err(|e| e.to_string()))]
            };
            let mut closed = false;
            for (ticket, reply) in replies {
                if let Ok(given) = &reply {
                    for (r, rows) in given {
                        if let Some(kept) = answered.get_mut(r) {
                            kept.extend(rows.iter().cloned());
                        }
                    }
                }
                closed |= reply_tx.send((ticket, reply)).is_err();
            }
            if closed {
                break;
            }
        }
        drop(reply_tx);
        drop(answer_one);
        // What the calls did (the spike's counters, per run).
        if let Some(c) = &calls {
            crate::code_rule_dsl::logic::profile::decision("callable relations' calls", || format!("{}; {} files' rows held", c.counts.text(), call_held.borrow().documents()));
        }
        if load_levels > 0 {
            crate::code_rule_dsl::logic::profile::decision("the load budget (decision 0145)", || format!("loads taken in {load_levels} levels, each once the cone was otherwise quiet; {} past the budget", world.over_budget));
        }
        {
            let mut t = times.into_inner();
            t.idle = idle;
            t.report();
        }
        close_workers();
        (loading_rows, cone_kept, cone_rounds) = cone.join().map_err(|_| Error::Plan("the cone of requests panicked".to_owned()))??;
        // The documents the rounds loaded and took back (decision 0145): neither the run's documents nor rows of its
        // exports.
        let mut gone = std::mem::take(&mut *rounds_withdrawn.lock().unwrap_or_else(|e| e.into_inner()));
        // And any document taken back and not loaded again (the budget's levels after the rounds gave up).
        let taken: std::collections::HashSet<&String> = world.taken_paths().collect();
        gone.extend(loaded_docs.iter().filter(|(_, p)| taken.contains(p)).map(|(d, _)| *d));
        if !gone.is_empty() {
            loaded_docs.retain(|(d, _)| !gone.contains(d));
            withdrawn.extend(gone.iter().copied());
            for rel in &per_file {
                let width = load_f.arity(rel).expect("a declared relation");
                let at = split.locations.get(rel).and_then(|l| l.first().copied()).unwrap_or(0);
                // Kept rows beside the run's (`Base`): the documents are gone from both, and patched out at the waves' end.
                if exports.borrow_mut().withdraw(rel, at, &gone) {
                    continue;
                }
                let held = exports.borrow().snapshot(rel, width);
                let mut row = rerail_blocks::vector![0i64; width];
                let all: Vector<usize> = (0..width).collect();
                let mut kept_rows = Vec::with_capacity(held.len());
                for i in 0..held.len() {
                    held.row_at(i, &all, &mut row);
                    if width == 0 || !gone.contains(&memo::document_of(row[at])) {
                        kept_rows.push(row.clone());
                    }
                }
                exports.borrow_mut().install(rel, width, cone_rounds::of_rows(width, kept_rows.iter().map(|r| &r[..])));
            }
            crate::code_rule_dsl::logic::profile::decision("the cone's rounds (decision 0145)", || format!("{} documents loaded and taken back: no load the run's own rows ask for names them", gone.len()));
        }
        // The rounds kept: the journal's cursors of the roots read this run are recorded with them (a root not read
        // this run keeps the cursor it was recorded with: what changed since is still named from there).
        if let (Some(key), Some(world)) = (&rounds_record, *rounds_world.lock().unwrap_or_else(|e| e.into_inner())) {
            observe(|o| {
                let mut at = o.watched();
                for (root, cursor) in rounds_journal.iter().flat_map(|(old, _, _)| old) {
                    if !at.iter().any(|(r, _)| r == root) {
                        at.push((root.clone(), cursor.clone()));
                    }
                }
                if !at.is_empty() {
                    let cursors: Vec<String> = at.iter().map(|(_, c)| c.clone()).collect();
                    let roots: Vec<String> = at.iter().map(|(r, _)| r.to_string_lossy().into_owned()).collect();
                    // With the key its frames are kept under, which the run's manifest names: collection drops the
                    // record once no kept manifest does (decision 0252, `observe::collect`).
                    let plans: Vec<String> = rounds_key.iter().flat_map(|k| ["plan".to_owned(), String::new(), crate::content_store::observe::hex(k)]).collect();
                    o.put_run_record(key, &reuse::encode_lists(&[&cursors[..], &roots[..], &plans[..]]), &world.to_le_bytes());
                }
            });
        }
        // What the main thread answered, for the relations the cone did not hand on whole (its rounds do).
        for (rel, rows) in answered {
            if !loading_rows.iter().any(|(r, _)| *r == rel) {
                let width = load_f.arity(&rel).expect("a relation of the cone");
                loading_rows.push((rel, rows_source(width, &rows)));
            }
        }
        // Every file seen: the keeper ends here, so the digests read the run's exports (the counted ones).
        finished = Some(finish()?);
        cone_inputs = cone_digests(&exports.borrow(), &per_file, &split.locations, &pf, docs.iter().chain(&loaded_docs))?;
        let summary = world.summary(pauses);
        if let Ok(mut reads) = kept_lookup_reads.lock() {
            for (operation, domain, key, digest) in reads.drain(..) {
                world.consulted_lookup(operation, &domain, &key, digest);
            }
        }
        consulted.extend(world.consulted());
        crate::code_rule_dsl::logic::profile::decision("file system and loaded documents (t21)", || summary);
    } else {
        // No requests: no cone, so each document reads into it nothing.
        cone_inputs = docs.iter().map(|(_, p)| (p.clone(), String::new())).collect();
    }
    close_workers();
    // The builder ends with its channel.
    docs_out = None;
    drop(docs_out);
    main_doing.set("done");
    crate::code_rule_dsl::logic::profile::wait("the worker's end", &worker_doing, || {
        rerail_accel::exec::help_until_as("the main thread: the builder's end", || {
            builder.advance(jobs);
            builder.cut.lock().ended.then_some(())
        })
    });
    // The builder's CPU: its own steps and its documents' jobs as parse time, its chunks' projections as batch time.
    let mut c = builder.cut.lock();
    let jobs_cpu = *builder.jobs_cpu.lock();
    crate::code_rule_dsl::logic::profile::decision("input scheduling", || serde_json::json!({
        "root":root,"buildJobs":builder.build_jobs.load(std::sync::atomic::Ordering::Relaxed),
        "cachedDocuments":builder.ready_hits.load(std::sync::atomic::Ordering::Relaxed)
    }).to_string());
    Ok(((c.parse.0 + jobs_cpu.0, c.parse.1 + jobs_cpu.1), c.batch, std::mem::take(&mut c.read_sources), std::mem::take(&mut c.read_unstored)))
    })?;
    (parse_cpu.0, parse_cpu.1, batch_cpu.0, batch_cpu.1) = (worker_cpu.0.0, worker_cpu.0.1, worker_cpu.1.0, worker_cpu.1.1);
    // The loaded documents are the run's documents from here on; their rows are not its findings.
    for (d, p) in &loaded_docs {
        paths.insert(*d, p.clone());
        loaded_keys.insert(*d);
    }
    docs.extend(loaded_docs.iter().cloned());
    // The run's manifest, then collection in the background while the cross-file part runs (decision 0053).
    let mut run_sources = worker_cpu.2.clone();
    run_sources.extend(program_sources.iter().copied());
    // The contents named by their digests: their sources found behind the run's writes, before the manifest's.
    if recording {
        memo::named_digests(store, worker_cpu.3.clone());
    }
    // Publish all source references before releasing the lease and starting collection (decision 0053).
    // The memo's relations, named and typed, so a SQL session can read the run's frames (docs/sql-access).
    // An export's entry holds rows (its columns, as JSON); a file-local output's holds lines (`{"lines": columns}`).
    // Each column by its declared type (`Field::ColumnTypes`), where the engine's names collapse it: a reader takes a
    // place's or a document key's values as naming a document, and reads its rows from that document's frame alone.
    let column_types = ProgramFields::column_types(pf.v);
    let columns = |rel: &str| {
        pf.columns(rel).map(|cols| {
            let declared = column_types.get(rel);
            cols.into_iter().enumerate().map(|(i, (c, t))| (c, declared.and_then(|d| d.get(&i)).map_or(t, String::as_str))).collect::<Vec<_>>()
        })
    };
    let mut relations: Vec<(String, String)> = split
        .exports
        .iter()
        .filter_map(|rel| columns(rel).map(|cols| (rel.clone(), serde_json::to_string(&cols).unwrap_or_default())))
        .collect();
    for rel in &local_outputs {
        if let Some(cols) = columns(rel).filter(|_| !relations.iter().any(|(r, _)| r == rel)) {
            relations.push((rel.clone(), serde_json::json!({ "lines": cols }).to_string()));
        }
    }
    // With the cross-file memo, the manifest also names the components' stored rows (decision 0076), known only
    // after the cross-file part: published then, the lease held until. So with a durable store: the cross part's
    // key (`part_keys`) is known only once it runs, and the manifest is what keeps its frames (decision 0227). Named
    // before it, a phase's or phase 0's cross part was named by no manifest, and collected after every cold run.
    // The guests' keys the run claimed, in its record (decision 0391), before the manifest's item.
    if recording && let Some(cache) = tapes.as_ref() {
        cache.record_guest_keys();
    }
    let mut publish_later = None;
    let mut collecting = if recording && durable.is_none() {
        record_run(store, root, &run_sources, &memo_program, &program_plans.iter().chain(&nested_plans).chain(part_keys.lock().expect("the parts' keys").iter()).chain(kept_runs.lock().expect("the kept runs").iter()).copied().collect::<Vec<_>>(), Some(lane), policy, &relations, &late_sources, reading, !phases::in_phase() && !phase0::active() && options.get(constants::OWN).is_none())?
    } else if recording {
        publish_later = Some((relations, reading));
        None
    } else {
        drop(reading);
        None
    };
    statements.enter("stats");
    // Decision 0458: the corpus batch, every file's documents, which the cross part reads its base relations off as a
    // chunk reads its own. The evaluated chunks handed theirs on; a memo hit's is made from its stored tape (parsed
    // again, in memory, where the store has none), its guests from the requests its entry kept. Nothing is read from
    // SQL here (decision 0104): the tapes were read with the misses'.
    // The documents of `source` made from its tape `frame` (parsed in memory where there is none, `hit_document`):
    // a file's, or a host file's text and tree (decision 0512); none for a text file that is not UTF-8.
    let doc_of = |key: i64, path: &str, module: Option<Arc<str>>, source: String, frame: Option<&crate::content_store::TapeFrame>| -> Result<Vec<syntax::Document>> {
        let how = HitBuild { root, label, tapes: tapes.as_ref(), keep_tapes, unpackaged: unpackaged.contains(path), split: host(path).then_some((&guest_keys, projection.shape, local_seen)) };
        hit_document(&how, key, path, module, source, frame)
    };
    // The tape values the chunks' fixpoints admitted (`memo::VALUES`), in the order answered, as `Guests::admit` and
    // `Guests::admit_value` made them: each tape found by its text among the root's last runs' and its source named
    // (decision 0431 R6). A request at a value waits for that value.
    let with_values = |docs: &mut Vec<syntax::Document>, values: Vec<output::Rows>| -> Result<()> {
        let mut pending: Vec<memo::Answered> = values.iter().flat_map(memo::Answered::read).collect();
        if pending.is_empty() {
            return Ok(());
        }
        let mut made = guests::Guests::new(label, projection.shape, Arc::clone(&guest_keys));
        made.seed(docs);
        while !pending.is_empty() {
            let before = pending.len();
            let mut waiting = Vec::new();
            for asked in pending {
                if !docs.iter().any(|d| i64::from(d.key) == memo::document_of(asked.at())) {
                    waiting.push(asked);
                    continue;
                }
                match asked {
                    memo::Answered::Embed { at, grammar, .. } => {
                        made.admit(docs, at, &grammar, &guest_parses).map_err(Error::Plan)?;
                    }
                    memo::Answered::Value(request) => {
                        made.admit_value(docs, request, &guest_parses).map_err(Error::Plan)?;
                    }
                }
            }
            if waiting.len() == before {
                break;
            }
            pending = waiting;
        }
        Ok(())
    };
    // A run that listed its files as it went compares them with the table now, from the contents its chunks found.
    // Inside another run's waves (a load's run, phase 1's), where the store is not read (decision 0104), it reads the
    // old documents where the table's places name them (decision 0494 step 4 part 2).
    if !base_known {
        let now_of: HashMap<String, (i64, Option<memo::Content>)> = run_docs_held.lock().expect("the run's documents").iter().map(|(p, (c, k))| (p.clone(), (*k, Some(*c)))).collect();
        old_base = base_compare(now_of)?;
    }
    // The changed files' documents now, guests with them (decision 0458): a base relation's new version.
    let mut changed_docs: Vec<syntax::Input> = Vec::new();
    // The documents of the corpus batch now, and (a session's) of its last run's, by key and digest: a document the
    // other holds alike is unchanged, whichever file's path it is filed under (a guest two files ask for is one
    // document, under either's path), so it is no version's (decision 0458).
    let mut corpus_ids: HashSet<(u32, [u8; 32])> = HashSet::new();
    let mut corpus_digest = 0u64;
    let mut corpus_batch: Option<Arc<syntax::Batch>> = None;
    // The memo hits' documents built from a kept tape, and parsed again, made then or when first read (`syntax::Pending`);
    // those a session held (`Report::corpus_docs`).
    let hit_docs_built = Arc::new((std::sync::atomic::AtomicUsize::new(0), std::sync::atomic::AtomicUsize::new(0)));
    // The corpus batch makes the chunks' projection (decision 0458): a span the cross part reads (a line's `line`,
    // a comment's `col`) is made only where its relation is, and the file-local part names them. Not what makes no
    // span and the cross part does not read: the tree digests (every node's hash), the text tests and the `ast`
    // matchers. The old and new batches of an edit are made the same way, so their columns are the batch's.
    let cross_reads: BTreeSet<String> = stored.iter().map(|(r, _)| r.clone()).collect();
    let cross_projection = {
        let mut p = projection.clone();
        if let Some(reads) = &mut p.reads {
            reads.retain(|r| !matches!(r.as_str(), "tree_digest" | "def_digest") || cross_reads.contains(r));
        }
        p
    };
    let cross_vocabulary = if vocabulary.tests.iter().any(|(t, _)| cross_reads.contains(t)) {
        Arc::clone(&vocabulary)
    } else {
        Arc::new(crate::code_rule_dsl::logic::strings::Vocabulary::from_parts(Vec::new(), Vec::new(), vocabulary.matches.clone(), vocabulary.markers.clone()))
    };
    let cross_matchers = if cross_reads.iter().any(|r| r.starts_with(matchers::PREFIX)) { chunk_matchers.clone() } else { syntax::Matchers::default() };
    let corpus_sources: HashMap<String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> = if stored.is_empty() || docs.is_empty() {
        HashMap::new()
    } else {
        use rayon::prelude::*;
        let _s = crate::code_rule_dsl::logic::profile::span(|| "the corpus batch (decision 0458)".into());
        let hits = std::mem::take(&mut corpus_hits);
        let now_docs: input_delta::Docs = run_docs_held.lock().expect("the run's documents").clone();
        let tapes_of = std::mem::take(&mut *hit_tapes.lock());
        // Q332: a hit is made when first read (`syntax::Pending`, as decision 0494 makes a document's rows) where the
        // counts kept beside the documents' table are of the content its file has now: its digest and facts' size are
        // theirs, so a run that reads none of its rows neither reads its tape nor parses it. Not a hit whose entry asks
        // for guests, nor one a guest is placed in (a value's host): their guests are made from its tree now.
        let hosts: std::collections::HashSet<u32> = {
            let mut hosts = std::collections::HashSet::new();
            for h in &hits {
                if h.values.is_some() {
                    hosts.insert(h.key as u32);
                }
                for rows in h.values.iter() {
                    for i in 0..rows.len() {
                        if let output::Cell::Int(at) = rows.cell(i, 0) {
                            hosts.insert(rerail_blocks::located::Located(at).key());
                        }
                    }
                }
            }
            hosts
        };
        let run_tape_tag = run_tag.and_then(|t| u8::try_from(t).ok());
        // A measurement aid: `RERAIL_PARSE_TRACE` names why each hit is made now.
        let eager = |h: &CorpusHit, why: &dyn Fn() -> String| -> Option<Vec<syntax::Input>> {
            if std::env::var_os("RERAIL_PARSE_TRACE").is_some() {
                eprintln!("RERAIL_PARSE_TRACE eager {} (key {}, {} counts kept): {}", h.path, h.key, base_counts.len(), why());
            }
            None
        };
        // A file read for its programs (decision 0512) is its text, its tree and the tree's programs, all made by one
        // parse (`hit_document`'s split, then `Guests::programs`), when any is first read. The documents' table keeps
        // each guest's host and file (`retain::KeptGuest`), so the batch knows them before any is made.
        let mut kept_guests: HashMap<u32, Vec<(u32, retain::BaseCount, retain::KeptGuest)>> = HashMap::new();
        for (&k, c) in &base_counts {
            if let Some(g) = c.guest {
                kept_guests.entry(g.file).or_default().push((k, *c, g));
            }
        }
        let pending_of = |h: &CorpusHit| -> Option<Vec<syntax::Input>> {
            let Ok(key) = u32::try_from(h.key) else { return eager(h, &|| "its key is no document's".into()) };
            if hosts.contains(&key) {
                return eager(h, &|| "it hosts guests".into());
            }
            let Some((content, now_key)) = now_docs.get(&h.path) else { return eager(h, &|| "not among the run's documents".into()) };
            let Some(kept) = base_counts.get(&key).filter(|c| *now_key == h.key && c.content.is_some_and(|kept| same_content(kept, *content))) else {
                return eager(h, &|| format!("its counts are not of its content now: {:?} kept, {content:?} under key {now_key} now", base_counts.get(&key).map(|c| c.content)));
            };
            let Some(tag) = (if text_document(root, &h.path, label) { Some(core::TEXT) } else { run_tape_tag }) else { return eager(h, &|| "the run's grammar has no tape tag".into()) };
            // A host file's tree and programs, as the table keeps them.
            let split = host(&h.path);
            let guests: &[(u32, retain::BaseCount, retain::KeptGuest)] = if split { kept_guests.get(&key).map_or(&[], Vec::as_slice) } else { &[] };
            if split && !guests.iter().any(|(_, _, g)| g.tree && g.host == key) {
                return eager(h, &|| "its tree is not among the documents' table's (decision 0512)".into());
            }
            let (root, path, module, frame, built) = (root.to_owned(), h.path.clone(), h.module.clone(), tapes_of.get(&h.path).cloned(), Arc::clone(&hit_docs_built));
            let (unpackaged, keep_tapes, at, keys, shape) = (unpackaged.contains(&h.path), keep_tapes, h.key, Arc::clone(&guest_keys), projection.shape);
            let seen = local_seen;
            // The file's documents, made once on the first read of any.
            let made: Arc<std::sync::OnceLock<std::result::Result<Vec<syntax::Document>, String>>> = Arc::new(std::sync::OnceLock::new());
            let make_all = Arc::new(move || -> std::result::Result<Vec<syntax::Document>, String> {
                let source = crate::git_workspace::snapshot::read_to_string(root.join(&path)).map_err(|e| format!("{path}: {e}"))?;
                if frame.is_some() { &built.0 } else { &built.1 }.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let how = HitBuild { root: &root, label, tapes: None, keep_tapes, unpackaged, split: split.then_some((&keys, shape, seen)) };
                hit_document(&how, at, &path, module.clone(), source, frame.as_ref()).map_err(|e| e.to_string())
            });
            let of = |want: u32| -> Box<dyn Fn() -> std::result::Result<syntax::Document, String> + Send + Sync> {
                let (made, make_all, path) = (Arc::clone(&made), Arc::clone(&make_all), h.path.clone());
                Box::new(move || {
                    let docs = made.get_or_init(|| make_all()).as_ref().map_err(Clone::clone)?;
                    docs.iter().find(|d| d.key == want).cloned().ok_or_else(|| format!("{path}: no document under key {want} (not UTF-8, or not as the documents' table keeps it)"))
                })
            };
            let file = syntax::Pending::new(key, h.path.clone(), tag, kept.digest, kept.size, h.module.clone(), of(key));
            let mut inputs = vec![syntax::Input::Pending(Arc::new(file))];
            for &(k, c, g) in guests {
                let guest = syntax::Pending::new(k, h.path.clone(), g.tag, c.digest, c.size, h.module.clone(), of(k)).with_guest(g.hosted());
                inputs.push(syntax::Input::Pending(Arc::new(guest)));
            }
            Some(inputs)
        };
        let (mut pending, mut eager): (Vec<syntax::Input>, Vec<CorpusHit>) = (Vec::new(), Vec::new());
        for h in hits {
            match pending_of(&h) {
                Some(p) => pending.extend(p),
                None => eager.push(h),
            }
        }
        let hits = eager;
        // The run on each job's thread (`run_state::Carry`, decision 0442): without it a job's tape took a residency
        // (and a 64 MB slab) of a machine of its own.
        let carry = crate::code_rule_dsl::logic::run_state::Carry::here();
        let hit_doc = |h: &CorpusHit| -> Result<Vec<syntax::Document>> {
            let _in = carry.enter();
            let source = match crate::git_workspace::snapshot::read_to_string(root.join(&h.path)) {
                Ok(source) => source,
                Err(e) if e.kind() == std::io::ErrorKind::InvalidData && text_document(root, &h.path, label) => return Ok(Vec::new()),
                Err(e) => return Err(Error::Plan(format!("{}: {e}", h.path))),
            };
            let frame = tapes_of.get(&h.path);
            if frame.is_some() { &hit_docs_built.0 } else { &hit_docs_built.1 }.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            doc_of(h.key, &h.path, h.module.clone(), source, frame)
        };
        let mut made: Vec<syntax::Document> = crate::code_rule_dsl::logic::profile::on_cores(|| hits.par_iter().carried().map(hit_doc).collect::<Result<Vec<_>>>())?.into_iter().flatten().collect();
        with_values(&mut made, hits.into_iter().filter_map(|h| h.values).collect())?;
        let mut all: Vec<syntax::Input> = std::mem::take(&mut corpus_docs).into_iter().chain(made).map(syntax::Input::from).collect();
        let (made, lazily) = (all.len(), pending.len());
        all.extend(pending);
        crate::code_rule_dsl::logic::profile::decision("the corpus batch (decision 0458)", || {
            let lazily = if lazily > 0 { format!(", {lazily} made when first read (Q332)") } else { String::new() };
            format!("{made} documents made{lazily}")
        });
        // A guest two files asked for (a value's askers) is one document, made alike by each.
        all.sort_by_key(syntax::Input::key);
        all.dedup_by_key(|d| d.key());
        corpus_ids = all.iter().map(|d| (d.key(), d.digest())).collect();
        if let Some((changed, _)) = old_base.as_ref() {
            changed_docs = all.iter().filter(|d| changed.contains(d.path())).cloned().collect();
        }
        // What the base relations are a function of, under the run's plan: their documents (decision 0458). A base
        // relation's digest is theirs, taken here, never its rows' (a scan of every row). A document is its facts'
        // digest and what the corpus gives it beside them: its module (`doc`'s, which a package root renames) and
        // whether a regular package holds it (`unpackaged`), each moved by an `__init__.py` its contents do not hold.
        let words = |d: &syntax::Input| -> [i64; 7] {
            let digest = d.digest();
            let at = |i: usize| i64::from_le_bytes(digest[i * 8..i * 8 + 8].try_into().expect("eight bytes"));
            let module = d.module().map_or(0, |m| super::row_digest(&m.bytes().map(i64::from).collect::<Vec<_>>()) as i64);
            [i64::from(d.key()), at(0), at(1), at(2), at(3), module, i64::from(unpackaged.contains(d.path()))]
        };
        corpus_digest = all.iter().map(|d| super::row_digest(&words(d))).fold(0u64, u64::wrapping_add);
        // Each document's views' counts as kept, where its contents are those they were counted of (decision 0494).
        let given: HashMap<u32, syntax::made::ViewCounts> = all
            .iter()
            .filter_map(|d| {
                base_counts.get(&d.key()).filter(|c| c.digest == d.digest()).map(|c| (d.key(), c.counts))
            })
            .collect();
        crate::code_rule_dsl::logic::profile::decision("the corpus batch's row space (decision 0494)", || format!("{} of {} documents' views' counts kept", given.len(), all.len()));
        // A session's batch is renewed from its last run's (decision 0616): the unchanged documents' rows as made.
        // The chunks' projections are shared (decision 0683): the corpus batch makes only the memo hits' documents.
        let earlier = syntax::Earlier { held: session_batch.take(), session: session_binds.is_some(), chunks: std::mem::take(&mut corpus_projections) };
        let sources = syntax::with_matchers_from(store, all, sets, &cross_matchers, &cross_vocabulary, binding, &cross_projection, &given, earlier)
        .map_err(|e| Error::Plan(e.to_string()))?;
        corpus_batch = sources.iter().find_map(|(_, s)| s.python_batch());
        sources.into_iter().filter(|(r, _)| stored.iter().any(|(s, _)| s == r)).collect()
    };
    // A base relation's digest: its documents', under its name (decision 0458), and for a relation a program numbers
    // (`strtest_<k>`, `matchall_<k>`, `matchgroup_<k>`, an `ast` matcher's), under what it is: two programs' `strtest_0`
    // are two tests, and one's kept count is not the other's (a phase's `@rx(".+__.+")` counted none, and the policy's
    // `@equals("==")` would be counted as none).
    let numbered = |rel: &str| -> Option<String> {
        let k = |p: &str| rel.strip_prefix(p).and_then(|k| k.parse::<usize>().ok());
        if let Some(k) = k(crate::code_rule_dsl::logic::strings::RELATION) {
            return Some(vocabulary.specs.get(k).map_or_else(String::new, |s| format!("{s:?}")));
        }
        if let Some(k) = k(crate::code_rule_dsl::logic::strings::MATCHES).or_else(|| k(crate::code_rule_dsl::logic::strings::GROUPS)) {
            return Some(vocabulary.matches.get(k).map_or_else(String::new, |r| r.as_str().to_owned()));
        }
        rel.starts_with(matchers::PREFIX).then(|| matchers.iter().find(|(m, _, _)| m == rel).map_or_else(String::new, |m| format!("{m:?}")))
    };
    // Its name's part (and its definition's), which a table's digest is keyed by too (`table_digest ^ rel_key`).
    let rel_key = |rel: &str| {
        let named = super::row_digest(&rel.bytes().map(i64::from).collect::<Vec<_>>());
        named ^ numbered(rel).map_or(0, |d| super::row_digest(&d.bytes().map(i64::from).collect::<Vec<_>>()).rotate_left(17))
    };
    let base_digest = |rel: &str| corpus_digest ^ rel_key(rel);
    // Decision 0458 step 3: a base relation's change is the changed files' documents, compared one document at a
    // time: its `Minus` the rows of their old documents (made from the old sources and tapes read before the first
    // wave, `old_base`) that their new ones do not hold, its `Plus` the reverse, each picked where it lies in its version
    // (0364 R2). None without the old documents: what reads a base relation then runs again from its reads.
    type Versions = HashMap<String, (Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)>;
    // And its version before the edit (`input_delta::Before`): the corpus batch's rows but the changed documents',
    // then their old documents' rows, read where they lie.
    let mut base_olds: HashMap<String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> = HashMap::new();
    // And its changed documents' whole rows, old and new: its kept statistics' patch (counted out, counted in).
    type Whole = (Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>>, Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>>);
    let mut base_wholes: HashMap<String, Whole> = HashMap::new();
    // The statistics counted or patched this run, with the digest of their rows: kept beside the table.
    let mut base_stats_out: Vec<(String, u64, super::statkeep::RelStats)> = Vec::new();
    // The changed files' old documents: made from their old sources and tapes (the kept route's `old_base`).
    let old_documents: Option<Vec<syntax::Input>> = match &old_base {
        Some((changed, olds)) if !corpus_sources.is_empty() && !changed.is_empty() => {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "the base relations' old documents, made (decision 0458)".into());
            let mut old_docs: Vec<syntax::Document> = Vec::new();
            let mut old_values: Vec<output::Rows> = Vec::new();
            for (path, old) in olds {
                let source = String::from_utf8(old.bytes.to_vec()).map_err(|e| Error::Plan(format!("{path}: {e}")))?;
                old_docs.extend(doc_of(old.key, path, given_modules.get(path).cloned(), source, old.frame.as_ref())?);
                old_values.extend(old.entry.as_ref().and_then(|e| e.outputs.get(memo::VALUES)).map(|(_, rows)| rows.clone()));
            }
            with_values(&mut old_docs, old_values)?;
            Some(old_docs.into_iter().map(syntax::Input::from).collect())
        }
        _ => None,
    };
    let base_versions: Versions = match old_documents {
        Some(old_docs) => {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "the base relations' versions (decision 0458)".into());
            let batch_of = |mut docs: Vec<syntax::Input>| -> Result<HashMap<String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>>> {
                if docs.is_empty() {
                    return Ok(HashMap::new());
                }
                docs.sort_by_key(syntax::Input::key);
                docs.dedup_by_key(|d| d.key());
                Ok(syntax::with_matchers(store, docs, sets, &cross_matchers, &cross_vocabulary, binding, &cross_projection, &HashMap::new()).map_err(|e| Error::Plan(e.to_string()))?.into_iter().collect())
            };
            // A document alike in the other corpus is in neither version: a shared guest filed under a changed file's
            // path in one run and an unchanged one's in the other was counted in and never out (the data layer's
            // `child`, 43 rows at an edit, its patch refused). The kept route rebuilds a changed file's guests from its
            // old entry, so its old documents stand for the last run's.
            let mut old_docs = old_docs;
            let old_ids: HashSet<(u32, [u8; 32])> = old_docs.iter().map(|d| (d.key(), d.digest())).collect();
            old_docs.retain(|d| !corpus_ids.contains(&(d.key(), d.digest())));
            changed_docs.retain(|d| !old_ids.contains(&(d.key(), d.digest())));
            let changed_keys: BTreeSet<i64> = old_docs.iter().chain(changed_docs.iter()).map(|d| i64::from(d.key())).collect();
            let changed_documents: BTreeSet<u32> = changed_keys.iter().filter_map(|&k| u32::try_from(k).ok()).collect();
            let (old_batch, new_batch) = (batch_of(old_docs)?, batch_of(std::mem::take(&mut changed_docs))?);
            let mut versions = Versions::new();
            for (rel, _) in &stored {
                let Some(source) = corpus_sources.get(rel) else { continue };
                // A text test is a test of a string (decision 0494): nothing of it changes with an edit.
                if cross_vocabulary.tests.iter().any(|(t, _)| t == rel) {
                    crate::code_rule_dsl::logic::profile::decision("the base relations' versions (decision 0458)", || format!("{rel}: a text test, no version (decision 0494)"));
                    continue;
                }
                let columns = source.columns();
                let width = columns.len();
                // A version: its source, in the corpus batch's columns (the same projection's), and its rows' hashes
                // (`RowHashes`): each row read once where it lies, none copied. Copied into a row vector each and a
                // set of them, the move's 16 changed files' versions took 0.99 s of corpus0's move, against the whole
                // of a cold run's statistics' 0.26 s.
                let version = |batch: &HashMap<String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>>| -> Result<Option<(Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, RowHashes)>> {
                    let Some(s) = batch.get(rel) else { return Ok(None) };
                    if s.columns() != columns {
                        return Err(Error::Plan(format!("{rel}: a version's columns {:?}, the corpus batch's {columns:?}", s.columns())));
                    }
                    Ok(Some((Arc::clone(s), RowHashes::of(s.as_ref(), width))))
                };
                let (old, new) = {
                    let _s = crate::code_rule_dsl::logic::profile::span(|| "a version's rows, hashed".into());
                    (version(&old_batch)?, version(&new_batch)?)
                };
                base_wholes.insert(rel.clone(), (old.as_ref().map(|(s, _)| Arc::clone(s)), new.as_ref().map(|(s, _)| Arc::clone(s))));
                let names = |suffix: &str| { let name = format!("{rel}__{suffix}"); (0..width).map(|c| super::sql_col(&name, c)).collect::<Vec<_>>() };
                // Read where they lie (0364 R2): the rows of one version the other does not hold, picked; both
                // found in one merge of the two versions' hashes, each pair of rows alike compared once.
                let (plus_rows, minus_rows) = RowHashes::apart(new.as_ref().map(|(s, h)| (s.as_ref(), h)), old.as_ref().map(|(s, h)| (s.as_ref(), h)), width);
                let picked = |v: &Option<(Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, RowHashes)>, rows: Vector<u32>, suffix: &str| match v {
                    Some((s, _)) => crate::code_rule_dsl::logic::native::component::InRel::picked(Arc::clone(s), rows, names(suffix)),
                    None => crate::code_rule_dsl::logic::native::component::columns_source(names(suffix), vec![Some(rerail_blocks::vector::Vector::new()); width], rerail_blocks::order::Order::on(0, &[])),
                };
                // The changed documents' rows now, through the batch's index of their documents; a relation with none
                // is read through for them.
                // Where the batch knows where they lie (decision 0494: by group, by offset), there.
                let _s = crate::code_rule_dsl::logic::profile::span(|| "the changed documents' rows now".into());
                let found = source.rows_of_documents(&changed_documents).map(|rows| rows.into_iter().map(|r| r as u32).collect());
                let skip: Vector<u32> = match found.or_else(|| input_delta::rows_of_documents(source.as_ref(), &changed_keys)) {
                    Some(rows) => rows,
                    None => {
                        crate::code_rule_dsl::logic::profile::decision("the base relations' versions (decision 0458)", || format!("{rel}: no index of its documents, read through for the changed ones"));
                        let by_document = columns.first().is_some_and(|c| c == "d" || c == "n" || c == "p");
                        (0..source.len() as u32).filter(|&r| if by_document { changed_keys.contains(&memo::document_of(source.value(r as usize, 0))) } else { new.as_ref().is_some_and(|(n, nh)| nh.holds(n.as_ref(), source.as_ref(), r, width)) }).collect()
                    }
                };
                drop(_s);
                let _s = crate::code_rule_dsl::logic::profile::span(|| "the version before, and the picks".into());
                base_olds.insert(rel.clone(), Arc::new(input_delta::Before::new(Arc::clone(source), skip, old.as_ref().map(|(s, _)| Arc::clone(s)))));
                versions.insert(rel.clone(), (picked(&new, plus_rows, "plus"), picked(&old, minus_rows, "minus")));
            }
            versions
        }
        _ => Versions::new(),
    };
    // Each text test's passing strings, as the chunks found them over every file (`ChunkCounts::unions`): the corpus
    // batch answers a whole read of the test by them, and makes no document for its vocabulary (every file's node
    // rows and annotations, 4 s on one core on t50's product run).
    if let Some(batch) = &corpus_batch
        && std::env::var("RERAIL_CHUNK_COUNTS").map_or(true, |v| v != "off")
    {
        for (rel, (n, set)) in &chunk_counts.unions {
            if let (true, Some(set), Some(k)) = (*n == docs.len(), set, cross_vocabulary.tests.iter().position(|(t, _)| t == rel)) {
                crate::code_rule_dsl::logic::profile::decision("a text test's passing strings given (decision 0494)", || format!("{rel}: {} strings, the chunks' over the {n} files", set.len()));
                batch.give_passed(k, set.iter().copied().collect());
            }
        }
    }
    // Each base relation's rows, as its kept statistics count them (decision 0494): kept of these documents, or of
    // the table's and patched by the changed documents' old and new rows. The corpus batch answers its `len` by them,
    // and fails a relation whose made rows are not them.
    if let Some(batch) = &corpus_batch {
        let (table_digest, kept) = &base_stats_kept;
        let tag = &rel_key;
        let totals: HashMap<String, usize> = stored
            .iter()
            .filter_map(|(rel, _)| {
                let (d, k) = kept.get(rel)?;
                let rows = if *d == base_digest(rel) {
                    k.rows()
                } else if Some(*d) == table_digest.map(|t| t ^ tag(rel)) {
                    let (old, new) = base_wholes.get(rel)?;
                    k.rows() - old.as_ref().map_or(0, |s| s.len() as i64) + new.as_ref().map_or(0, |s| s.len() as i64)
                } else {
                    return None;
                };
                usize::try_from(rows).ok().map(|r| (rel.clone(), r))
            })
            .collect();
        crate::code_rule_dsl::logic::profile::decision("the corpus batch's row space (decision 0494)", || format!("{} of {} base relations' rows counted by their kept statistics", totals.len(), stored.len()));
        if std::env::var_os("RERAIL_STATS_KEEP_TRACE").is_some() {
            for (rel, _) in stored.iter().filter(|(r, _)| !totals.contains_key(r)) {
                let why = match kept.get(rel) {
                    None => "no kept statistics".to_owned(),
                    Some((d, _)) if *d == base_digest(rel) => "kept of these documents, rows not a count".to_owned(),
                    Some((d, _)) if Some(*d) == table_digest.map(|t| t ^ tag(rel)) => format!("kept of the table's documents; versions {}", if base_wholes.contains_key(rel) { "made" } else { "not made" }),
                    Some(_) => "kept of other documents".to_owned(),
                };
                eprintln!("rerail: the corpus batch's rows of {rel}: not counted ({why})");
            }
        }
        batch.give_totals(&totals);
    }
    if std::env::var_os("RERAIL_STATS_KEEP_TRACE").is_some() {
        eprintln!("rerail: base versions: old {:?}, corpus {}, versions {:?}", old_base.as_ref().map(|(c, o)| (c.len(), o.len())), corpus_sources.len(), base_versions.iter().map(|(r, (p, m))| (r.clone(), p.len(), m.len())).collect::<Vec<_>>());
    }
    for (rel, v) in &base_versions {
        given_deltas.insert(rel.clone(), v.clone());
        crate::code_rule_dsl::logic::plan::corpus::maintain::shape::input_from_owners();
    }
    // Each base relation the cross part reads: its columns as the corpus batch has them, and which of them it names
    // (`stored`). The rows are the batch's; none is gathered.
    for (rel, names) in stored.iter().filter(|_| !corpus_sources.is_empty()) {
        let have: Vec<String> = match corpus_sources.get(rel) {
            Some(source) => source.columns(),
            None => projection.columns(rel).unwrap_or_default().iter().map(|c| (*c).to_owned()).collect(),
        };
        let values = have.iter().map(|c| names.contains(c).then(Vector::new)).collect();
        base_rows.insert(rel.clone(), (have, values));
    }
    // An export no evaluated chunk measured (every file read from the memo, or none with rows): measured as empty.
    for rel in &split.exports {
        if totals.rows(rel).is_none() {
            let width = pf.width(rel);
            let types: Vec<&str> = pf.types(rel);
            let empty = crate::code_rule_dsl::logic::native::component::columns_source((0..width).map(|c| format!("c{c}")).collect(), vec![Some(rerail_blocks::vector::Vector::new()); width], rerail_blocks::order::Order::on(0, &[]));
            totals.add_rows(rel, 0, empty.as_ref(), &types);
        }
    }
    // `node`'s kind column's value counts, as its statistics were had (kept, patched or counted): the tree's kinds
    // exactly (`Stats::kinds_counted`), which the cross part's plans read beside `node`'s own statistics.
    let node_kinds: parking_lot::Mutex<Option<Vec<(i64, i64)>>> = parking_lot::Mutex::new(None);
    // A memoised run's base relations, as the cross-file part reads them: every file's rows, read from the memo or
    // evaluated, measured once (a file read from the memo has no chunk to measure them in).
    if memoised {
        let _s = crate::code_rule_dsl::logic::profile::span(|| "measure the base rows held".into());
        // Measured through the source the cross-file part binds: it keeps its statistics, so a session's next run
        // reads them for its `r__old` (0094 §4). A column no cross-file rule names is not held: the planner still
        // asks for it, so it is stated as a key.
        // Kept by file (`keptstats`): every file's rows counted in or out as its content changed, none measured.
        let kept = match finished.take() {
            Some(kept) => kept,
            None => finish()?,
        };
        let mut keeper = keeper.into_inner();
        // Decision 0117 step 1: the hits read for their outputs alone take their export and base rows from the kept
        // inputs: each input its kept rows, less the changed documents', and this run's rows of them. Else (no kept
        // inputs, or a row not attributable to its document) the hits are decoded whole, as before.
        let kept_hits = std::mem::take(&mut *kept_hits.lock());
        if !kept_hits.is_empty() {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "the kept inputs".into());
            let installed: std::result::Result<(usize, usize), String> = (|| {
                // Only under this run's memo plan does an unchanged file's export rows stand as the kept inputs hold
                // them, as `same_docs` takes a document (below): the plan folds in what the corpus gives a file beside
                // its contents (its module, and `unpackaged`, which an `__init__.py` moves). The kept inputs are written
                // in the keep that writes the documents' table, and every kept route has one (`keeping`), so the
                // table's plan is theirs.
                if base_table_plan.get() != Some(Some(table_tag)) {
                    return Err("the kept inputs are of another memo plan than this run's".to_owned());
                }
                let maintained = match early_maintained.take() {
                    Some(m) => m,
                    None => maintained_cross_of(shared_maintained, &cross).map_err(|e| e.to_string())?,
                };
                let (_, binds) = retain::keys(&prepared_key, maintained.digest().map_err(|e| e.to_string())?);
                // The run reads the program's version, not its tree (t36 item 7).
                let placed = maintained.placed().map_err(|e| e.to_string())?;
                let prog = &placed;
                let fields = prog.fields().map_err(|e| e.to_string())?;
                // The exports alone: the base relations are read off the corpus batch (decision 0458, below).
                let rels: Vec<String> = split.exports.clone();
                let kept = match kept_early.take() {
                    Some(kept) => kept,
                    None => retain::kept_inputs(store, kept_strata::space(root), binds, prog, &rels).map_err(|e| e.to_string())?.map_err(|why| format!("no kept inputs of this cross part: {why}"))?,
                };
                let _s1 = crate::code_rule_dsl::logic::profile::span(|| "the changed files' old and new rows".into());
                // The changed files' entries as the kept inputs hold them: the keeper's, found before the first wave.
                let mut old_entries = Vec::new();
                for (path, found) in &counted_before {
                    let Some((_, key)) = counted_now.get(path) else { continue };
                    let entry = found.as_ref().ok_or_else(|| format!("{path}: its counted entry is not in the memo"))?.entry(*key).map_err(|e| e.to_string())?.ok_or_else(|| format!("{path}: its counted entry is another document's"))?;
                    old_entries.push((path.clone(), entry));
                }
                let no_holders = rustc_hash::FxHashMap::default();
                let mut changed = 0usize;
                let mut results: Vec<(String, usize, Vec<String>, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, OwnerPatch, Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>>)> = Vec::new();
                // Each input's old rows (the changed files' entries) and this run's, before any is patched.
                #[allow(clippy::type_complexity)]
                let mut staged: Vec<(&String, usize, Vec<&[i64]>, Vec<i64>)> = Vec::new();
                for rel in &rels {
                    let k = &kept[rel];
                    let width = fields.width(rel);
                    if k.source.columns().len() != width {
                        return Err(format!("{rel}: the kept input has {} columns, the run binds {width}", k.source.columns().len()));
                    }
                    // An export's holders are its owners' (`group_col`): the column the memo attributes its rows by.
                    let g = retain::group_col(prog, &split.locations, rel);
                    if width > 0 && split.locations.get(rel).and_then(|l| l.first()) != Some(&g) {
                        return Err(format!("{rel}: its rows are kept by column {g}, the memo attributes them by {:?} (declared {:?})", split.locations.get(rel), fields.columns(rel)));
                    }
                    // Each changed file's old rows, as its entry holds them (flat, the input's width a row).
                    let mut old: Vec<&[i64]> = Vec::new();
                    for (_, e) in &old_entries {
                        match e.rows.get(rel) {
                            Some((w, _)) if *w != width => return Err(format!("{rel}: an entry's rows are {w} wide, the input {width}")),
                            Some((_, flat)) => old.push(&flat[..]),
                            None => old.push(&[]),
                        }
                    }
                    // This run's rows of the changed files: the sum of their new entries, one buffer a row after another.
                    let new: Vec<i64> = {
                        let s = exports.borrow().snapshot_own(rel, width);
                        let all: Vector<usize> = (0..width).collect();
                        let mut row = rerail_blocks::vector![0i64; width];
                        let mut flat = Vec::with_capacity(s.len() * width);
                        for r in 0..s.len() {
                            s.row_at(r, &all, &mut row);
                            flat.extend_from_slice(&row);
                        }
                        flat
                    };
                    staged.push((rel, g, old, new));
                }
                // The documents this run evaluated: every real document a changed file's old entry or this run's rows
                // name. A chunk evaluates its unchanged files with its changed ones, so this is more than the files
                // the keeper counted as changed. Each such document's rows are this run's (`patch_owners`).
                drop(_s1);
                let _s2 = crate::code_rule_dsl::logic::profile::span(|| "the evaluated owners, patched".into());
                let values = crate::code_rule_dsl::facts::vtab::syntax::HIDDEN_KEYS as i64;
                // Of the relations owned by a node: a string's owner (`memo::Owner::Text`) is no document.
                // One owner a row, deduplicated as read: a set of every row's owner sorted millions (Q20).
                let mut owners: rustc_hash::FxHashSet<i64> = rustc_hash::FxHashSet::default();
                for (rel, g, old, new) in staged.iter().filter(|(rel, ..)| matches!(memo::owner(rel), memo::Owner::Node(_))) {
                    let w = fields.width(rel).max(1);
                    owners.extend(old.iter().flat_map(|o| o.chunks_exact(w)).chain(new.chunks_exact(w)).map(|r| retain::owner_of(r, *g)).filter(|o| *o < values));
                }
                // And the documents the cone loaded and took back (decision 0145): their kept rows go.
                owners.extend(withdrawn.iter().copied());
                // And every document built this run, those whose rows of an export are none now: an unchanged file
                // evaluated again (a partial hit whose cone derived a staged relation's reader again) that lost its
                // rows names no owner in them, and its kept rows would stand (the wave0 tests).
                owners.extend(built_docs.lock().iter().copied().filter(|d| *d < values));
                let evaluated: BTreeSet<i64> = owners.into_iter().collect();
                // The memo hits' documents: not evaluated, their rows the kept ones (`patch_owners`).
                let hit_keys: rustc_hash::FxHashSet<i64> = kept_hits.values().map(|(_, key, _)| *key).collect();
                // `RERAIL_STATS_KEEP_TRACE`: what the patches read, by input.
                let mut read_trace: Option<Vec<(usize, usize, usize, String)>> = std::env::var_os("RERAIL_STATS_KEEP_TRACE").is_some().then(Vec::new);
                for (rel, g, old, new) in staged {
                    let k = &kept[rel];
                    let width = fields.width(rel);
                    let holders = keeper.as_ref().and_then(|k| k.holders(rel)).unwrap_or(&no_holders);
                    // `RERAIL_KEPT_INPUTS_TRACE`: each input's old and new rows of the changed files, and its patch.
                    let trace_rows = std::env::var_os("RERAIL_KEPT_INPUTS_TRACE").is_some().then(|| (old.clone(), new.clone()));
                    let atoms = store.atoms_handle();
                    let cells = retain::cells_of(&atoms, prog, &maintained.domains, rel, width);
                    let mut patch = patch_owners(rel, k, g, holders, &evaluated, &old, &new, &cells, rebuilt.get(rel), &|d| hit_keys.contains(&d))?;
                    if let Some(t) = read_trace.as_mut() {
                        t.push((patch.read.1, patch.read.0, patch.read.2, rel.clone()));
                    }
                    if let Some((o, n)) = trace_rows.filter(|(o, n)| !o.iter().all(|v| v.is_empty()) || !n.is_empty() || !patch.changed.is_empty()) {
                        eprintln!("rerail: kept input {rel} (owner column {g}, {} kept rows): old {o:?}; new {n:?}; owners changed {:?}; minus {:?}; plus {:?}", k.source.len(), patch.changed.iter().map(|(o, r)| (*o, r.len())).collect::<Vec<_>>(), patch.minus, patch.plus);
                    }
                    let bound: Vec<String> = (0..width).map(|c| format!("c{c}")).collect();
                    let (source, added): (Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, _) = if patch.changed.is_empty() {
                        (retain::renamed(Arc::clone(&k.source), bound.clone()), None)
                    } else {
                        changed += 1;
                        let layered = retain::Layered::new(bound.clone(), Arc::clone(&k.source), Arc::clone(k.ranges()?), std::mem::take(&mut patch.changed));
                        let added = Arc::clone(layered.added());
                        (Arc::new(layered), Some(added))
                    };
                    results.push((rel.clone(), width, bound, source, patch, added));
                }
                if let Some(mut t) = read_trace {
                    let real = evaluated.len();
                    t.sort_unstable_by(|a, b| b.cmp(a));
                    let (rows, owners, same) = t.iter().fold((0, 0, 0), |(r, o, s), x| (r + x.0, o + x.1, s + x.2));
                    eprintln!("rerail: kept inputs patched: {real} documents evaluated; {owners} owners read ({same} unchanged), {rows} kept rows read; most: {:?}", &t[..t.len().min(6)]);
                }
                // Decision 0458: each base relation is the corpus batch's, read in place; its versions were made from
                // the changed files' documents (`base_versions`), none where no file changed. Without the documents'
                // table, or with a changed file's versions missing, the kept route is not taken: found before any input
                // is the run's (the exports installed below, which the route not taken adds every hit's rows to). A
                // text test has no version, nothing of it changing with an edit (decision 0494): its delta is none.
                for (rel, _) in &stored {
                    let source = corpus_sources.get(rel).ok_or_else(|| format!("{rel} is not in the corpus batch (it holds {:?})", corpus_sources.keys().collect::<BTreeSet<_>>()))?;
                    let text_test = cross_vocabulary.tests.iter().any(|(t, _)| t == rel);
                    if !text_test && old_base.as_ref().is_none_or(|(changed, _)| !changed.is_empty() && !base_versions.contains_key(rel)) {
                        return Err(format!("{rel}: no versions of its changed files' documents"));
                    }
                    base_layered.insert(rel.clone(), Arc::clone(source));
                }
                // Every input made: only now are they the run's, so a failure above leaves the run as it was.
                drop(_s2);
                let _s3 = crate::code_rule_dsl::logic::profile::span(|| "the inputs adopted".into());
                let mut adopted: HashMap<String, retain::KeptInput> = HashMap::new();
                for (rel, width, bound, source, patch, added) in results {
                    let k = &kept[&rel];
                    input_digests.insert(rel.clone(), patch.digest);
                    adopted.insert(rel.clone(), retain::KeptInput { source: retain::renamed(Arc::clone(&k.source), bound.clone()), layout: Arc::clone(&k.layout), digest: k.digest });
                    if let Some(docs) = patch.docs {
                        // Its rows' digests by owner, for the frames written back and the next run.
                        kept_input_docs.insert(rel.clone(), Arc::new(docs));
                        // Read where they lie (0364 R2): the rows gained among the appended ones, those lost among the kept
                        // ones. Its versions, named as the relation is (`sql_col`).
                        let names = || (0..width).map(|c| super::sql_col(&rel, c)).collect::<Vec<_>>();
                        let none = || crate::code_rule_dsl::logic::native::component::columns_source(names(), vec![Some(rerail_blocks::vector::Vector::new()); width], rerail_blocks::order::Order::on(0, &[]));
                        let plus = added.map_or_else(none, |a| crate::code_rule_dsl::logic::native::component::InRel::picked(a, patch.plus, names()));
                        let minus = crate::code_rule_dsl::logic::native::component::InRel::picked(Arc::clone(&k.source), patch.minus, names());
                        given_deltas.insert(rel.clone(), (plus, minus));
                        crate::code_rule_dsl::logic::plan::corpus::maintain::shape::input_from_owners();
                    }
                    exports.borrow_mut().install(&rel, width, source);
                }
                drop(kept);
                kept_loaded = Some(adopted);
                *maintained_early.borrow_mut() = Some(maintained);
                Ok((changed, rels.len()))
            })();
            match installed {
                Ok((changed, all)) => crate::code_rule_dsl::logic::profile::decision("the kept inputs (decision 0117 steps 1, 2)", || format!("{} memo hits read for their outputs alone; {changed} of {all} inputs changed, from {} changed files, each its kept rows with its changed owners' rows", kept_hits.len(), counted_before.len())),
                Err(why) => {
                    crate::code_rule_dsl::logic::profile::decision("the kept inputs (decision 0117 steps 1, 2)", || format!("not taken ({why}): {} memo hits decoded whole", kept_hits.len()));
                    if std::env::var_os("RERAIL_STATS_KEEP_TRACE").is_some() {
                        eprintln!("rerail: the kept inputs not taken: {why}");
                    }
                    let memo = memo.ok_or_else(|| Error::Plan("kept hits without a memo".to_owned()))?;
                    let memo::Memo::Stored(memo_store) = memo;
                    exports.borrow_mut().clear_bases();
                    for (path, (_, key, found)) in kept_hits.iter().filter(|(_, (_, key, _))| !withdrawn.contains(key)) {
                        let entry = found
                            .whole(memo_store, &memo_plan)
                            .map_err(|e| Error::Plan(e.to_string()))?
                            .and_then(|w| w.projected(*key, &memo_row_needed).transpose())
                            .transpose()
                            .map_err(|e| Error::Plan(e.to_string()))?
                            .ok_or_else(|| Error::Plan(format!("{path}: its memo entry is gone")))?;
                        for (rel, (width, values)) in &entry.rows {
                            if values.is_empty() || !split.exports.contains(rel) {
                                continue;
                            }
                            let cols: Vec<Option<Vector<i64>>> = (0..*width).map(|c| Some(values.iter().skip(c).step_by(*width).copied().collect())).collect();
                            let rows = crate::code_rule_dsl::logic::native::component::columns_source((0..*width).map(|c| format!("c{c}")).collect(), cols, rerail_blocks::order::Order::on(0, &[]));
                            exports.borrow_mut().add(rel, *width, rows.as_ref());
                        }
                    }
                }
            }
        }
        // The exports' statistics as kept by file: a memo hit's rows are not measured again. An export whose kept rows
        // are not the rows held (a row handed to two files is held once) is measured from the rows held, as is every
        // export when the keeper was given up after the hits went unmeasured.
        // An export no chunk measured and the keeper gave none of (it gave up after its hits, as in a phase whose
        // files are all loads) is measured from its rows held too: the planner prices every input it reads.
        let unmeasured: BTreeSet<&String> = split.exports.iter().filter(|rel| totals.rows(rel).is_none()).collect();
        // `RERAIL_KEPT_DOCS` (Q20): the listed exports' rows this run counted, by document, against those held.
        if let Some(k) = keeper.as_ref() {
            for rel in split.exports.iter().filter(|r| k.traces(r)) {
                for line in k.compare_documents(rel, &exports.borrow(), pf.types(rel).len()) {
                    eprintln!("RERAIL_KEPT_DOCS {rel}: {line}");
                }
            }
        }
        if hits_unmeasured || kept.is_some() || !unmeasured.is_empty() {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "the exports' statistics, kept or measured".into());
            // The constants the rules test, found where a kept column's counts are not few-valued (a warm run's
            // columns are, and it walked every rule for them).
            let tested = std::cell::OnceCell::new();
            let (mut from_kept, mut measured_held) = (0usize, Vec::<String>::new());
            // Each export measured again forgotten at once: one pass over the measures, not one an export.
            let again: std::collections::HashSet<&str> = split
                .exports
                .iter()
                .filter(|rel| kept.as_ref().and_then(|m| m.get(*rel)).is_some_and(|r| r.rows() == exports.borrow().len(rel) as i64) || hits_unmeasured || unmeasured.contains(rel))
                .map(String::as_str)
                .collect();
            totals.forget_all(&again);
            for rel in &split.exports {
                let types: Vec<&str> = pf.types(rel);
                let held = exports.borrow().len(rel);
                match kept.as_ref().and_then(|m| m.get(rel)).filter(|r| r.rows() == held as i64) {
                    Some(r) => {
                        totals.add(rel, held, &r.statistics(&|_| true));
                        // The planner prices a constant by its count (`const_freq`): a value column's counts as kept
                        // while few-valued, else those of the constants the rules test, counted in the rows held.
                        let mut count: Vec<(usize, i64)> = Vec::new();
                        for c in (0..types.len()).filter(|c| types[*c] != "node") {
                            match r.exact(c) {
                                Some(vals) => vals.for_each(|(v, n)| totals.constant(rel, c, v, n)),
                                None => count.extend(tested.get_or_init(|| own::tested_constants(&prepared_placed.v)).0.get(rel.as_str()).into_iter().flatten().filter(|(tc, _)| *tc == c)),
                            }
                        }
                        // A constant the keeper watches is counted as kept; one new to it is counted in the rows
                        // held, once, and watched from then on, so an edit counts none of the rows.
                        if !count.is_empty() {
                            let mut counted: Vec<(usize, i64, Option<i64>)> = count.into_iter().map(|(c, v)| (c, v, r.watched(c, v))).collect();
                            if counted.iter().any(|(.., n)| n.is_none()) {
                                let src = exports.borrow_mut().source(rel, types.len());
                                for (c, v, n) in counted.iter_mut().filter(|(.., n)| n.is_none()) {
                                    *n = Some((0..src.len()).filter(|&i| src.value(i, *c) == *v).count() as i64);
                                }
                            }
                            let mut watched: BTreeMap<usize, Vec<(i64, i64)>> = BTreeMap::new();
                            for (c, v, n) in counted {
                                let n = n.expect("counted");
                                totals.constant(rel, c, v, n);
                                watched.entry(c).or_default().push((v, n));
                            }
                            if let Some(k) = keeper.as_mut() {
                                for (c, pairs) in watched {
                                    k.watch(rel, c, pairs);
                                }
                            }
                        }
                        from_kept += 1;
                    }
                    None if hits_unmeasured || unmeasured.contains(rel) => {
                        let _m = crate::code_rule_dsl::logic::profile::span(|| format!("measure export {rel}"));
                        let src = exports.borrow_mut().source(rel, types.len());
                        totals.add_rows(rel, src.len(), src.as_ref(), &types);
                        // Why: the kept rows (or none kept) against those held.
                        let why = kept.as_ref().and_then(|m| m.get(rel)).map_or_else(|| "none kept".to_owned(), |r| format!("{} kept", r.rows()));
                        measured_held.push(format!("{rel} ({why}, {held} held)"));
                    }
                    None => {}
                }
            }
            crate::code_rule_dsl::logic::profile::decision("exports' statistics kept by file", || format!("{from_kept} kept; {} measured from the rows held: {}", measured_held.len(), measured_held.join(", ")));
        }
        match (keeper.take(), memo) {
            // Kept with the run, whose memo entries it names by content (0096 §2): a later process patches it. A run
            // that could not keep them keeps it empty, so the next counts every file in. Kept facts of the store (t33
            // step 6), its symbol columns' constants mapped to the store's ids by the store's writer (decision 0170).
            (Some(k), Some(memo::Memo::Stored(store))) if kept.is_none() || k.counted != (0, 0) => {
                let _s = crate::code_rule_dsl::logic::profile::span(|| "write the kept statistics, queued".into());
                match k.into_kept(&memo_whole, &memo_program, &|key, names| memo_plan.syms.columns(key, names.len())) {
                    Ok(puts) => store.queue_kept(keptstats::space(), puts),
                    Err(e) => crate::code_rule_dsl::logic::profile::decision("the kept statistics", || format!("not kept: {e}")),
                }
            }
            _ => {}
        }
        // The space's entries are this program's now, the statistics just kept with them.
        if let Some(memo::Memo::Stored(store)) = memo.filter(|_| memoised && !last_unmarked.get()) {
            memo::set_last_program(store, &memo_program, Some(memo_whole));
        }
        // A base relation's statistics (decision 0458): kept beside its documents' table, of the rows its digest
        // names. Kept of these rows, they stand; kept of the table's documents, the changed documents' old rows are
        // counted out and their new ones in (0096 §3's patch, of the documents rather than memo entries); else counted
        // off the corpus batch, read where its rows lie. Counted at the columns its rules read (`held`).
        let (table_digest, kept_stats) = &mut base_stats_kept;
        let table_digest = *table_digest;
        let tag = &rel_key;
        type Stat = (String, i64, i64, i64, i64);
        // One relation's statistics, of its kept ones (`kept`, taken from the table's) or counted: what they are, how
        // they were had, and the counts to keep beside the table when counted or patched. Reads only what it is given
        // and the batch, so relations are counted side by side (below).
        let base_counted = |rel: &str, source: &dyn crate::code_rule_dsl::facts::vtab::Source, held: &BTreeSet<&str>, kept: Option<(u64, super::statkeep::RelStats)>, chunked: Option<super::statkeep::RelStats>| -> (Vec<Stat>, &'static str, Option<super::statkeep::RelStats>) {
            let columns = source.columns();
            let width = columns.len();
            let from: Vector<usize> = (0..width).filter(|&c| held.contains(columns[c].as_str())).collect();
            let names: Vec<String> = from.iter().map(|&c| columns[c].clone()).collect();
            // Why kept statistics were not taken (none kept: a first count).
            let mut why = if kept.is_some() { "counted: kept of other columns" } else { "counted" };
            let kept = kept.filter(|(_, k)| k.columns() == names.as_slice());
            // A text test is a test of a string (decision 0494): nothing of it changes with an edit, so its kept
            // statistics stand, read without its `len` (a scan of the batch's strings).
            if cross_vocabulary.tests.iter().any(|(t, _)| t == rel)
                && let Some((_, k)) = &kept
            {
                let rows = k.rows();
                let by_name: HashMap<String, Stat> = k.statistics(&|c| held.contains(c)).into_iter().map(|m| (m.0.clone(), m)).collect();
                return (columns.iter().map(|c| by_name.get(c).cloned().unwrap_or((c.clone(), rows, rows, rows, rows))).collect(), "kept, a text test (decision 0494)", None);
            }
            let now = base_digest(rel);
            // Kept for the next run: beside the documents' table (`base_binds`).
            let keeps = base_binds.is_some();
            // Kept of these documents, its rows are theirs, read without its `len`: a relation the batch does not
            // count (`within`, an axis no solve answers) made every node's rows to count them (Q332). Patched, they
            // are checked against it.
            let counted = match kept {
                Some((d, k)) if d == now => Some((k, "kept", false)),
                Some((d, mut k)) if Some(d) == table_digest.map(|t| t ^ tag(rel)) => {
                    why = "counted: no versions of the changed documents";
                    base_wholes.get(rel).and_then(|(old, new)| {
                        for (v, sign) in [(old, -1), (new, 1)] {
                            if let Some(v) = v {
                                k.documents_scanned(v.as_ref(), &from, sign);
                            }
                        }
                        why = "counted: the patched rows are not the relation's";
                        if k.rows() != source.len() as i64 && std::env::var_os("RERAIL_STATS_KEEP_TRACE").is_some() {
                            // The changed documents' rows in the corpus batch, against their new version's.
                            let keys: BTreeSet<u32> = new.iter().chain(old.iter()).flat_map(|v| { let mut ks = BTreeSet::new(); v.documents_of(0, &mut |_, d| { ks.insert(d as u32); }); ks }).collect();
                            let here = source.rows_of_documents(&keys).map(|r| r.len());
                            // Each document's rows in either version, where they differ.
                            let per = |v: &Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>>| -> BTreeMap<i64, usize> {
                                let mut by = BTreeMap::new();
                                if let Some(v) = v {
                                    v.documents_of(0, &mut |_, d| *by.entry(d).or_default() += 1);
                                }
                                by
                            };
                            let (was, now) = (per(old), per(new));
                            let differ: Vec<(i64, usize, usize)> = was.keys().chain(now.keys()).collect::<BTreeSet<_>>().into_iter().map(|d| (*d, was.get(d).copied().unwrap_or(0), now.get(d).copied().unwrap_or(0))).filter(|(_, a, b)| a != b).collect();
                            eprintln!("rerail: {rel}'s versions by document, where they differ (document, old, new): {differ:?}");
                            eprintln!("rerail: {rel}'s patch refused: kept {} rows, old version {:?}, new {:?}, patched {}, the relation {}; the changed documents {keys:?}: {here:?} rows in the corpus batch", k.rows() + old.as_ref().map_or(0, |s| s.len() as i64) - new.as_ref().map_or(0, |s| s.len() as i64), old.as_ref().map(|s| s.len()), new.as_ref().map(|s| s.len()), k.rows(), source.len());
                        }
                        (k.rows() == source.len() as i64).then_some((k, "patched by the changed documents", true))
                    })
                }
                Some(_) => {
                    why = "counted: kept of other documents";
                    None
                }
                None => None,
            };
            // Not kept: a source whose rows are made on lookup answers them from its structure (`Source::statistics`:
            // `within`'s, from the tree), with no row made. Counted, `within`'s rows were every node's containers, 1.1 GB
            // allocated on 1,000 files and past 16 GB on 3,089: the count's lists are 48 bytes a row, over a relation
            // `len` had made whole. Kept for the next run as counted ones are (`RelStats::of_statistics`): read again
            // from the structure, a run whose documents are pending built every one to walk its tree (Q332, R7).
            if counted.is_none()
                && let Some(known) = source.statistics()
            {
                let by_name: HashMap<&str, &Stat> = known.iter().map(|m| (m.0.as_str(), m)).collect();
                if let Some(batch) = &corpus_batch {
                    batch.give_distinct(rel, columns.iter().map(|c| by_name.get(c.as_str()).and_then(|m| usize::try_from(m.2).ok())).collect());
                }
                let rows = known.first().map_or(0, |m| m.1);
                let st = columns.iter().map(|c| by_name.get(c.as_str()).map_or_else(|| (c.clone(), rows, rows, rows, rows), |m| (*m).clone())).collect();
                return (st, "the source's own, from its structure (no row made)", keeps.then(|| super::statkeep::RelStats::of_statistics(names.clone(), &known)));
            }
            // Counted by the chunks, each over its own files' rows where they lay (`chunk_base_count`): the corpus batch
            // is not walked for them.
            let counted = counted.or_else(|| chunked.filter(|k| k.columns() == names.as_slice()).map(|k| (k, "counted by the chunks, where their rows lay", true)));
            // A check (`RERAIL_CHUNK_COUNTS_CHECK`): the chunks' counts against the corpus batch's.
            if std::env::var_os("RERAIL_CHUNK_COUNTS_CHECK").is_some()
                && let Some((k, "counted by the chunks, where their rows lay", _)) = &counted
            {
                let mut whole = super::statkeep::RelStats::new(names.clone());
                whole.documents_scanned(source, &from, 1);
                let (a, b) = (k.statistics(&|c| held.contains(c)), whole.statistics(&|c| held.contains(c)));
                eprintln!("RERAIL_CHUNK_COUNTS_CHECK {rel}: {}", if a == b { "same".to_owned() } else { format!("chunks {a:?} batch {b:?}") });
            }
            let (counted, how, keep) = counted.unwrap_or_else(|| {
                let _s = crate::code_rule_dsl::logic::profile::span(|| format!("count {rel}'s statistics off the corpus batch"));
                let mut k = super::statkeep::RelStats::new(names.clone());
                k.documents_scanned(source, &from, 1);
                (k, why, true)
            });
            if rel == "node"
                && let Some(kind) = names.iter().position(|c| c == "kind")
                && let Some(counts) = counted.exact(kind)
            {
                *node_kinds.lock() = Some(counts.collect());
            }
            let by_name: HashMap<String, Stat> = counted.statistics(&|c| held.contains(c)).into_iter().map(|m| (m.0.clone(), m)).collect();
            // The corpus batch's probes of it estimated by them before its rows are made (decision 0494).
            if let Some(batch) = &corpus_batch {
                batch.give_distinct(rel, columns.iter().map(|c| by_name.get(c).and_then(|m| usize::try_from(m.2).ok())).collect());
            }
            let rows = counted.rows();
            let st = columns.iter().map(|c| by_name.get(c).cloned().unwrap_or((c.clone(), rows, rows, rows, rows))).collect();
            (st, how, (keep && keeps).then_some(counted))
        };
        let chunk_files = docs.len();
        if std::env::var_os("RERAIL_CHUNK_COUNTS_CHECK").is_some() {
            let by: BTreeMap<&String, (usize, bool)> = chunk_counts.by.iter().map(|(r, (n, k))| (r, (*n, k.is_some()))).collect();
            eprintln!("RERAIL_CHUNK_COUNTS_CHECK files {chunk_files}, the chunks' counts {by:?}, base rows {:?}", base_rows.keys().collect::<Vec<_>>());
        }
        let held_of = |columns: &[String], values: &[Option<Vector<i64>>]| -> BTreeSet<String> { columns.iter().zip(values).filter(|(_, v)| v.is_some()).map(|(c, _)| c.clone()).collect() };
        // A base relation read off the corpus batch, to count: its source, the columns its rules read, its kept
        // statistics.
        struct Count {
            rel: String,
            columns: Vec<String>,
            held: BTreeSet<String>,
            source: Arc<dyn crate::code_rule_dsl::facts::vtab::Source>,
            kept: Option<(u64, super::statkeep::RelStats)>,
            /// The chunks' counts of it (`ChunkCounts`), where they are of every file.
            chunked: Option<super::statkeep::RelStats>,
        }
        let mut counts: Vec<Count> = Vec::new();
        for (rel, (columns, values)) in std::mem::take(&mut base_rows) {
            let held = held_of(&columns, &values);
            // A kept base relation with its delta (decision 0117 step 2): bound as it is, its digest taken from its
            // owners', its statistics the keeper's.
            if let Some(source) = base_layered.remove(&rel) {
                let statistics = {
                    let held: BTreeSet<&str> = held.iter().map(String::as_str).collect();
                    let (st, how, keep) = base_counted(&rel, source.as_ref(), &held, kept_stats.remove(&rel), None);
                    crate::code_rule_dsl::logic::profile::decision("the base relations' statistics (decision 0458)", || format!("{rel}: {how}"));
                    if let Some(k) = keep {
                        base_stats_out.push((rel.clone(), base_digest(&rel), k));
                    }
                    st
                };
                let rows = statistics.first().map_or_else(|| source.len(), |s| usize::try_from(s.1).unwrap_or(0));
                totals.add(&rel, rows, &statistics);
                input_digests.insert(rel.clone(), base_digest(&rel));
                base_sources.insert(rel, source);
                continue;
            }
            // Read off the corpus batch's documents (decision 0458), not the rows the chunks gathered.
            let source = Arc::clone(corpus_sources.get(&rel).ok_or_else(|| Error::Plan(format!("{rel} is not in the corpus batch (it holds {:?})", corpus_sources.keys().collect::<BTreeSet<_>>())))?);
            // The source's columns, in its rows' order: the keyed walk's positions are of these.
            let columns = source.columns();
            let kept = kept_stats.remove(&rel);
            let chunked = chunk_counts.of(&rel, chunk_files);
            counts.push(Count { rel, columns, held, source, kept, chunked });
        }
        // Each relation counted on the pool, side by side: they read the batch alone, which makes a document once,
        // for whichever reads it first (0494). On the run's thread they took 0.6 s of hogql's cold run, one at a time.
        struct Counted(Vec<Stat>, &'static str, Option<super::statkeep::RelStats>);
        let carry = crate::code_rule_dsl::logic::run_state::Carry::here();
        let counted: Vec<Counted> = {
            use rayon::prelude::*;
            let count = |c: &Count| -> Counted {
                let _in = carry.enter();
                let held: BTreeSet<&str> = c.held.iter().map(String::as_str).collect();
                let (st, how, keep) = base_counted(&c.rel, c.source.as_ref(), &held, c.kept.clone(), c.chunked.clone());
                Counted(st, how, keep)
            };
            // Counted in waves within a share of the budget (decision 0126): a column's pass lists each row's
            // document and value (`RelStats::count`, `ROW_BYTES` a row), so every relation of millions of rows counted
            // at once held 1.2 GB more on 901 files. A wave is side by side, and has one relation at least. Kept
            // statistics (a text test's, a patch's) count no row, nor are they asked their rows here, which would make
            // their documents.
            const ROW_BYTES: usize = 48;
            let allowance = rerail_accel::budget::share(256 << 20);
            let bytes = |c: &Count| match () {
                () if c.kept.is_some() || c.chunked.is_some() => 0,
                // Answered by the source from its structure (`base_counted`): no row is listed, and `len` would make them.
                () if c.source.statistics().is_some() => 0,
                () => c.source.len() * ROW_BYTES,
            };
            let mut counted: Vec<Counted> = Vec::with_capacity(counts.len());
            let mut at = 0;
            while at < counts.len() {
                let (mut end, mut held) = (at, 0usize);
                while end < counts.len() {
                    let b = bytes(&counts[end]);
                    if end > at && held + b > allowance {
                        break;
                    }
                    held += b;
                    end += 1;
                }
                let wave = &counts[at..end];
                if wave.len() > 1 {
                    counted.extend(crate::code_rule_dsl::logic::profile::on_cores(|| wave.par_iter().carried().map(count).collect::<Vec<_>>()));
                } else {
                    counted.extend(wave.iter().map(count));
                }
                at = end;
            }
            counted
        };
        // Applied in the relations' order, as one thread gave them.
        for (c, counted) in counts.into_iter().zip(counted) {
            let Count { rel, source, .. } = c;
            let (rows, statistics) = match counted {
                Counted(st, how, keep) => {
                    crate::code_rule_dsl::logic::profile::decision("the base relations' statistics (decision 0458)", || format!("{rel}: {how}"));
                    if let Some(k) = keep {
                        base_stats_out.push((rel.clone(), base_digest(&rel), k));
                    }
                    // Its rows are its statistics' (kept, patched and checked, or counted), a text test's its kept ones
                    // (decision 0494), never its `len`: a text test's is a scan of the batch's strings, which made every
                    // document (Q332).
                    (st.first().map_or_else(|| source.len(), |s| usize::try_from(s.1).unwrap_or(0)), st)
                }
            };
            input_digests.insert(rel.clone(), base_digest(&rel));
            totals.add(&rel, rows, &statistics);
            base_sources.insert(rel, source);
        }
    }
    // What the chunks handed on: each export's rows, summed over the chunks and the memo's hits (decision 0099's measure).
    crate::code_rule_dsl::logic::profile::decision("rows handed on to the cross-file part", || {
        let mut by: Vec<(usize, &String)> = split.exports.iter().filter_map(|r| totals.rows(r).map(|t| (t, r))).collect();
        by.sort_unstable_by(|a, b| b.cmp(a));
        let all: usize = by.iter().map(|b| b.0).sum();
        format!("{all} rows of {} exports; the largest: {}", by.len(), by.iter().take(8).map(|(n, r)| format!("{r} {n}")).collect::<Vec<_>>().join(", "))
    });
    // Each export's rows, for the asks recorded (`RERAIL_ASKS`): a relation of the files is handed on as itself, or
    // located (`R_at`).
    let export_rows: BTreeMap<String, usize> = if preparation::asks::on() { split.exports.iter().filter_map(|r| totals.rows(r).map(|n| (r.clone(), n))).collect() } else { BTreeMap::new() };
    // The exports the cross part could call instead (the callable spike's feedback, first version): by their rows.
    crate::code_rule_dsl::logic::profile::decision("callable candidates: the files' relations every reader asks for by columns", || {
        let located = |r: &str| split.locations.get(r).is_some_and(|l| l.contains(&0));
        let mut by: Vec<(usize, String, std::result::Result<preparation::callable::Candidate, String>)> = preparation::callable::candidates(&lowered.version, &split.file_local, &split.exports, &located).into_iter().map(|(r, c)| (totals.rows(&r).unwrap_or(0), r, c)).collect();
        by.sort_unstable_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        let shown: Vec<String> = by.iter().filter_map(|(n, _, c)| c.as_ref().ok().map(|c| {
            // The keys' distinct values, column by column (the rows a key is at least rows / the largest).
            let keys: Vec<String> = c.bound.iter().filter(|&&k| !(c.by_file && k == 0)).map(|&k| totals.ndv(&c.rel, k).map_or_else(|| format!("c{k} ?"), |d| format!("c{k} {d}"))).collect();
            format!("{} {} by {} ({n} rows; distinct {}; {} readers{})", c.rel, c.pattern(), if c.by_file { "file" } else { "key" }, keys.join(", "), c.readers, c.refused.as_ref().map(|w| format!("; {w}")).unwrap_or_default())
        })).take(12).collect();
        let not: Vec<String> = by.iter().filter_map(|(n, r, c)| c.as_ref().err().map(|why| format!("{r} ({n} rows): {why}"))).take(8).collect();
        format!("{} of {} exports: {}; the largest not: {}", by.iter().filter(|b| b.2.is_ok()).count(), split.exports.len(), shown.join(", "), not.join("; "))
    });
    // The cross-file part's statistics: T's for the base relations, the chunks' totals for the rest.
    let applying = crate::code_rule_dsl::logic::profile::span(|| "apply the chunks' totals".into());
    let mut cross_stats = t_stats;
    if own {
        if memo_tree_stats {
            own_totals.apply(&mut cross_stats);
            if let Some(counts) = node_kinds.lock().take() {
                cross_stats.kinds_counted(counts);
            }
        } else {
            cross_stats.nodes = nodes as f64;
            cross_stats.docs = Some(own_totals.docs);
        }
    }
    totals.apply(&mut cross_stats);
    // Applied: the chunks' per-value counts are not read again.
    totals.drop_values();
    repository_stats(&mut cross_stats);
    drop(applying);
    // RERAIL_DUMP_STATS=a,b: what the cross-file part plans with for those relations (a debugging aid); `exports`
    // names every export.
    if let Ok(rels) = std::env::var("RERAIL_DUMP_STATS") {
        for rel in rels.split(',') {
            if rel == "exports" {
                split.exports.iter().for_each(|e| eprintln!("cross stats {}", cross_stats.describe(e)));
            } else {
                eprintln!("cross stats {}", cross_stats.describe(rel));
            }
        }
    }
    // With no documents there was no batch to bind or measure base relations.
    // They are known empty, but global rules (including absence checks) still execute.
    if docs.is_empty() {
        for rel in &split.base {
            if repository.iter().any(|(name, _, _)| name == rel) {
                continue;
            }
            let columns = projection.columns(rel).ok_or_else(|| Error::Plan(format!("no columns for {rel}")))?;
            let empty = crate::code_rule_dsl::logic::native::component::columns_source(
                columns.iter().map(|name| (*name).to_owned()).collect(), vec![Some(rerail_blocks::vector::Vector::new()); columns.len()], rerail_blocks::order::Order::on(0, &[]));
            cross_stats.measured(rel, columns.iter().map(|name| ((*name).to_owned(), [0, 0, 0, 0])), []);
            cross_inputs.push((rel.clone(), Arc::clone(&empty)));
            modules.bind(db, rel, empty)?;
        }
    }

    // The cross-file part reads every input in place from `main`: the base relations held in memory, and the
    // exports, read from `x` once each.
    // Without the memo the base rows are still columns: sources now.
    for rel in std::mem::take(&mut base_rows).into_keys() {
        // Read off the corpus batch's documents (decision 0458), not the rows the chunks gathered.
        let source = Arc::clone(corpus_sources.get(&rel).ok_or_else(|| Error::Plan(format!("{rel} is not in the corpus batch (it holds {:?})", corpus_sources.keys().collect::<BTreeSet<_>>())))?);
        input_digests.insert(rel.clone(), base_digest(&rel));
        base_sources.insert(rel, source);
    }
    // A base relation the cross part reads that no chunk held a row of (a run whose files hold no program reads no
    // `rr_program` row): known empty, as with no documents (above), and still bound.
    if !docs.is_empty() {
        let unheld: Vec<&String> = split.base.iter().filter(|rel| !base_sources.contains_key(*rel) && !repository.iter().any(|(r, _, _)| r == *rel)).collect();
        for rel in unheld {
            if cross_inputs.iter().any(|(r, _)| r == rel) {
                continue;
            }
            let Some(columns) = projection.columns(rel) else { continue };
            let empty = crate::code_rule_dsl::logic::native::component::columns_source(columns.iter().map(|name| (*name).to_owned()).collect(), vec![Some(rerail_blocks::vector::Vector::new()); columns.len()], rerail_blocks::order::Order::on(0, &[]));
            base_sources.insert(rel.clone(), empty);
        }
    }
    // What the memo entries written by this run hold (t31 A2): the largest relations, and any join pushed into the
    // chunks (`fl<n>_<rule>`, decision 0051) that exports more rows than four per node of its files, the shape of a
    // composition left unfiltered (F823's `outer`, 15 M rows for one 291 KB file).
    if crate::code_rule_dsl::logic::profile::on() {
        let (nodes, by_rel) = memo::sizes();
        if nodes > 0 {
            let total: u64 = by_rel.values().map(|v| v.1).sum();
            let mut top: Vec<(&String, &(u64, u64))> = by_rel.iter().collect();
            top.sort_by_key(|a| std::cmp::Reverse(a.1.1));
            crate::code_rule_dsl::logic::profile::decision("memo entries written", || {
                let named: Vec<String> = top.iter().take(8).map(|(r, (rows, values))| format!("{r} {:.1} MB ({rows} rows, {:.0}%)", *values as f64 * 8.0 / 1e6, 100.0 * *values as f64 / total.max(1) as f64)).collect();
                format!("{}: {:.1} MB of values over {nodes} nodes: {}", run_label(given), total as f64 * 8.0 / 1e6, named.join("; "))
            });
            for (rel, (rows, _)) in &top {
                let pushed = rel.strip_prefix("fl").and_then(|s| s.split_once('_')).is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
                if pushed && *rows > 4 * nodes {
                    crate::code_rule_dsl::logic::profile::decision("pushed joins over 4 rows per node", || format!("{rel}: {rows} rows over {nodes} nodes ({:.1} per node)", *rows as f64 / nodes as f64));
                }
            }
        }
    }
    // By the rows the run counted them at (`totals`), not their `len`: the profile's report made every document of a
    // relation the batch does not count (`within`), a warm run's work it did not do unprofiled (Q332).
    crate::code_rule_dsl::logic::profile::decision("held for the cross-file part", || {
        let mut held: Vec<(usize, String)> = base_sources
            .iter()
            .map(|(rel, source)| (totals.rows(rel).unwrap_or(0) * source.columns().len(), format!("{rel}({})", source.columns().join(", "))))
            .collect();
        held.sort_by_key(|a| std::cmp::Reverse(a.0));
        let total: usize = held.iter().map(|h| h.0).sum();
        let top: Vec<String> = held.iter().take(12).map(|(n, r)| format!("{r} {:.1} MB", *n as f64 * 8.0 / 1e6)).collect();
        format!("{} base relations, at most {:.1} MB of values in memory: {}", held.len(), total as f64 * 8.0 / 1e6, top.join("; "))
    });
    let binding_base = crate::code_rule_dsl::logic::profile::span(|| "bind the base rows held".into());
    for (rel, source) in std::mem::take(&mut base_sources) {
        // A base relation the cross-file part reads that T's statistics do not cover (a simplified rule moved its read
        // there, `parsed` after a filter was inlined): measured from the rows held (kept with them). A column not held
        // is read by no rule; it is taken as a key.
        if !cross_stats.knows(&rel) {
            cross_stats.measured(&rel, syntax::statistics(source.as_ref()).into_iter().map(|(c, rows, ndv, sq, sqd)| (c, [rows, ndv, sq, sqd])), []);
        }
        // A relation made per value looked up (`text` read by node alone, decision 0689), or a view of the corpus
        // batch: a step reading it by another column is priced as the read of every row it is (every document made).
        cross_stats.probed_by(&rel, source.as_ref(), true);
        cross_inputs.push((rel.clone(), Arc::clone(&source)));
        modules.bind(db, &rel, source)?;
    }
    // W's reference graph (`w_relations`), in place of the empty binding the repository gave its relations, measured
    // for the cross-file part's plan.
    for (rel, source) in &w_relations {
        cross_stats.measured(rel, syntax::statistics(source.as_ref()).into_iter().map(|(c, rows, ndv, sq, sqd)| (c, [rows, ndv, sq, sqd])), []);
        match cross_inputs.iter_mut().find(|(r, _)| r == rel) {
            Some((_, held)) => *held = Arc::clone(source),
            None => cross_inputs.push((rel.clone(), Arc::clone(source))),
        }
        modules.bind(db, rel, Arc::clone(source))?;
    }
    // One fixpoint (no bounded rounds) reads each export from `x` when its first reader runs and drops it, and each
    // base relation held for it, after its last; rounds read them all, every round. A session's run keeps its
    // cross-file inputs for the next (`retain`, decision 0077), so it binds them all.
    drop(binding_base);
    let binding_exports = crate::code_rule_dsl::logic::profile::span(|| "bind the exports".into());
    // A run with the store keeps its cross-file part in the store's frames (t33 K4), a session's too: it starts from them and maintains them from the delta of its inputs. `RERAIL_CROSS_K4=off` keeps the
    // strata as before (whole strata run or kept, `kept_strata`), to compare.
    let k4 = durable.is_some() && crate::code_rule_dsl::logic::profile::var("RERAIL_CROSS_K4").map_or(true, |v| v != "off");
    let one_fixpoint = run_placed.v.rules().next().is_some() && !k4;
    // A new process that maintains its cross-file part from the store (t32 4.1) runs it as a session does: its
    // inputs bound before the run, not loaded as their first reader runs. Not a part whose requests the run answers
    // as it goes (0065 §2a, phase 0's loads): their answers are the loader's, which no kept row stands for.
    let kept_part_on = durable.is_some()
        && one_fixpoint
        && kept_strata::part_wanted()
        // Read from the part's version: a part with no answers has no relation they produce.
        && cross.placed().ok().is_some_and(|p| p.fields().is_ok_and(|f| f.answers().is_empty()))
        && !phase0::active();
    for rel in &split.exports {
        if one_fixpoint && !kept_part_on {
            let width = pf.width(rel);
            let empty = crate::code_rule_dsl::logic::native::component::columns_source((0..width).map(|c| format!("c{c}")).collect(), vec![Some(rerail_blocks::vector::Vector::new()); width], rerail_blocks::order::Order::on(0, &[]));
            modules.bind(db, rel, empty)?;
            continue;
        }
        let source = exports.borrow_mut().source(rel, pf.width(rel));
        cross_inputs.push((rel.clone(), Arc::clone(&source)));
        modules.bind(db, rel, source)?;
    }
    // The relations the cone of requests hands on: an output among them is published by the cross part (below).
    let from_cone: BTreeSet<String> = loading_rows.iter().map(|(rel, _)| rel.clone()).collect();
    // The cone of requests' rows and the answers, as the rest of the cross-file part reads them (decision 0065 §2a).
    if let Some((load, ..)) = &loading {
        let _ = load;
        for (rel, source) in std::mem::take(&mut loading_rows) {
            // Loading answers are inputs to maintenance as well as to execution: bound with the cross-file part's
            // inputs, their digests taken with the others' (`input_digests`, else of their rows).
            if let Some((_, held)) = cross_inputs.iter_mut().find(|(r, _)| r == &rel) {
                *held = Arc::clone(&source);
            } else {
                cross_inputs.push((rel.clone(), Arc::clone(&source)));
            }
            cross_stats.measured(&rel, syntax::statistics(source.as_ref()).into_iter().map(|(c, rows, ndv, sq, sqd)| (c, [rows, ndv, sq, sqd])), []);
            modules.bind(db, &rel, source)?;
        }
    }
    drop(binding_exports);
    // Callables asked in the cross-file part (`calls_in_part`): answered as its strata of their answers are reached,
    // each request whole, in one call into each file (`calls::Calls::answer_all`), on a connection of the callees'
    // own over the run's store.
    let part_calls: Option<std::cell::RefCell<calls::Calls>> = match calls_in_part {
        false => None,
        true => {
            let at = db.path().ok_or_else(|| Error::Plan("callable relations: the run's store has no path".to_owned()))?;
            let conn = rusqlite::Connection::open(at).map_err(|e| Error::Plan(format!("callable relations: {e}")))?;
            let program = callee_program.as_ref().ok_or_else(|| Error::Plan("callable relations: the callees have no program".to_owned()))?;
            Some(std::cell::RefCell::new(calls::Calls::new(&callees, program, lowered.ops, dialect, conn, modes)?))
        }
    };
    let mut answer_calls = |req: &str, asked: &crate::code_rule_dsl::logic::native::component::Asked| -> Result<Vec<(String, crate::code_rule_dsl::logic::native::component::Given)>> {
        let calls = part_calls.as_ref().filter(|c| c.borrow().answers(req)).ok_or_else(|| Error::Plan(format!("{req}: a request, and no callable answers it")))?;
        let state = call_held.borrow();
        if let Some(at) = state.unheld_of(asked) {
            return Err(Error::Plan(format!("{req}: a call into document {}, a partial memo hit (decision 0225 §2), whose rows are not held for calls", memo::document_of(at))));
        }
        let _s = crate::code_rule_dsl::logic::profile::span(|| "callables asked".into());
        calls.borrow_mut().answer(req, asked, &*state)
    };
    // Every callable's requests ready when the run reaches a stratum of their answers, answered in one call.
    let mut answer_calls_together = |asks: &[(String, crate::code_rule_dsl::logic::native::component::Asked)]| -> Result<Vec<(String, crate::code_rule_dsl::logic::native::component::Given)>> {
        let calls = part_calls.as_ref().ok_or_else(|| Error::Plan("requests, and no callable answers them".to_owned()))?;
        if let Some((req, _)) = asks.iter().find(|(r, _)| !calls.borrow().answers(r)) {
            return Err(Error::Plan(format!("{req}: a request, and no callable answers it")));
        }
        let state = call_held.borrow();
        if let Some(at) = asks.iter().find_map(|(_, rows)| state.unheld_of(rows)) {
            return Err(Error::Plan(format!("a call into document {}, a partial memo hit (decision 0225 §2), whose rows are not held for calls", memo::document_of(at))));
        }
        let _s = crate::code_rule_dsl::logic::profile::span(|| "callables asked".into());
        let given = calls.borrow_mut().answer_all(&asks.iter().map(|(r, rows)| (r.as_str(), rows)).collect::<Vec<_>>(), &*state)?;
        Ok(given.into_iter().flatten().collect())
    };
    // The source texts no wave took (decision 0300), and the chunks' freed pages, go back as the cross part begins
    // (`release_behind`).
    {
        let (files, bytes) = own_sources.release();
        crate::code_rule_dsl::logic::profile::decision("source texts read once (decision 0300)", || format!("{files} kept texts left untaken as the waves ended, {:.1} MB", bytes as f64 / 1e6));
    }
    crate::code_rule_dsl::prof::release_behind();
    phase("stats", statements.count());
    // What the file-local part left queued (the files' stats) goes to the writer now, not with the cross part's
    // writes at its end (decision 0296).
    crate::content_store::write_back::end_wave(crate::content_store::write_back::Boundary::Local);
    statements.enter("cross");
    // Strata a session's run evaluated, of all (decision 0077).
    let mut cross_strata: Option<(usize, usize)> = None;
    let mut cross_kept: Option<(usize, usize)> = None;
    let mut cross_maintained = 0;
    let mut cross_handed = 0usize;
    let mut cross_unloaded = 0usize;
    let mut cross_derived_again = 0;
    let mut cross_quiet = (0, 0);
    let mut cross_skipped = 0;
    let mut cross_unseen = Vec::new();
    // What the cross part binds as rows it holds (`Stats::held`): the exports. Its base relations are the corpus
    // batch's (decision 0458), views and made relations of the tapes, no held rows (`setfix::held_rel`).
    cross_stats.held = split.exports.iter().collect();
    let (mut cross_changed, mut cross_again) = (Vec::new(), BTreeMap::new());
    let mut cross_recursive = 0;
    // The typing relations (`typing::HELD`: `returns`, `functions`, by the function's symbol), held for the typing
    // outputs (`corpus::typing`), when the cross-file part derives them at their widths: a program that declares one
    // otherwise (`python/typing.rerail`'s `returns(f, t)`, per file, in a rule's program) has no table of it here.
    let wanted: BTreeSet<String> = typing::HELD
        .iter()
        .filter(|(r, w)| run_f.declared(r) && run_f.width(r) == *w)
        .map(|(r, _)| (*r).to_owned())
        .filter(|r| !head_outputs.contains(r))
        .collect();
    let mut typing_held: BTreeMap<String, Vec<Vector<i64>>> = BTreeMap::new();
    // Constant folding can leave an exported relation with facts and no rule heads, and the cone of requests can hold
    // every rule of an output (a request reads it, so its rules are the cone's): the cross-file part still has to
    // publish those rows, including for an empty corpus.
    if run_placed.v.rules().next().is_some() || run_f.outputs().any(|rel| run_f.facts(rel).is_some() || from_cone.contains(rel)) {
        // RERAIL_DUMP_CROSS=<file>: the cross-file part's rules, one per line, each run's after a line naming it,
        // appended (a phase's run and its reader's both; a debugging aid).
        if let Ok(path) = std::env::var("RERAIL_DUMP_CROSS") {
            use std::io::Write as _;
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                let _ = write!(f, "== {}\n{}", run_label(given), run_placed.v.rules().map(|r| format!("{}\n", run_placed.v.show_rule(r))).collect::<String>());
            }
        }
        let outputs_of = |rel: &str| head_outputs.iter().any(|o| o == rel);
        {
            // A new process keeps its cross-file part in the store, and maintains it as a session does (t32 4.1):
            // the session's branch, its kept part read from the store's frames and written back after the run.
            let kept_part: Option<std::sync::Mutex<HashMap<[u8; 32], retain::Retained>>> =
                kept_part_on.then(Default::default);
            // A run keeps its part in the frames (K4): held here for the run, read from them and written back to them.
            // (`kept_part` is t32 4.1's form of it, taken only with `RERAIL_CROSS_K4=off`.)
            let kept_cells: Option<std::sync::Mutex<HashMap<[u8; 32], retain::Retained>>> = k4.then(Default::default);
            match kept_part.as_ref().or(kept_cells.as_ref()) {
                // A session's run evaluates the strata whose inputs changed, the others' rows kept (decision 0077).
                Some(cell) => {
                    // A session maintains its cross-file part from the rows the last run kept: each relation is
                    // stored, not recomputed in its readers (decision 0099), so the next run has its old rows. An
                    // inlined one left none, and every stratum over it was derived again (about 100 a step at O125,
                    // against none stored). A relation the program declares `inline` stays so;
                    // `RERAIL_SESSION_INLINE=on` inlines as a full run does, to compare.
                    // The relations the program declares `inline`: inlined in a session as in a full run. The session
                    // keeps no rows of theirs (the run's `Outcome::inlined` names them), and the strata over them are
                    // derived again each run: the cost the author chose by writing `inline`.
                    let declared_inline: BTreeSet<String> = run_f.decls_by_name().into_iter().map(|(r, _)| r).filter(|r| run_f.qualified(r, "inline")).map(String::from).collect();
                    let maintained_part = match maintained_early.borrow_mut().take() {
                        Some(m) => m,
                        None => maintained_cross_of(shared_maintained, &cross)?,
                    };
                    let cross = &maintained_part;
                    // The run reads its version, not its tree (t36 item 7).
                    let cross_placed = cross.placed()?;
                    let cross_f = cross_placed.fields()?;
                    // Its strata, once for every pass below (the kept part's load, cut, frames and derived relations).
                    let cross_sccs = cross_placed.components()?;
                    // Each linear cost of a session's run is its own span (decision 0090, step 1).
                    let span = |name: &'static str| crate::code_rule_dsl::logic::profile::span(move || format!("session/{name}"));
                    let s = span("digest inputs");
                    // The base relations are read off the corpus batch and kept as their documents' digest alone, no
                    // rows (decision 0458), and the rows each was bound with: counted without making a document (a
                    // text test's, its kept statistics', which its `len`, a scan of the batch's strings, is not).
                    let digest_only: BTreeMap<String, Option<usize>> = stored.iter().map(|(r, _)| (r.clone(), totals.rows(r))).collect();
                    // A base relation's digest was taken when its source was made: its documents' (decision 0458). The
                    // others' are taken beside each other on the cores (decision 0741: 0.14 s on this thread before
                    // the cross part's first stratum).
                    let atoms = store.atoms_handle();
                    let missing: Vec<_> = cross_inputs.iter().filter(|(rel, _)| !input_digests.contains_key(rel)).map(|(rel, source)| (rel, source)).collect();
                    let made: Vec<(String, u64)> = crate::code_rule_dsl::logic::profile::par_pieces("an input's digest", &missing, 1, |piece| {
                        piece.iter().map(|(rel, source)| ((*rel).clone(), retain::digest(source.as_ref(), &retain::cells_of(&atoms, &cross_placed, &cross.domains, rel, source.columns().len())))).collect()
                    });
                    let mut digests: HashMap<String, u64> = cross_inputs.iter().filter_map(|(rel, _)| input_digests.get(rel).map(|&d| (rel.clone(), d))).chain(made).collect();
                    drop(s);
                    let (ckey, binds) = retain::keys(&prepared_key, cross.digest()?);
                    // The Git functors' answers move between runs: an input of the strata that call them, by the
                    // digest of the last run's questions answered now (`strings::git::Answers`), kept under the cross
                    // program (`binds`) with this run's answers.
                    let mut git_answers = retain::reads_git(&cross_placed).then(|| {
                        let key = format!("git-answers:{}", crate::content_store::observe::hex(&binds));
                        let rows = observe(|o| o.run_record(&key)).and_then(|(rows, _)| reuse::decode_consulted(&rows)).unwrap_or_default();
                        let answers = crate::code_rule_dsl::logic::strings::git::Answers::again(root, rows);
                        digests.insert(retain::GIT.to_owned(), answers.digest());
                        (key, answers)
                    });
                    // The callables' answers read the files they are asked into: an input of their strata, by the
                    // run's documents (`retain::CALLS`).
                    if part_calls.is_some() {
                        digests.insert(retain::CALLS.to_owned(), retain::calls_digest(&run_docs_held.lock().expect("the run's documents")));
                    }
                    part_keys.lock().expect("the parts' keys").push(ckey);
                    let mut cells = cell.lock().expect("the session's cross-file part");
                    // Taken out while the run uses it; a run that fails leaves no kept part for this program.
                    // Kept by the cross program alone (`binds`): a file-local rule's edit changes `ckey`, not the part's
                    // program, whose inputs `cut` compares by digest. The part is taken under this run's key.
                    let mut cell = cells.remove(&binds).map(|c| c.rekeyed(ckey));
                    if let Some(c) = cell.as_mut() {
                        c.rebind(store)?;
                    }
                    let mut kept_frames = None;
                    if kept_part.is_some() {
                        let (loaded, p) = kept_strata::load(store, root, ckey, binds, &cross_placed, &cross.domains, &cross_sccs, &cross_inputs, &digests)?;
                        (cell, kept_frames) = (loaded, Some(p));
                    }
                    // The phase's space (`kept_strata::space`): a relation two programs of one phase derive alike (its
                    // rules' identity) is one frame, kept once; phase 1's inputs and the pack's are in spaces apart.
                    let frames_space = kept_strata::space(root);
                    if cell.is_none() && kept_cells.is_some() {
                        let _s = span("the kept part, from the frames");
                        let strata = cross_idents.iter().find(|(d, _)| *d == cross_placed.digest()).map(|(_, s)| s);
                        cell = Some(retain::Retained::bind_kept_named(store, frames_space, ckey, binds, &cross_placed, &cross_sccs, &digests, strata)?);
                        if let (Some(c), Some(k)) = (cell.as_mut(), kept_loaded.as_ref()) {
                            c.adopt_inputs(k);
                        }
                        // The base relations' old versions (decision 0458), where the frames keep them as changed.
                        if let Some(c) = cell.as_mut() {
                            c.adopt_old_inputs(&base_olds);
                        }
                    }
                    let mut cut = retain::cut(cell.as_ref(), ckey, &cross_placed, &cross_sccs, &digests)?;
                    if kept_frames.is_some() {
                        cross_kept = Some(cut.strata);
                    }
                    // The documents whose content and key are its last run's, under its memo plan:
                    // those the base relations' documents' table names and the compare before the first wave found
                    // unchanged (`old_base`, decision 0458). An input's rows of them are as they were, and only the
                    // others' rows are hashed (`retain::document_delta_except`, t43 step 14).
                    let plan_now = table_tag;
                    let same_docs: Option<rustc_hash::FxHashSet<i64>> = match cell.as_ref() {
                        Some(kept) => {
                            let now = run_docs_held.lock().expect("the run's documents");
                            // The files changed since the documents' table: as 0458's compare found them, else (a run
                            // whose compare was not made: inside another run's waves, where no store is read) from
                            // the table as the kept part's space holds it, bound before the first wave. A file whose
                            // key or content differs from the table's, or that it lacks.
                            let changed: Option<BTreeSet<String>> = match old_base.as_ref() {
                                Some((changed, _)) => Some(changed.clone()),
                                None => {
                                    // The table read before the first wave (`base_table`), else read here once.
                                    let read;
                                    let docs: Option<&[retain::PlacedDocument]> = match (&base_table, base_table_plan.get()) {
                                        (Some(docs), _) => Some(docs),
                                        (None, None) => {
                                            read = kept.bound_space().map(|b| retain::base_documents_in(store, b, binds)).transpose()?.flatten();
                                            if let Some(t) = &read {
                                                base_table_plan.set(Some(t.plan));
                                            }
                                            read.as_ref().map(|t| t.docs.as_slice())
                                        }
                                        (None, Some(_)) => None,
                                    };
                                    docs.map(|table| {
                                        let was: HashMap<&str, (i64, memo::Content)> = table.iter().map(|((p, k, c), _)| (p.as_str(), (*k, *c))).collect();
                                        now.iter().filter(|(p, (c, k))| !was.get(p.as_str()).is_some_and(|&(wk, wc)| keptstats::same((wc, wk), (*c, *k)))).map(|(p, _)| p.clone()).collect()
                                    })
                                }
                            };
                            // Only under this run's memo plan is a document of the same content and key taken to hold
                            // the rows it held; where entries are keyed by settings or probes too, only one the memo
                            // replayed (`memo_hit_paths`).
                            let hit = memo_hit_paths.lock().expect("the memo's hits");
                            let keyed_beyond_content = !settings_scopes.is_empty() || !stage_digests.is_empty();
                            if std::env::var_os("RERAIL_STRATA_LIVE").is_some() {
                                eprintln!(
                                    "RERAIL_STRATA_LIVE unchanged documents: compare {}, table {}, changed {:?}, table's plan {}",
                                    if old_base.is_some() { "made" } else { "not made" },
                                    if base_table.is_some() { "read" } else { "not read" },
                                    changed.as_ref().map(|c| c.len()),
                                    match base_table_plan.get() { Some(Some(p)) if p == plan_now => "this run's", Some(Some(_)) => "another", Some(None) => "none", None => "not read" }
                                );
                            }
                            changed.filter(|_| base_table_plan.get() == Some(Some(plan_now))).map(|changed| {
                                now.iter().filter(|(p, _)| !changed.contains(*p) && (!keyed_beyond_content || hit.contains(*p))).map(|(_, (_, d))| *d).collect()
                            })
                        }
                        None => None,
                    };
                    crate::code_rule_dsl::logic::profile::decision("documents as the last run read them", || match &same_docs {
                        Some(s) => format!("{} of {} documents: their inputs' rows not hashed again", s.len(), run_docs_held.lock().expect("the run's documents").len()),
                        None => "no record of the last run's documents (none kept)".to_owned(),
                    });
                    // Decision 0117 step 4: a maintained run reads the kept rows where a stratum it reaches reads them.
                    let drive = cross_f.gates().is_empty() && std::env::var_os("RERAIL_MAINTAIN_WHOLE").is_none();
                    // A changed input's old rows of the unchanged documents are its new rows, read in place
                    // (`retain::OldInput`).
                    let new_input = |rel: &str| -> Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> {
                        cross_inputs.iter().find(|(r, _)| r == rel).map(|(_, s)| Arc::clone(s))
                    };
                    let news = same_docs.as_ref().map(|same| retain::NewInputs { same, source: &new_input });
                    if let Some(kept) = cell.as_mut().filter(|_| kept_cells.is_some()) {
                        if let Some((rels, rows)) = kept.load(store, &cut, &cross_placed, &split.locations, drive, news.as_ref())? {
                            crate::code_rule_dsl::logic::profile::decision("the kept part, from the frames (t33 K4)", || format!("{rels} relations' rows read ({rows} rows) for the strata that run"));
                        } else {
                            cut = retain::cut(None, ckey, &cross_placed, &cross_sccs, &digests)?;
                        }
                    }
                    // The callables' last answers, for the files as the last run read them (`calls::Calls::keep`):
                    // read where the kept part holds them.
                    if let (Some(calls), Some(kept), Some(same)) = (part_calls.as_ref(), cell.as_ref().filter(|k| kept_cells.is_some() && k.is_of(ckey)), same_docs.as_ref()) {
                        for c in &callees {
                            if let (Some(keys), Some(answers)) = (kept.derived_source(store, &c.callable.request), kept.derived_source(store, &c.callable.rel)) {
                                calls.borrow_mut().keep(&c.callable.request, keys, answers, same.clone());
                            }
                        }
                    }
                    let was_kept = cell.as_ref().filter(|_| kept_cells.is_some()).and_then(|k| k.in_kept().cloned());
                    // An input with the rows it had is read from the last run's source, with its indexes and statistics.
                    let s = span("bind unchanged inputs");
                    let same = cell.as_ref().map(|kept| kept.same_inputs(ckey, &digests)).unwrap_or_default();
                    let at: HashMap<String, usize> = cross_inputs.iter().enumerate().map(|(i, (r, _))| (r.clone(), i)).collect();
                    for (rel, source) in same {
                        if let Some(&i) = at.get(rel.as_str()) {
                            modules.bind(db, &rel, Arc::clone(&source))?;
                            cross_inputs[i].1 = source;
                        }
                    }
                    drop(s);
                    // The O125 spike's progress: each step of a session's run, with this thread's CPU.
                    let trace = std::env::var_os("RERAIL_SPIKE_DELTA").is_some();
                    let step = |what: &str| {
                        if trace {
                            let cpu = { let (u, s) = thread_usage(); u + s };
                            eprintln!("O125 step {what} at {:.1} s CPU", cpu);
                        }
                    };
                    step(&format!("cut: {} of {} strata to run; inputs changed: {}", cut.strata.0, cut.strata.1, cut.changed.len()));
                    if cut.strata.0 > 0 {
                        crate::code_rule_dsl::logic::costs::begin_read();
                    }
                    if std::env::var_os("RERAIL_CROSS_VERIFY").is_some() {
                        let read: BTreeSet<&str> = cross_placed.v.rules().flat_map(|r| r.reads()).map(|a| cross_placed.v.rel_name(a.rel())).collect();
                        let undigested: Vec<&str> = cross_f.inputs().filter(|r| !digests.contains_key(*r) && read.contains(r)).collect();
                        eprintln!("O125_VERIFY inputs read but not digested: {undigested:?}");
                    }
                    // Changed strata maintain their rows from deltas where they can (stage 2, `maintain`).
                    let s = span("rewrite and old sources");
                    // An input's delta, asked for by the maintained strata that read it (`maintain::rewrite`), in this
                    // order: kept beside it (its changed owners' rows gained and lost, decision 0117 step 2); found by
                    // hashing its documents (`retain::document_delta`); else made by the diff rules.
                    // `RERAIL_DIFF_INPUTS` leaves every one to the rules.
                    let by_rules_only = std::env::var_os("RERAIL_DIFF_INPUTS").is_some();
                    let mut hashed = Vec::<String>::new();
                    // The kept inputs' digests by owner after the edit (decision 0117 step 2), for the frames written back.
                    let mut input_docs: HashMap<String, Arc<retain::Docs>> = std::mem::take(&mut kept_input_docs);
                    let mut from_owners = 0usize;
                    let mut answer = |rel: &str| -> Option<(Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)> {
                        if by_rules_only {
                            return None;
                        }
                        // A kept input's delta is beside it: the rows its changed owners gained and lost.
                        if let Some((plus, minus)) = given_deltas.get(rel) {
                            from_owners += 1;
                            return Some((Arc::clone(plus), Arc::clone(minus)));
                        }
                        // A text test is a test of a string (decision 0494): a probe tests the string probed, whatever
                        // documents hold it, so no edit changes a row a rule reads, and its delta is empty. Diffed by
                        // the rules, its rows now were its every string's, every document made (Q332).
                        if cross_vocabulary.tests.iter().any(|(t, _)| t == rel) {
                            if std::env::var_os("RERAIL_STRATA_LIVE").is_some() {
                                eprintln!("RERAIL_STRATA_LIVE input delta {rel}: none, a text test (decision 0494)");
                            }
                            let none = || -> Arc<dyn crate::code_rule_dsl::facts::vtab::Source> {
                                Arc::new(crate::code_rule_dsl::facts::vtab::Relation::from_rows(&[super::sql_col(rel, 0).as_str()], rerail_blocks::order::Order::on(0, &[]), &mut std::iter::empty()))
                            };
                            return Some((none(), none()));
                        }
                        // What the Git functors answer and the files the callables are asked into have no rows: the
                        // strata that read them are derived or asked again, from no delta.
                        if rel == retain::GIT || rel == retain::CALLS {
                            return None;
                        }
                        let kept = cell.as_ref()?;
                        let Some((_, new)) = cross_inputs.iter().find(|(r, _)| r == rel) else {
                            if std::env::var_os("RERAIL_PROFILE").is_some() { eprintln!("rerail: input delta of {rel}: not among the cross part's inputs, diffed by rules"); }
                            return None;
                        };
                        let live = std::env::var_os("RERAIL_STRATA_LIVE").is_some();
                        let Some(old) = kept.input_source(rel) else {
                            if live {
                                eprintln!("RERAIL_STRATA_LIVE input delta {rel}: by the rules (no old rows kept)");
                            }
                            return None;
                        };
                        let _s = crate::code_rule_dsl::logic::profile::span(|| "session/input delta by document".into());
                        let same = same_docs.as_ref();
                        let Some((delta, docs)) = retain::document_delta_except(rel, old, kept.input_docs(rel).map(|d| d.as_ref()), new, retain::group_col(&cross_placed, &split.locations, rel), &retain::cells_of(&store.atoms_handle(), &cross_placed, &cross.domains, rel, new.columns().len()), same, kept.input_ranges(rel).map(|r| r.as_ref())) else {
                            if trace { eprintln!("rerail: input delta of {rel}: not by document (old columns {:?}, new {:?}, {} and {} rows), diffed by rules", old.columns(), new.columns(), old.len(), new.len()); }
                            if live {
                                eprintln!("RERAIL_STRATA_LIVE input delta {rel}: by the rules (no document delta)");
                            }
                            return None;
                        };
                        input_docs.insert(rel.to_owned(), docs);
                        hashed.push(rel.to_owned());
                        crate::code_rule_dsl::logic::plan::corpus::maintain::shape::input_hashed();
                        if std::env::var_os("RERAIL_SPIKE_DELTA").is_some() {
                            eprintln!("O125 input delta {rel}: +{} -{} of {} rows", delta.0.len(), delta.1.len(), new.len());
                        }
                        Some(delta)
                    };
                    // Decision 0117 step 3: with a kept part, the run walks the base program and makes a stratum's
                    // maintained form when a changed read reaches it (`Driver`); the inputs' deltas are taken here.
                    // `RERAIL_MAINTAIN_WHOLE` rewrites the whole program first, as before. A kept part that keeps
                    // nothing (the part's first run) has nothing to maintain, and is not driven: the run derives every
                    // stratum, as one with no kept part does, its ready strata issued ahead on the scoreboard at once
                    // (decision 0113), not one at a time on this thread (decision 0736: on the rules over `all`, 122
                    // strata, 11.2 s on one core, 19 of them on the critical path).
                    let driven = cell.as_ref().is_some_and(|c| !c.keeps_nothing()) && drive;
                    let mut seeds: Vec<String> = Vec::new();
                    let mut given_rels: BTreeSet<String> = BTreeSet::new();
                    let mut maintained = if driven {
                        let (m, s, g) = driven_part(&cut, cross, &mut answer)?;
                        seeds = s;
                        given_rels = g;
                        m
                    } else {
                        // No kept part, or a part with gates (which the level driver does not walk): the strata the cut
                        // runs are derived again from their reads, the clean ones bound as kept (decision 0364: no
                        // maintained forms).
                        maintain::Maintained::again(cut.program(cross)?, cut.strata.0)
                    };
                    if maintain::levels_wanted() && !driven {
                        qualify(&mut maintained.program, |heads, qualifiers| {
                            for rel in heads {
                                qualifiers.entry(rel.clone()).or_default().insert("levels".to_owned());
                            }
                        })?;
                    }
                    crate::code_rule_dsl::logic::profile::decision("input deltas", || {
                        format!("{from_owners} inputs' deltas kept beside them (decision 0117 step 2); {} found by hashing their documents, {} of them every row", hashed.len(), crate::code_rule_dsl::logic::plan::corpus::maintain::shape::now().inputs_hashed_whole)
                    });
                    if std::env::var_os("RERAIL_SPIKE_DELTA").is_some() {
                        eprintln!("O125 input deltas: {from_owners} kept beside them, by hashing {hashed:?}");
                    }
                    drop(s);
                    // What the session keeps for the next run is stored, not inlined into its readers (decision
                    // 0099): its rows are read back to be kept, and maintained from them next run. A relation the
                    // program declares `inline` is the exception (above): it
                    // stays inlined, and is not read back (`Outcome::inlined`). `RERAIL_SESSION_INLINE=on` inlines as a
                    // full run does, to compare (as above).
                    if !std::env::var("RERAIL_SESSION_INLINE").is_ok_and(|v| v == "on") {
                        let stored: BTreeSet<String> = cut.derived(&cross_sccs)?.into_iter().chain(wanted.iter().cloned()).collect();
                        qualify(&mut maintained.program, |_, qualifiers| {
                            for rel in stored.into_iter().filter(|r| !declared_inline.contains(r)) {
                                let q = qualifiers.entry(rel).or_default();
                                q.remove("inline");
                                q.insert("no_inline".to_owned());
                            }
                        })?;
                    }
                    // RERAIL_DUMP_MAINTAINED=<file>: the maintained program's rules, appended each run (a debugging aid).
                    if let Ok(path) = std::env::var("RERAIL_DUMP_MAINTAINED") {
                        use std::io::Write as _;
                        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                            let _ = writeln!(f, "=== run");
                            let v = &maintained.program.version;
                            for r in v.rules() {
                                let _ = writeln!(f, "{}", v.show_rule(r));
                            }
                        }
                    }
                    let part = &maintained.program;
                    // The part's fields, read from its version: no reader below decodes its tree.
                    let placed = part.placed()?;
                    let fields = placed.fields()?;
                    step(&format!("rewrite: {} maintained ({} recursive), {} derived again, {} rules", maintained.maintained, maintained.recursive, maintained.derived_again, placed.v.rules().count()));
                    let mut stats = cross_stats;
                    let s = span("bind and measure kept");
                    let clean = cell.as_ref().map(|kept| cut.sources(kept, &|r| fields.is_input(r))).unwrap_or_default();
                    // The clean relations the part reads that are left stored: bound where a stratum reads them.
                    let clean_reads: BTreeSet<String> = fields.inputs().filter(|r| cut.clean.contains(*r) && !clean.iter().any(|(c, _, _)| c == r)).map(str::to_owned).collect();
                    // Each kept relation bound with the statistics a run measured of it while it is kept as it is
                    // (decision 0094 §4), made when first planned with (decision 0101 §4); `RERAIL_EAGER_KEPT_STATS`
                    // makes them all at binding, as before.
                    let mut binder = Binder {
                        constants: constants_tested_in(&placed.v).into_iter().map(|(r, c)| (r.to_owned(), c)).collect(),
                        cell: cell.as_ref(),
                        measured_kept: cell.as_ref().map(retain::Retained::measured_all).unwrap_or_default(),
                        lazy_kept: std::env::var_os("RERAIL_EAGER_KEPT_STATS").is_none(),
                        lazies: Vec::new(),
                    };
                    // The clean relations, and the changed inputs' deltas.
                    for (rel, source, held) in clean {
                        bind_kept(&mut binder, &modules, db, &mut stats, rel, source, held)?;
                    }
                    drop(s);
                    let derived = cut.derived(&cross_sccs)?;
                    let mut keep = wanted.clone();
                    // An output is written to its table, where the write phase reads it, and read back from there.
                    keep.extend(derived.iter().filter(|rel| !fields.is_output(rel)).cloned());
                    // The O125 spike (`RERAIL_SPIKE_DELTA`): each maintained relation's overdeleted and inserted rows.
                    let spike = std::env::var_os("RERAIL_SPIKE_DELTA").is_some();
                    step("bound; running");
                    // `RERAIL_CROSS_DEMAND_SPLIT`: keep the demand split in a session (to measure what dropping it costs).
                    let _whole = std::env::var_os("RERAIL_CROSS_DEMAND_SPLIT").is_none().then(super::demand::whole_relations);
                    let verify_stats = std::env::var_os("RERAIL_CROSS_VERIFY").map(|_| stats.clone());
                    let s = span("plan and evaluate");
                    // Nothing to run (t33 K4): no stratum the cut runs, none derived and no input changed. Every
                    // relation is clean, its rows the kept part's, and the outputs are the clean ones it holds
                    // (`cut.outputs`, below): the program is not normalized, planned or walked, as a run that reaches
                    // no stratum would walk it to no effect.
                    // What is read after it (typing's `returns`): a clean relation's rows where the kept part holds
                    // them, an input's where the run binds it, else none (nothing is derived: the run makes none).
                    let wanted_kept: Vec<(String, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)> = cell
                        .as_ref()
                        .map(|k| {
                            wanted
                                .iter()
                                .filter_map(|w| {
                                    let clean = cut.clean.contains(w).then(|| k.kept(w).map(|(h, _)| h.source((0..fields.width(w)).map(|c| format!("c{c}")).collect()))).flatten();
                                    clean.or_else(|| cross_inputs.iter().find(|(r, _)| r == w).map(|(_, src)| Arc::clone(src))).map(|src| (w.clone(), src))
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    // Each output is then read where it is: a clean one from the kept part (`clean_outputs`), one that is
                    // an input (a part's findings handed on) where the run binds it. Any other (a view of an input, any
                    // output of a run with no kept part) needs the run.
                    let bound_outputs: Vec<&str> = cross_f.outputs().filter(|o| !cut.clean.contains(*o)).collect();
                    let quiet = driven
                        && cut.strata.0 == 0
                        && cut.changed.is_empty()
                        && cell.is_some()
                        && bound_outputs.iter().all(|o| cross_inputs.iter().any(|(r, _)| r == o))
                        && cut.derived(&cross_sccs)?.is_empty();
                    // A cross part that runs plans: the store's kept plans read before it (its loads' waves among it).
                    if !quiet {
                        super::settle_stored();
                    }
                    // A derived relation derived again (no delta: every one of a cold run's, a new build's first) is handed
                    // off once no later stratum reads it, its frame made then, and the engine drops its rows (Q74): only
                    // where the frames are written, and not one the caller reads after the run or a check reads. One
                    // maintained by a delta is held, and written as its delta at the end. A run that keeps nothing (no
                    // clean relation: a cold run, a new build's first) lets its inputs go too: their frames written
                    // before the run, each input (its rows and the indexes built in them) let go after its last reader
                    // (`Hooks::unload`). Its part is not held for the next run (it reads the frames), so neither are
                    // its inputs; a run that keeps some (a session's edit) keeps its inputs for the next (0094 §4).
                    // Never with the kept strata (`kept_strata::keep`, which writes each input as held): those need
                    // one fixpoint, the frames need K4.
                    let hand_off = was_kept.is_some()
                        && !spike
                        && std::env::var_os("RERAIL_CROSS_VERIFY").is_none()
                        && std::env::var("RERAIL_CROSS_HAND_OFF").map_or(true, |v| v != "off");
                    let handed: std::cell::RefCell<HashMap<String, retain::Handed>> = std::cell::RefCell::new(HashMap::new());
                    let mut unloaded: Vec<String> = Vec::new();
                    let let_go_inputs = hand_off && cut.clean.is_empty();
                    // The relations the driver derives again (`Maintain::no_delta`), as it reaches them.
                    let derived_again: std::cell::RefCell<BTreeSet<String>> = std::cell::RefCell::new(BTreeSet::new());
                    // The inputs' frames, before the run: they depend on the inputs alone.
                    let inputs_done = match (&was_kept, let_go_inputs) {
                        (Some(was), true) => {
                            let written = retain::write_input_kept(store, was, &cross_placed, &cross.domains, &split.locations, &cross_inputs, &digests, &|rel: &str| input_docs.get(rel).cloned(), &digest_only);
                            crate::content_store::write_back::end_wave(crate::content_store::write_back::Boundary::CrossInputs);
                            Some(written)
                        }
                        _ => None,
                    };
                    // Read after the run (`wanted`) or written as an output: its rows are held to the run's end, but its
                    // entry is put here as a handed one's is, once no later stratum reads it, so the store's writer packs
                    // it while the run goes on, not after it (the cross part's largest, `public_candidate`, `rf_method`,
                    // `rf_super_method`, were 0.5 s of puts written after the run). Its reads are told at the write.
                    let put_early: std::cell::RefCell<HashMap<String, retain::Handed>> = std::cell::RefCell::new(HashMap::new());
                    // `false`: not taken, so the run holds it to its end as before.
                    // A callable's requests and answers are kept held (`calls_in_part`): the next run's calls are
                    // answered from them (`calls::Calls::keep`), and its answers' delta made against them.
                    let call_rel = |rel: &str| part_calls.is_some() && callees.iter().any(|c| c.callable.request == rel || c.callable.rel == rel);
                    let mut hand = |rel: &str| -> Result<bool> {
                        if (driven && !derived_again.borrow().contains(rel)) || call_rel(rel) {
                            return Ok(false);
                        }
                        let held_to_end = wanted.contains(rel) || fields.is_output(rel);
                        let Some(held) = crate::code_rule_dsl::logic::native::component::held(db, rel) else { return Ok(false) };
                        let Some(h) = retain::Handed::of(store, &cross_placed, &cross.domains, rel, &held, was_kept.as_ref()) else { return Ok(false) };
                        if held_to_end {
                            put_early.borrow_mut().insert(rel.to_owned(), h);
                            return Ok(false);
                        }
                        handed.borrow_mut().insert(rel.to_owned(), h);
                        Ok(true)
                    };
                    // An input no later stratum reads: its binding, its place among the run's inputs and its
                    // export's rows let go, so its rows and the indexes built in them go (the engine has dropped
                    // its own copy, `forget_inputs_of`). Not one read after the run (`wanted`).
                    let mut unload = |gone: &[String]| -> Result<()> {
                        for rel in gone.iter().filter(|r| !wanted.contains(*r)) {
                            if let Some(b) = modules.get(rel) {
                                b.clear();
                            }
                            if let Some((_, held)) = cross_inputs.iter_mut().find(|(r, _)| r == rel) {
                                let columns = held.columns();
                                let width = columns.len();
                                *held = crate::code_rule_dsl::logic::native::component::columns_source(columns, vec![Some(rerail_blocks::vector::Vector::new()); width], rerail_blocks::order::Order::on(0, &[]));
                            }
                            exports.borrow_mut().release(rel);
                            unloaded.push(rel.clone());
                        }
                        Ok(())
                    };
                    let got = match driven.then_some(()) {
                        Some(()) if quiet => {
                            for (rel, s) in wanted_kept {
                                if let Some(width) = typing::held_width(&rel) {
                                    typing_held.insert(rel.clone(), (0..s.len()).map(|i| (0..width).map(|c| s.value(i, c)).collect()).collect());
                                }
                            }
                            crate::code_rule_dsl::logic::profile::decision("maintenance driven by deltas (decision 0117 step 3)", || format!("nothing to run: 0 of {} strata, no input changed; not walked", cut.strata.1));
                            let (outputs, nodes) = super::decode_bound(db, cross, &bound_outputs)?;
                            Outcome { walked: (0, cut.strata.1, cut.strata.1), outputs, nodes, ..Default::default() }
                        }
                        // Decision 0117 step 3: the base program, each stratum maintained by its own form when reached.
                        Some(()) => {
                            let kept = cell.as_ref().expect("a driven run has a kept part");
                            // The clean reads left stored: known by their rows' count until a stratum reads them.
                            let counts = kept.stored_rows(store, &clean_reads.iter().cloned().collect::<Vec<_>>());
                            for rel in &clean_reads {
                                let width = fields.arity(rel).unwrap_or(0);
                                let rows = counts.get(rel).copied().unwrap_or(1);
                                stats.lazily(rel, rows, Arc::new(crate::code_rule_dsl::logic::plan::Unbound { rel: rel.clone(), width, rows }));
                            }
                            let mut driver = Driver {
                                cross_placed: &cross_placed,
                                kept,
                                store: Some(store),
                                clean_reads,
                                at_end: wanted.clone(),
                                binder: &mut binder,
                                modules: &modules,
                                db,
                                has_delta: given_rels,
                                no_delta: BTreeSet::new(),
                                derived_again: &derived_again,
                                maintains: BTreeSet::new(),
                                seeds: std::mem::take(&mut seeds),
                                given: maintained.given.clone(),
                                // The whole program's proofs (0364 §5), else none: a program the split holds whole may
                                // not stratify as one (phase 1's C includes read their own results negatively, ranked by
                                // phase), though each part it runs does; the part's run then checks its own version.
                                proofs: crate::code_rule_dsl::logic::plan::kept_analyses::kept::<crate::code_rule_dsl::logic::plan::wellfounded::Proofs>(&split.program).ok(),
                                calls_moved: cut.changed.iter().any(|c| c == retain::CALLS),
                            };
                            let hooks = crate::code_rule_dsl::logic::plan::Hooks { answer: part_calls.is_some().then_some(&mut answer_calls as crate::code_rule_dsl::logic::plan::Answer<'_>), answer_together: part_calls.is_some().then_some(&mut answer_calls_together as crate::code_rule_dsl::logic::plan::AnswerTogether<'_>), maintain: Some(&mut driver), hand_off: hand_off.then_some(&mut hand as &mut dyn FnMut(&str) -> Result<bool>), unload: let_go_inputs.then_some(&mut unload as &mut dyn FnMut(&[String]) -> Result<()>), texts: Some(Arc::clone(&vocabulary)), ..Default::default() };
                            let got = super::run_atoms_native_hooked(part, db, "main", stats, keep, modes, hooks)?;
                            let (rows_read, rels_read) = kept.admitted();
                            if std::env::var_os("RERAIL_STATS_KEEP_TRACE").is_some() {
                                eprintln!("rerail: kept rows read where reached: {rels_read} relations ({rows_read} rows); {} relations left stored, unread", got.unread.len());
                            }
                            crate::code_rule_dsl::logic::profile::decision("the kept part, from the frames, where reached (decision 0117 step 4)", || {
                                format!("{rels_read} relations' rows read ({rows_read} rows) for the strata reached; {} relations left stored, unread", got.unread.len())
                            });
                            let (reached, quiet, of) = got.walked;
                            // Each stratum's one outcome, as the run counted it (0364 R9).
                            (maintained.maintained, maintained.recursive) = got.maintained;
                            maintained.again = got.again.clone();
                            maintained.derived_again = maintained.again.len();
                            if !maintained.again.is_empty() {
                            crate::code_rule_dsl::logic::profile::decision("strata derived again, by reason (0364 R3, R4)", || {
                                let mut by: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
                                for (rel, why) in &maintained.again {
                                    by.entry(why).or_default().push(rel);
                                }
                                let label = run_label(given);
                                by.iter().map(|(why, rels)| format!("{label}: {why}: {} ({}{})", rels.len(), rels.iter().take(6).copied().collect::<Vec<_>>().join(", "), if rels.len() > 6 { ", …" } else { "" })).collect::<Vec<_>>().join("; ")
                            });
                            }
                            crate::code_rule_dsl::logic::profile::decision("maintenance driven by deltas (decision 0117 step 3)", || {
                                format!("{reached} of {of} strata reached by a changed read: {} maintained ({} recursive), {} derived again; {quiet} not reached, held as kept", maintained.maintained, maintained.recursive, maintained.derived_again)
                            });
                            step(&format!("driven: {reached} of {of} strata reached, {} maintained, {} derived again, {quiet} quiet", maintained.maintained, maintained.derived_again));
                            got
                        }
                        None if hand_off => {
                            let hooks = crate::code_rule_dsl::logic::plan::Hooks { answer: part_calls.is_some().then_some(&mut answer_calls as crate::code_rule_dsl::logic::plan::Answer<'_>), answer_together: part_calls.is_some().then_some(&mut answer_calls_together as crate::code_rule_dsl::logic::plan::AnswerTogether<'_>), hand_off: Some(&mut hand), unload: let_go_inputs.then_some(&mut unload as &mut dyn FnMut(&[String]) -> Result<()>), texts: Some(Arc::clone(&vocabulary)), ..Default::default() };
                            super::run_atoms_native_hooked(part, db, "main", stats, keep, modes, hooks)?
                        }
                        None if part_calls.is_some() => {
                            let hooks = crate::code_rule_dsl::logic::plan::Hooks { answer: Some(&mut answer_calls), answer_together: Some(&mut answer_calls_together), texts: Some(Arc::clone(&vocabulary)), ..Default::default() };
                            super::run_atoms_native_hooked(part, db, "main", stats, keep, modes, hooks)?
                        }
                        None => texts_run(part, db, stats, keep, modes, &vocabulary)?,
                    };
                    drop(s);
                    let handed = handed.into_inner();
                    let handed_any = !handed.is_empty() || !unloaded.is_empty();
                    cross_handed += handed.len();
                    cross_unloaded += unloaded.len();
                    if hand_off {
                        crate::code_rule_dsl::logic::profile::decision("derived relations handed off (Q74)", || format!("{} relations' entries put once no later stratum read them, their rows let go", handed.len()));
                        crate::code_rule_dsl::logic::profile::decision("inputs let go (Q74)", || format!("{} inputs' rows and indexes let go after their last reader, their entries put before the run: {}", unloaded.len(), unloaded.join(", ")));
                    }
                    cross_atoms_ahead(store);
                    let Binder { mut measured_kept, lazies, .. } = binder;
                    let mut got = got;
                    // The relations whose rows are as they were (decision 0117 step 4): their frames are not written.
                    let unchanged_rels = std::mem::take(&mut got.unchanged);
                    let run_deltas = std::mem::take(&mut got.deltas);
                    let (run_quiet, run_skipped, run_unseen) = (got.quiet, got.walked.1, std::mem::take(&mut got.unseen));
                    step("ran");
                    step("collected");
                    if spike {
                        for (rel, why) in &maintained.again {
                            eprintln!("O125 derived-again {rel}: {why}");
                        }
                        eprintln!("O125 total: strata {} of {} run, {} maintained ({} recursive), {} derived again", cut.strata.0, cut.strata.1, maintained.maintained, maintained.recursive, maintained.derived_again);
                    }
                    let s = span("copy derived out");
                    for (rel, width) in typing::HELD {
                        if wanted.contains(rel) && got.kept.contains(rel) {
                            typing_held.insert(rel.to_owned(), held_rows(db, &got, rel, width)?);
                        }
                    }
                    // A relation of no columns is a flag its rows' count holds, which columns do not: derived again.
                    // A relation the engine holds is kept as it is, with its indexes (decision 0090 step 3); one the
                    // run left in a table (an output) is read from there. One the run recomputed in its readers
                    // (decision 0099) has neither: it is not kept, as one past the budget, and the next run derives it.
                    // The relations of the strata the native engine ran this run (each a key `a/b/…`).
                    let ran_native: BTreeSet<&str> = got.native.iter().flat_map(|k| k.split('/')).collect();
                    if std::env::var_os("RERAIL_SHAPE_TRACE").is_some() {
                        for rel in &derived {
                            let why = if got.inlined.contains(rel.as_str()) { "inlined" } else if got.unread.contains(rel.as_str()) { "unread" } else if handed.contains_key(rel.as_str()) { "handed" } else if fields.width(rel) == 0 { "no columns" } else { continue };
                            eprintln!("RERAIL_SHAPE_TRACE not kept {rel}: {why}");
                        }
                    }
                    // A view of one input is not kept (decision 0090): the next run reads it over the input's rows.
                    let rows = derived
                        .iter()
                        .filter(|rel| !got.inlined.contains(rel.as_str()) && !got.unread.contains(rel.as_str()) && !handed.contains_key(rel.as_str()))
                        .map(|rel| (rel, fields.width(rel)))
                        .filter(|(_, width)| *width > 0)
                        .map(|(rel, width)| {
                            // Take the native engine's held `Arc<InRel>` directly whenever this run derived it natively
                            // (`got.kept` or `ran_native`) or kept it quiet/unchanged in memory (`unchanged_rels`,
                            // `Slot::Quiet`), avoiding copying every output row out via `held_rows` and rebuilding an
                            // identical `InRel::flat`. Only a SQL stratum's relation needs `held_rows`.
                            let held = got.kept.contains(rel.as_str()).then(|| crate::code_rule_dsl::logic::native::component::held(db, rel)).flatten()
                                .or_else(|| {
                                    // Only one a native stratum of this run made (`Outcome::native`) or kept quiet
                                    // (`Outcome::unchanged`): any other the engine holds may be a copy left by an
                                    // earlier run (a stratum that ran in SQL this time).
                                    (ran_native.contains(rel.as_str()) || unchanged_rels.contains(rel.as_str()))
                                        .then(|| crate::code_rule_dsl::logic::native::component::held(db, rel))
                                        .flatten()
                                        .filter(|h| h.k == width)
                                });
                            if std::env::var_os("RERAIL_SHAPE_TRACE").is_some() && held.as_ref().is_some_and(|h| h.view_kind().is_some() || h.viewed) {
                                eprintln!("RERAIL_SHAPE_TRACE {rel}: held as a view (kept by the run {}, a native stratum's {})", got.kept.contains(rel.as_str()), ran_native.contains(rel.as_str()));
                            }
                            let held = match held {
                                Some(h) => h,
                                None => {
                                    let types = retain::types_of(&placed, &part.domains, rel);
                                    crate::code_rule_dsl::logic::native::component::InRel::flat(&held_rows(db, &got, rel, width)?, types)
                                }
                            };
                            Ok((rel.clone(), width, held))
                        })
                        .collect::<Result<Vec<_>>>()?;
                    // A warm run's deltas are empty (`RERAIL_WARM`): each relation's rows gone or new, read from the
                    // outcome in memory, so the check changes nothing a run does.
                    if crate::code_rule_dsl::logic::profile::warm() {
                        for (rel, d) in &got.deltas {
                            let (gone, added) = d.counts(1);
                            if gone + added > 0 {
                                crate::code_rule_dsl::logic::profile::warm_fault("a non-empty delta", || format!("{rel}: {gone} gone, {added} added"));
                            }
                        }
                    }
                    // The asks recorded (`RERAIL_ASKS`): each reader's keys and rows used, beside its relation's rows made.
                    if preparation::asks::on() {
                        crate::code_rule_dsl::logic::profile::decision("asks of the exported relations (RERAIL_ASKS)", || {
                            let made_of = |rel: &str| export_rows.get(&format!("{rel}_at")).or_else(|| export_rows.get(rel)).map_or_else(|| "?".to_owned(), |n| n.to_string());
                            let tags: BTreeSet<&str> = got.outputs.keys().filter_map(|r| r.strip_prefix(preparation::asks::KEY).or_else(|| r.strip_prefix(preparation::asks::USED))).collect();
                            let count = |prefix: &str, tag: &str| got.outputs.get(&format!("{prefix}{tag}")).map_or_else(|| "-".to_owned(), |r| r.len().to_string());
                            tags.into_iter()
                                .map(|tag| {
                                    let rel = tag.split("__").nth(1).unwrap_or("");
                                    format!("{tag} made {} keys {} used {}", made_of(rel), count(preparation::asks::KEY, tag), count(preparation::asks::USED, tag))
                                })
                                .collect::<Vec<_>>()
                                .join(", ")
                        });
                    }
                    // Each keyed probe of a located export (`RERAIL_ASKS`), a row of `asks-probes.tsv` beside the profile:
                    // its keys asked, how many files answer each, a key-to-file index's keys and entries, and samples.
                    if preparation::asks::on()
                        && let Some(dir) = crate::code_rule_dsl::logic::profile::directory()
                    {
                        use std::io::Write as _;
                        let cell = |r: &output::Rows, i: usize, c: usize| match r.cell(i, c) {
                            output::Cell::Text(t) => t.to_owned(),
                            output::Cell::Int(n) => n.to_string(),
                        };
                        let mut lines = String::new();
                        // Every key found, with its files (`asks-keys.tsv`): the values a router is given.
                        let mut keys_out = String::new();
                        for (rel, files) in got.outputs.iter().filter(|(r, _)| r.starts_with(preparation::asks::FILES)) {
                            let tag = &rel[preparation::asks::FILES.len()..];
                            let parts: Vec<&str> = tag.split("__").collect();
                            let (export, reader, shape) = (parts.get(1).copied().unwrap_or(""), parts.get(2).copied().unwrap_or(""), parts.last().copied().unwrap_or(""));
                            let w = files.width();
                            let mut by_key: BTreeMap<Vec<String>, Vec<String>> = BTreeMap::new();
                            for i in 0..files.len() {
                                let k: Vec<String> = (0..w - 1).map(|c| cell(files, i, c)).collect();
                                by_key.entry(k).or_default().push(cell(files, i, w - 1));
                            }
                            for (k, f) in &by_key {
                                keys_out.push_str(&format!("{export}\t{reader}\t{shape}\t{}\t{}\n", k.join("\u{1f}").replace(['\t', '\n'], " "), f.join("\u{1f}")));
                            }
                            let asked = got.outputs.get(&format!("{}{tag}", preparation::asks::KEY)).map_or(0, |r| r.len());
                            let hist = |lo: usize, hi: usize| by_key.values().filter(|f| f.len() >= lo && f.len() <= hi).count();
                            let max = by_key.values().map(Vec::len).max().unwrap_or(0);
                            let plain = shape.trim_end_matches("_neg");
                            let index_keys = got.outputs.get(&format!("{}{export}__{plain}", preparation::asks::KEYS)).map_or(0, |r| r.len());
                            let index_pairs = got.outputs.get(&format!("{}{export}__{plain}", preparation::asks::PAIRS)).map_or(0, |r| r.len());
                            let mut samples: Vec<(&Vec<String>, &Vec<String>)> = by_key.iter().filter(|(_, f)| f.len() == 1).take(2).collect();
                            samples.extend(by_key.iter().filter(|(_, f)| f.len() > 1).max_by_key(|(_, f)| f.len()));
                            let samples: Vec<String> = samples
                                .into_iter()
                                .map(|(k, f)| {
                                    let shown: Vec<&str> = f.iter().take(3).map(String::as_str).collect();
                                    let more = if f.len() > 3 { format!(" +{}", f.len() - 3) } else { String::new() };
                                    format!("({}) -> {}{more}", k.join(", "), shown.join(" "))
                                })
                                .collect();
                            lines.push_str(&format!(
                                "{export}\t{reader}\t{shape}\t{asked}\t{}\t{}\t{}\t{}\t{}\t{max}\t{index_keys}\t{index_pairs}\t{}\n",
                                by_key.len(),
                                hist(1, 1),
                                hist(2, 4),
                                hist(5, 31),
                                hist(32, usize::MAX),
                                samples.join(" ; ").replace(['\t', '\n'], " ")
                            ));
                        }
                        if !lines.is_empty()
                            && let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("asks-probes.tsv"))
                        {
                            let _ = f.write_all(lines.as_bytes());
                        }
                        if !keys_out.is_empty()
                            && let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("asks-keys.tsv"))
                        {
                            let _ = f.write_all(keys_out.as_bytes());
                        }
                    }
                    let derived_outputs: BTreeMap<String, (Arc<output::Rows>, Vector<usize>)> = got.outputs.iter().map(|(rel, rows)| (rel.clone(), (Arc::clone(rows), got.nodes[rel].clone()))).collect();
                    let read_back: Vec<String> = cross_f.outputs().map(str::to_owned).collect();
                    let mut clean_outputs = cell.as_ref().map(|kept| cut.outputs(kept, &read_back)).unwrap_or_default();
                    // A clean output read back from the store has its rows, not its lines: decoded from the rows.
                    if let Some(kept) = cell.as_ref() {
                        let rows: Vec<(String, Arc<crate::code_rule_dsl::logic::native::component::InRel>)> = read_back
                            .iter()
                            .filter(|o| cut.clean.contains(*o) && !clean_outputs.iter().any(|(r, _, _)| r == *o))
                            .filter_map(|o| kept.kept(o).map(|(h, _)| (o.clone(), h)))
                            .collect();
                        if !rows.is_empty() {
                            let (decoded, nodes) = super::decode_kept(db, cross, rows)?;
                            clean_outputs.extend(decoded.into_iter().map(|(rel, r)| {
                                let n = nodes.get(&rel).cloned().unwrap_or_default();
                                (rel, r, n)
                            }));
                        }
                    }
                    native.extend(gather(got, &mut outputs, &mut node_columns, &outputs_of).into_iter().map(|k| format!("cross:{k}")));
                    for (rel, rows, nodes) in clean_outputs {
                        if outputs_of(&rel) {
                            outputs.entry(rel.clone()).or_default().push(rows);
                            node_columns.insert(rel, nodes);
                        }
                    }
                    // `RERAIL_CROSS_VERIFY`: derive the run's strata again (the cut's program, no maintenance) and name the
                    // first relations, in stratum order, whose maintained rows differ (spike O125).
                    if let Some(vstats) = verify_stats.filter(|_| maintained.maintained > 0) {
                        let plain = cut.program(cross)?;
                        // `O125_VERIFY_RULES=<rel>`: the rules for `rel` the verifier derives with, and the maintained ones.
                        if let Ok(r) = std::env::var("O125_VERIFY_RULES") {
                            for (name, v) in [("plain", &plain.version), ("maintained", &placed.v)] {
                                for x in std::iter::once(v).flat_map(|v| v.rules().filter(|x| v.rel_name(x.head().rel()) == r).map(|x| v.show_rule(x))) {
                                    eprintln!("O125_VERIFY_RULES {name} {x}");
                                }
                            }
                        }
                        let mut vkeep = wanted.clone();
                        let plain_placed = plain.placed()?;
                        let plain_f = plain_placed.fields()?;
                        vkeep.extend(derived.iter().filter(|rel| !plain_f.is_output(rel)).cloned());
                        let again = texts_run(&plain, db, vstats, vkeep, modes, &vocabulary)?;
                        let mut shown = 0;
                        let rows_of = |h: &Arc<crate::code_rule_dsl::logic::native::component::InRel>, width: usize| -> Vec<Vector<i64>> {
                            let s = h.source((0..width).map(|c| format!("c{c}")).collect());
                            (0..s.len()).map(|i| (0..width).map(|c| s.value(i, c)).collect()).collect()
                        };
                        let rows: Vec<(String, usize, Vec<Vector<i64>>)> = rows.iter().map(|(r, w, h)| (r.clone(), *w, rows_of(h, *w))).collect();
                        for (rel, width, kept_rows) in &rows {
                            let want: std::collections::HashSet<Vector<i64>> = held_rows(db, &again, rel, *width)?.into_iter().collect();
                            let have: std::collections::HashSet<Vector<i64>> = kept_rows.iter().cloned().collect();
                            if want != have && shown < 6 {
                                shown += 1;
                                eprintln!(
                                    "O125_VERIFY {rel}: {} extra, {} missing; e.g. extra {:?}, missing {:?}",
                                    have.difference(&want).count(),
                                    want.difference(&have).count(),
                                    have.difference(&want).next(),
                                    want.difference(&have).next()
                                );
                            }
                        }
                        if let Ok(v) = std::env::var("O125_TRACE") {
                            let vs: Vector<i64> = v.split(',').map(|x| x.parse::<i64>().unwrap()).collect();
                            let hit = |row: &Vector<i64>| vs.iter().all(|v| row.contains(v));
                            for (rel, width, kept_rows) in &rows {
                                let fresh = held_rows(db, &again, rel, *width)?;
                                let (a, b): (Vec<_>, Vec<_>) = (kept_rows.iter().filter(|r| hit(r)).collect(), fresh.iter().filter(|r| hit(r)).collect());
                                if !a.is_empty() || !b.is_empty() {
                                    eprintln!("O125_TRACE {rel}: maintained {:?} fresh {:?}", &a[..a.len().min(4)], &b[..b.len().min(4)]);
                                }
                            }
                            for (rel, src) in &cross_inputs {
                                let w = src.columns().len();
                                let now: Vec<Vector<i64>> = (0..src.len()).map(|i| (0..w).map(|c| src.value(i, c)).collect::<Vector<i64>>()).filter(|r| hit(r)).take(4).collect();
                                if !now.is_empty() {
                                    eprintln!("O125_TRACE input {rel}: now {now:?}");
                                }
                            }
                        }
                        eprintln!("O125_VERIFY done: {shown} relations differ (first 6)");
                    }
                    drop(s);
                    // The lazy statistics a plan made are kept as the eager ones are, as measured. One no plan read is
                    // left to next run, which binds this run's relation lazily in turn.
                    let s = span("keep the kept relations' statistics");
                    let (made, lazy_made) = kept_statistics(lazies, &mut measured_kept);
                    step(&format!("kept statistics: {made} of {lazy_made} lazy relations planned with"));
                    drop(s);
                    // The strata kept name the Git answers as this run left them: the last run's, and what it asked.
                    if let Some((key, answers)) = git_answers.take() {
                        let answers = answers.and_this_run(root);
                        digests.insert(retain::GIT.to_owned(), answers.digest());
                        let rows = reuse::encode_consulted(&answers.rows());
                        observe(|o| o.put_run_record(&key, &rows, &[]));
                    }
                    let s = span("retain");
                    let mut next = retain::after(cell.take(), ckey, digests.clone(), &cut, rows, &derived_outputs, &cross_inputs, measured_kept, input_docs, (run_docs_held.lock().expect("the run's documents").clone(), memo_whole), retain::budget(), false);
                    if let Some(was) = &was_kept {
                        // A cross part with nothing to run changed nothing it keeps (t33 K4): no input, no derived
                        // relation; with every statistic it measured kept already, nothing is put, nor looked at.
                        let written = if quiet {
                            0
                        } else {
                            next.write_kept(store, was, &cross_placed, &cross.domains, &split.locations, &cross_sccs, &cut, &cross_inputs, &digests, &unchanged_rels, &run_deltas, handed.into_iter().chain(put_early.take()).collect(), inputs_done, &digest_only)?
                        };
                        // The base relations' documents, as this run read them (decision 0458): the next run's change, by
                        // which it takes a kept input's rows of an unchanged document as they were (`same_docs`). Kept for
                        // every kept part, whether or not it reads a base relation: a part whose inputs are the per-file
                        // part's exports alone (a stage's, decision 0709; one keyed the 0677 way) finds their deltas by the
                        // documents changed, and without the table its next run hashed every kept input whole.
                        {
                            let mut table: Vec<retain::BaseDocument> = run_docs_held.lock().expect("the run's documents").iter().map(|(p, (c, k))| (p.clone(), *k, *c)).collect();
                            table.sort_by(|a, b| a.0.cmp(&b.0));
                            let plan = plan_now;
                            // Written with the digests it is the documents of: when one changed (or none was kept). With
                            // no digest-only input, when the table kept under this plan names other documents.
                            let unchanged = if digest_only.is_empty() {
                                let kept = was.bound().and_then(|b| retain::base_documents_in(store, b, binds).ok().flatten());
                                kept.is_some_and(|t| {
                                    t.plan == Some(plan)
                                        && t.docs.len() == table.len()
                                        && t.docs.iter().zip(&table).all(|(((p, k, c), _), (q, l, d))| p == q && keptstats::same((*c, *k), (*d, *l)))
                                })
                            } else {
                                digest_only.keys().all(|r| was.input_digest(r).is_some() && was.input_digest(r) == digests.get(r).copied())
                                    // And when the table read was of another memo plan, or none was read.
                                    && base_table_plan.get() == Some(Some(plan))
                            };
                            // Its documents' tapes in the run's grammar, whose places the writer keeps with them (decision
                            // 0494 step 4 part 2), as the compare reads them (`tape_frames_for`'s key).
                            let tape = crate::code_rule_dsl::language::dialect_by_label(label)
                                .and_then(crate::code_rule_dsl::language::tape_tag)
                                .filter(|_| tapes.is_some())
                                .map(|tag| [i64::from(tag), crate::code_rule_dsl::build_ids::grammar_version(), i64::from(crate::code_rule_dsl::tape::formats::stored_version())]);
                            if !unchanged && !retain::put_base_documents(store, was, binds, plan, &table, corpus_digest, tape) {
                                crate::code_rule_dsl::logic::profile::decision("the base relations' documents (decision 0458)", || "not kept: a content held in memory alone, or a path with no atom; the next run reads its base relations' readers again".into());
                            }
                        }
                        // Their statistics, as this run counted or patched them.
                        if let Some(binds) = base_binds {
                            for (rel, digest, stats) in &base_stats_out {
                                retain::put_base_stats(store, was, binds, rel, *digest, stats);
                            }
                        }
                        // The corpus batch's documents' views' counts (decision 0494), when one was not kept: a cold
                        // run's, or an edit's changed documents'. Kept only when the batch was not lazy, an edit's were
                        // never kept, and every later run made its changed documents again to count them (Q332).
                        if let (Some(binds), Some(batch)) = (base_binds, corpus_batch.as_ref().filter(|b| !b.counts_given())) {
                            let now = run_docs_held.lock().expect("the run's documents");
                            retain::put_base_counts(store, was, binds, &batch.kept_counts(), &|path| now.get(path).map(|(c, _)| *c), corpus_digest);
                        }
                        crate::code_rule_dsl::logic::profile::decision("the kept part, to the frames (t33 K4)", || format!("{written} rows of what changed queued to the store"));
                    }
                    drop(s);
                    // Named as the run's per-file memo use is (its phase, else the program): a scan's runs each have
                    // their own cross part.
                    crate::code_rule_dsl::logic::profile::decision("cross-file part kept (decision 0077)", || {
                        format!(
                            "{}: {} of {} strata run ({} maintained from deltas, {} of them recursive; {} derived again); inputs changed: {}; {} relations kept for the next run, {:.1} MB",
                            run_label(given),
                            cut.strata.0,
                            cut.strata.1,
                            maintained.maintained,
                            maintained.recursive,
                            maintained.derived_again,
                            if cut.changed.is_empty() { "none".to_owned() } else { cut.changed.iter().take(8).cloned().collect::<Vec<_>>().join(", ") },
                            next.relations(),
                            next.bytes() as f64 / 1e6
                        )
                    });
                    if std::env::var_os("RERAIL_COPIES").is_some() {
                        for (copy, rows, guests, shared, original) in next.copies() {
                            eprintln!("COPY {copy}: {rows} rows, {guests} with a guest's value, {shared} also in the original ({original} rows)");
                        }
                    }
                    if std::env::var_os("RERAIL_KEPT_BYTES").is_some() {
                        // Decision 0364's required shape, so far in this run (`maintain::shape`).
                        eprintln!("SHAPE {:?}", maintain::shape::now());
                        for (kind, rows, values, levels, index) in next.held() {
                            eprintln!("KEPT {kind}: {rows} rows, values {:.2} MB, levels {:.2} MB, sets and indexes {:.2} MB", values as f64 / 1e6, levels as f64 / 1e6, index as f64 / 1e6);
                        }
                        if crate::code_rule_dsl::logic::native::component::probed::on() {
                            eprintln!("{}", next.index_report(&crate::code_rule_dsl::logic::native::component::probed::take()));
                        }
                    }
                    // `RERAIL_SPIKE_PRESORTED`: the run's sorts, and the rows of them already in order (decision 0187).
                    if std::env::var_os("RERAIL_SPIKE_PRESORTED").is_some() {
                        eprintln!("presorted: {}", crate::code_rule_dsl::logic::native::setfix::runs::presorted::report());
                    }
                    // A session's run reports its strata here; a new process's, as `cross_kept` (above, or here when kept
                    // in the frames).
                    if kept_cells.is_some() && !in_session {
                        cross_kept = Some(cut.strata);
                    } else if kept_part.is_none() {
                        cross_strata = Some(cut.strata);
                    }
                    cross_maintained = maintained.maintained;
                    cross_recursive = maintained.recursive;
                    cross_derived_again = maintained.derived_again;
                    cross_quiet = run_quiet;
                    cross_skipped = run_skipped;
                    cross_unseen = run_unseen;
                    cross_changed = cut.changed.clone();
                    cross_again = maintained.again.iter().fold(BTreeMap::new(), |mut m, (_, why)| {
                        *m.entry(*why).or_insert(0) += 1;
                        m
                    });
                    // Every program's kept part shares the one budget: past it, only this program's is kept.
                    if next.bytes() + cells.values().map(retain::Retained::bytes).sum::<usize>() > retain::budget() {
                        cells.clear();
                    }
                    if let Some(p) = kept_frames.take() {
                        kept_strata::keep(store, p, &next);
                    }
                    // Written: what is past the budget is not held for this process's next run. A part whose relations
                    // were handed off is not held at all: the next run reads it from the frames, as a new process does.
                    next.let_go_past();
                    if !handed_any {
                        cells.insert(binds, next);
                    }
                    // The corpus batch, for the session's next run to renew (decision 0616).
                    if let (Some(b), Some(batch)) = (session_binds, corpus_batch.as_ref()) {
                        // Its run over: its 16z caches are this run's working memory, not held to the next.
                        batch.let_go_of_caches();
                        held.put_batch(b, Arc::clone(batch));
                    }
                }
                None => {
                    let exported: BTreeSet<&String> = split.exports.iter().collect();
                    // Without a session, the strata are kept in the tape cache from run to run (decision 0077 §4).
                    let typed_by = cross.placed()?;
                    let mut kept_strata = (durable.is_some() && one_fixpoint).then(|| kept_strata::Kept::new(store, kept_strata::space(root), &cross_inputs, cross_inputs.iter().map(|(r, _)| (r.clone(), retain::types_of(&typed_by, &cross.domains, r))).collect()).typed(&typed_by, &cross.domains));
                    let loaded = kept_strata.as_ref().map(|k| std::rc::Rc::clone(&k.loaded));
                    let mut load = |rels: &[String]| -> Result<()> {
                        let bound: Vec<String> = rels.iter().filter(|r| exported.contains(*r)).cloned().collect();
                        for rel in &bound {
                            let src = exports.borrow_mut().source(rel, pf.width(rel));
                            if let Some(loaded) = &loaded {
                                loaded.borrow_mut().insert(rel.clone(), Arc::clone(&src));
                            }
                            modules.bind(db, rel, src)?;
                        }
                        // An input opened over an export's binding before its load (bound empty above) read no rows:
                        // its rows are bound now, so it is opened again where its first reader reads it.
                        if !bound.is_empty() {
                            crate::code_rule_dsl::logic::native::component::forget_inputs_of(db, &bound);
                        }
                        Ok(())
                    };
                    // `node` and `doc` decode the findings once the run ends.
                    let mut unload = |rels: &[String]| -> Result<()> {
                        for rel in rels.iter().filter(|r| !matches!(r.as_str(), "node" | "doc")) {
                            if let Some(b) = modules.get(rel) {
                                b.clear();
                            }
                        }
                        Ok(())
                    };
                    let strata = kept_strata.as_mut().map(|k| k as &mut dyn super::KeptStrata);
                    let answer = part_calls.is_some().then_some(&mut answer_calls as super::Answer<'_>);
                    let answer_together = part_calls.is_some().then_some(&mut answer_calls_together as super::AnswerTogether<'_>);
                    let hooks = if one_fixpoint { super::Hooks { answer, answer_together, load: Some(&mut load), unload: Some(&mut unload), strata, texts: Some(Arc::clone(&vocabulary)), ..Default::default() } } else { super::Hooks { answer, answer_together, texts: Some(Arc::clone(&vocabulary)), ..Default::default() } };
                    let got = super::run_atoms_native_hooked(&cross, db, "main", cross_stats, wanted.clone(), modes, hooks)?;
                    cross_atoms_ahead(store);
                    if let Some(k) = kept_strata {
                        let written = k.written_rows;
                        cross_kept = k.strata;
                        k.finish();
                        crate::code_rule_dsl::logic::profile::decision("cross-file strata kept across runs (decision 0077 §4)", || format!("{written} rows of the relations whose rows changed written to the store"));
                    }
                    for (rel, width) in typing::HELD {
                        if wanted.contains(rel) && got.kept.contains(rel) {
                            typing_held.insert(rel.to_owned(), held_rows(db, &got, rel, width)?);
                        }
                    }
                    native.extend(gather(got, &mut outputs, &mut node_columns, &outputs_of).into_iter().map(|k| format!("cross:{k}")));
                }
            }
        }
    }
    phase("cross", statements.count());
    // What the cross-file part's calls did (the spike's counters, per run).
    if let Some(c) = &part_calls {
        crate::code_rule_dsl::logic::profile::decision("callable relations' calls, in the cross-file part", || format!("{}; {} files' rows held", c.borrow().counts.text(), call_held.borrow().documents()));
    }
    drop(waves.take());
    if let Some((relations, reading)) = publish_later {
        let _s = crate::code_rule_dsl::logic::profile::span(|| "record the run in the store".into());
        // What it only asked, recorded before the manifest that names its key.
        if let Some(log) = &readers {
            log.flush(store);
        }
        collecting = record_run(store, root, &run_sources, &memo_program, &program_plans.iter().chain(&nested_plans).chain(part_keys.lock().expect("the parts' keys").iter()).chain(kept_runs.lock().expect("the kept runs").iter()).copied().collect::<Vec<_>>(), Some(lane), policy, &relations, &late_sources, reading, !phases::in_phase() && !phase0::active() && options.get(constants::OWN).is_none())?;
    }
    // The cross part's writes are one wave: its kept strata's frames, retained rows, rounds and statistics.
    crate::content_store::write_back::end_wave(crate::content_store::write_back::Boundary::Cross);
    statements.enter("write");
    let writing = crate::code_rule_dsl::logic::profile::span(|| "write the outputs".into());
    let mut outputs_image: Option<Vec<u8>> = None;
    // Every output has its file, empty when nothing made a row: a run read whole from the memo hands no rows of a
    // file-local output no file made (`rr_embed_req`), which an evaluated run writes empty (O109).
    for rel in &head_outputs {
        if !outputs.contains_key(rel) && let Some(cols) = head.columns_of(rel) {
            outputs.insert(rel.clone(), Vec::new());
            node_columns.entry(rel.clone()).or_insert_with(|| cols.iter().enumerate().filter(|(_, (_, t))| t == "node").map(|(i, _)| i).collect());
        }
    }
    let mut rows = BTreeMap::new();
    // An output with no rows is written empty: a run whose files all came from the memo replays only the lines
    // there are.
    for rel in &head_outputs {
        outputs.entry(rel.clone()).or_default();
        node_columns.entry(rel.clone()).or_default();
    }
    // A stage's probes (decision 0709) are kept in the files' memo entries, not written out.
    outputs.retain(|rel, _| !phases::is_probe(rel));
    let templates: std::cell::OnceCell<HashMap<(String, String), String>> = std::cell::OnceCell::new();
    let literals: std::cell::OnceCell<RuleLiterals> = std::cell::OnceCell::new();
    // The tapes a message's node paths are read in (`path_hole`), each file's once.
    let tapes_read: TapesRead = Default::default();
    // A node column's values (none where a part holds the column as text: rows a phase handed of its texts).
    let node_values = |part: &output::Rows, c: usize| -> Vector<i64> {
        (0..part.len())
            .filter_map(|i| match part.cell(i, c) {
                output::Cell::Int(v) if v != output::NULL => Some(v),
                _ => None,
            })
            .collect()
    };
    // A node column's value that is no node: `unset` (-1) is written as it is, and a `@place` (`rr::lower`'s
    // `PLACE`, `-2 - (path << 32 | line)`) as `@place("path", line)`.
    let mut places: HashMap<i64, (String, i64)> = HashMap::new();
    for (rel, parts) in &outputs {
        for part in parts {
            for &c in node_columns[rel].iter().filter(|&&c| c < part.width()) {
                for v in node_values(part, c) {
                    if v < -1 && !places.contains_key(&v) {
                        let (p, line) = rerail_blocks::located::place_parts(v).expect("a place");
                        let path: String = db.query_row("SELECT sym_text(?1)", [p], |r| r.get(0))?;
                        places.insert(v, (path, line));
                    }
                }
            }
        }
    }
    // The outputs as one flat image (decision 0239), the file every reader reads (`output::lines`, `output::rows`).
    // The outputs this run made are an image in memory, from the runs' rows as they are. Over the session's stack,
    // only what changed is written: an overlay of each output's rows gone and added, an output whole where most of
    // it changed, nothing where none did. Otherwise, or at the stack's depth, a base of them all.
    {
        let flags = if own { output::flags::OWN } else { 0 };
        // A session's stack here, as its file holds it.
        let held: Option<session::Stack> = (in_session && !capturing).then(|| session::Stack::read(out)).flatten();
        let mut image = output::Builder::new(flags, false);
        let mut made: Vec<&str> = Vec::new();
        for (rel, parts) in &outputs {
            let node_columns = &node_columns[rel];
            // A row about a loaded document (its first node is one) is not the corpus's; a corpus row may name a
            // loaded document's node (a call's target in a stub).
            let filtered: Vec<Arc<output::Rows>>;
            let parts: &[Arc<output::Rows>] = match node_columns.first() {
                Some(&c) if !loaded_keys.is_empty() => {
                    let loaded = |v: i64| v >= 0 && loaded_keys.contains(&rerail_blocks::located::Located::key_wide(v));
                    filtered = parts
                        .iter()
                        .map(|p| {
                            if c >= p.width() || p.types()[c] == output::col::TEXT {
                                return Arc::clone(p);
                            }
                            let mut kept = (**p).clone();
                            kept.retain(|_, row| !loaded(row[c]));
                            Arc::new(kept)
                        })
                        .collect();
                    &filtered
                }
                _ => parts,
            };
            // A finding's message from its template and its holes' values (decision 0225 §3, `findings::HOLE`): the
            // rule leaves `message` empty and its holes last; the row is written with its message and without them.
            let messaged: Vec<Arc<output::Rows>>;
            let parts: &[Arc<output::Rows>] = if crate::code_rule_dsl::logic::rr::is_diagnostic(rel) {
                // The wording is the handed program's where one was handed (a reused combine's may be of an earlier wording).
                let templates = templates.get_or_init(|| message_templates(programs, &given.files, &given.read.map_or_else(|| head_settings.clone(), |read| ProgramFields::settings(&**read))));
                use crate::code_rule_dsl::logic::rr::lower::findings::{HOLE, PATH_HOLE, TEXT_HOLE};
                // Each hole's kind: `_text` for a node's text (`TEXT_HOLE`), a node path's suffix (`PATH_HOLE`), else none.
                let kinds: Vec<&str> = head
                    .columns_of(rel)
                    .map(|d| {
                        d.iter()
                            .filter(|(c, _)| c.starts_with(HOLE))
                            .map(|(c, _)| {
                                if c.starts_with(TEXT_HOLE) {
                                    "_text"
                                } else {
                                    match c.find(PATH_HOLE).map(|at| &c[at..]) {
                                        Some("_path_file") => "_path_file",
                                        Some("_path_line") => "_path_line",
                                        Some(_) => "_path",
                                        None => "",
                                    }
                                }
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let literals = literals.get_or_init(|| RuleLiterals::of(head));
                // A file's documents as the run makes them: its tree, or split into its programs (`hit_document`).
                // A file of another grammar is read for its programs (decision 0512): its text, its tree (a hidden
                // guest) and the tree's programs. A file of the run's grammar is its tree, its programs made of it.
                let make = |file: &str, source: String, guests: bool| -> Option<Vec<syntax::Document>> {
                    let key = run_docs_held.lock().expect("the run's documents").get(file).map_or(0, |(_, k)| *k);
                    let other = text_document(root, file, label);
                    let how = HitBuild { root, label, tapes: None, keep_tapes: false, unpackaged: false, split: (guests && other).then_some((&guest_keys, projection.shape, local_seen)) };
                    let mut docs = hit_document(&how, key, file, None, source, None).ok()?;
                    if guests && !other {
                        let programs = guests::Guests::new(label, projection.shape, Arc::clone(&guest_keys)).seeing(local_seen).programs(&docs).ok()?;
                        docs.extend(programs);
                    }
                    Some(docs)
                };
                let spelled = |shown: &str, kind: &str| path_hole(root, &tapes_read, &make, shown, kind);
                messaged = parts.iter().map(|p| Arc::new(compose_messages(p, &kinds, templates, &spelled, literals))).collect();
                &messaged
            } else {
                parts
            };
            // The documents and places its node columns name.
            for part in parts {
                for &c in node_columns.iter().filter(|&&c| c < part.width()) {
                    for v in node_values(part, c) {
                        if v < -1 {
                            if let Some((path, line)) = places.get(&v) {
                                image.place(v, path, *line);
                            }
                        } else if v >= 0 {
                            let d = rerail_blocks::located::Located::key_wide(v);
                            if paths.contains_key(&d) || first.contains_key(&d) {
                                image.doc(d, &output::Doc { path: paths.get(&d).cloned(), first: first.get(&d).copied() });
                            }
                        }
                    }
                }
            }
            let parts: Vec<&output::Rows> = parts.iter().map(|p| &**p).collect();
            image.put(rel, &parts, node_columns);
            made.push(rel);
        }
        let bytes = image.finish();
        let made_image = output::Image::one(&bytes).map_err(Error::Plan)?;
        let made_stack = std::slice::from_ref(&made_image);
        for rel in &made {
            rows.insert((*rel).to_owned(), made_image.rel(rel).expect("made").rows);
        }
        // Each made output's rows' hashes, per row and as a set (a session's runs that write a directory only).
        let hashed: BTreeMap<&str, (Vec<u128>, Vec<u128>)> = if held.is_some() {
            made.iter()
                .map(|&rel| {
                    let r = made_image.rel(rel).expect("made");
                    let each = r.each_hash();
                    let mut set = each.clone();
                    set.sort_unstable();
                    set.dedup();
                    (rel, (each, set))
                })
                .collect()
        } else {
            BTreeMap::new()
        };
        let total: usize = hashed.values().map(|(_, set)| set.len()).sum::<usize>();
        let (mut overlay, mut changed) = (output::Builder::new(flags, true), 0usize);
        let (mut whole, mut partly) = (0usize, 0usize);
        let over = held.as_ref().filter(|h| h.depth < output::MAX_DEPTH).filter(|h| h.deltas * 8 <= total.max(8)).map(|h| {
            for &rel in &made {
                let (each, set) = &hashed[rel];
                let r = made_image.rel(rel).expect("made");
                match h.rels.get(rel) {
                    Some(old) if **old == *set => {}
                    Some(old) => {
                        let gone: Vec<u128> = old.iter().copied().filter(|x| set.binary_search(x).is_err()).collect();
                        let added: Vector<usize> = (0..r.rows).filter(|&i| old.binary_search(&each[i]).is_err()).collect();
                        if (gone.len() + added.len()) * 2 >= set.len().max(1) {
                            overlay.take(rel, &output::find(made_stack, rel).expect("made"));
                            changed += set.len();
                            whole += 1;
                        } else {
                            overlay.added(rel, r, &added);
                            overlay.gone(rel, &gone);
                            changed += gone.len() + added.len();
                            partly += 1;
                        }
                    }
                    None => {
                        overlay.take(rel, &output::find(made_stack, rel).expect("made"));
                        changed += set.len();
                        whole += 1;
                    }
                }
            }
            h.clone()
        });
        let mut wrote = 0usize;
        let depth = match &over {
            _ if capturing => {
                captured.expect("the in-memory destination").extend_from_slice(&bytes);
                1
            }
            Some(h) if overlay.is_empty() => h.depth,
            Some(h) => {
                let image = overlay.finish();
                wrote = image.len();
                output::write(out, &image).map_err(|e| Error::Plan(e.to_string()))?;
                h.depth + 1
            }
            None => {
                output::write(out, &bytes).map_err(|e| Error::Plan(e.to_string()))?;
                1
            }
        };
        // The outermost run's outputs whole, moved to the frame it names (`reuse::record`): a nested run (a phase's),
        // and a run that names none, keeps none.
        let whole_bytes = bytes.len();
        if !nested && !capturing && !reuse::naming().is_empty() {
            outputs_image = Some(bytes);
        }
        if over.is_some() {
            crate::code_rule_dsl::logic::profile::decision("the outputs' overlay (0239 stage 4)", || {
                format!("{} of {} outputs unchanged, {whole} written whole, {partly} by their rows gone and added ({changed} rows); {wrote} bytes written, where the outputs whole are {}; depth {depth}", made.len() - whole - partly, made.len(), whole_bytes)
            });
        }
    }
    if head.declares("declared_ret") {
        // `type_of`'s rows, its parts as the runs handed them.
        let type_of: Option<&[Arc<output::Rows>]> = outputs.get("type_of").map(|v| v.as_slice());
        // A typing relation a stage made (decision 0709; `phases::stage` hands `typing::HELD`'s on as exports): read
        // from the stage's exports, which the run was handed, where the program's own part holds none of it.
        for (rel, width) in typing::HELD {
            if typing_held.contains_key(rel) {
                continue;
            }
            let suffix = format!("{}{rel}", crate::code_rule_dsl::logic::plan::phased::SEP);
            let staged: Vec<&Vec<front::Value>> = phased.iter().filter(|(name, _)| name.starts_with(crate::code_rule_dsl::logic::plan::phased::STAGE) && name.ends_with(&suffix)).flat_map(|(_, rows)| rows.iter()).filter(|row| row.len() == width).collect();
            if staged.is_empty() && !phased.keys().any(|name| name.starts_with(crate::code_rule_dsl::logic::plan::phased::STAGE) && name.ends_with(&suffix)) {
                continue;
            }
            let types: Vec<(String, String)> = (0..width).map(|c| (format!("c{c}"), "symbol".to_owned())).collect();
            let source = atoms_source(store, &types, staged.into_iter())?;
            typing_held.insert(rel.to_owned(), (0..source.len()).map(|i| (0..width).map(|c| source.value(i, c)).collect()).collect());
        }
        typing::outputs(typing, db, store, root, type_of, &typing_held, &declared, &mut typed)?;
        // A stage that holds the typing relations (`typing::HELD`: workload.rerail's `returns` and `functions`, below
        // its `gives_at`) reports their conflicts and summaries in its own run: the run's are its stages' too.
        for r in &phase_runs {
            let t = &r.report.typing;
            typed.summaries += t.summaries;
            for c in &t.conflicts {
                if !typed.conflicts.contains(c) {
                    typed.conflicts.push(c.clone());
                }
            }
        }
    }
    drop(writing);
    phase("write", statements.count());
    let rss = usage().2;
    phases.insert(1, ("parse (worker)", parse_cpu.0, parse_cpu.1, rss, 0));
    phases.insert(2, ("batch (worker)", batch_cpu.0, batch_cpu.1, rss, 0));
    let (tested, text_cpu) = *vocabulary.tested.lock().unwrap();
    drop(statements);
    // The run's atoms are written at its end (decision 0049 §4.3), behind the run as any write (decision 0102): every
    // queued write that names an atom appends the pending atoms before it commits, so this writes those no later
    // write did. The profile says how often they were.
    // None pending is nothing to write: no job (a warm run makes no atom, decision 0211).
    if store.atoms_handle().pending() {
        store.queue_atoms("the run's atoms");
    }
    let ((segments, atoms, bytes), pending) = store.atom_writes();
    crate::code_rule_dsl::logic::profile::decision("atoms", || {
        format!("{atoms} atoms appended to the store's blocks in {segments} commits ({:.1} MB of strings), {pending} pending at the end (decisions 0049, 0401)", bytes as f64 / 1e6)
    });
    if memoised {
        crate::code_rule_dsl::prof::count("corpus.file_memo_misses", docs.len().saturating_sub(memo_hits));
        crate::code_rule_dsl::logic::profile::decision("per-file memo use", || format!("{}: {memo_hits} of {} files read from the memo; {memo_unattributed} chunks' rows not memoised (a row naming no document of its chunk){}", run_label(given), docs.len(), if memo_why.is_empty() { String::new() } else { format!(": {}", memo_why.iter().take(12).cloned().collect::<Vec<_>>().join("; ")) }));
    }
    if let Some(collecting) = collecting {
        let collection = crate::code_rule_dsl::logic::profile::Activity::default();
        collection.set("collecting the store (decision 0053)");
        let collected = crate::code_rule_dsl::logic::profile::wait("the store's collection", &collection, || collecting.join()).map_err(|_| Error::Plan("store collection panicked".to_owned()))?;
        if let Some((passes, outcome)) = collected {
            crate::code_rule_dsl::logic::profile::decision("store collection (decision 0053)", || match outcome {
                Ok(summary) => format!("{passes} passes in the background: {summary}"),
                Err(e) => format!("{passes} passes, then stopped: {e}"),
            });
        }
    }
    // The run ends with its writes in the store: what the writer did beside the run, and the first write that failed
    // (decision 0102). A phase's run (phase 1's, inside the run), and any run nested in another, leaves its writes queued: the store's one writer
    // writes them behind the outer run, whose end waits for them and reports the first that failed (decision 0240).
    // Nothing the outer run reads waits for them: a queued write is read from memory until it is written.
    if durable.is_some() {
        let waited = crate::code_rule_dsl::logic::profile::span(|| "the store's writer, the run's last writes".into());
        // The run's atoms still pending, appended by the writer with its last writes: none pending, no job (a warm
        // run makes no atom, decision 0211). Forked, none is wanted (`flush_wanted`).
        if store.atoms_handle().flush_wanted() {
            store.queue_atoms_flush();
        }
        let drain = std::time::Instant::now();
        if !phases::in_phase() && !nested {
            frame::wait_pending();
        }
        let outcome = if phases::in_phase() || nested { Ok(()) } else { store.written() };
        if std::env::var_os("RERAIL_WRITES").is_some() {
            eprintln!("RERAIL_WRITES drain {:.3} s ({})", drain.elapsed().as_secs_f64(), phases::current().unwrap_or_else(|| "main".to_owned()));
        }
        drop(waited);
        let w = store.written_so_far();
        let (by_what, peak, held) = store.written_by_what();
        let dropped = store.dropped();
        crate::code_rule_dsl::logic::profile::decision("write-back by what (decision 0102)", || {
            // Held: what a job keeps queued until written (the queue's cap); encoded: the frames it made.
            let rows: Vec<String> = by_what.iter().map(|(what, jobs, bytes, cpu, encoded)| format!("{what}: {jobs} jobs, {:.1} MB held, {:.1} MB encoded, {cpu:.3} s", *bytes as f64 / 1048576.0, *encoded as f64 / 1048576.0)).collect();
            format!(
                "queue peak {:.1} MB; back-pressure held producers {} times, {:.3} s; cache writes dropped for a full queue {} ({:.1} MB: the next run parses them again); {}",
                peak as f64 / 1048576.0, held.0, held.1, dropped.0, dropped.1 as f64 / 1048576.0, rows.join("; ")
            )
        });
        let encoded: usize = by_what.iter().map(|r| r.4).sum();
        crate::code_rule_dsl::logic::profile::decision("write-back (decision 0102)", || format!("{} writes queued behind the run in {} transactions, {:.1} MB held, {:.1} MB of frames encoded, {:.3} s of the writer's CPU", w.jobs, w.batches, w.bytes as f64 / 1048576.0, encoded as f64 / 1048576.0, w.cpu));
        // By kind, over the process so far.
        let kinds = crate::content_store::write_back::written_by_kind();
        let text = || kinds.iter().map(|(k, n, b, c, e)| format!("{k}: {n} jobs, {:.1} MB held, {:.1} MB encoded, {c:.3} s", *b as f64 / 1048576.0, *e as f64 / 1048576.0)).collect::<Vec<_>>().join("; ");
        crate::code_rule_dsl::logic::profile::decision("write-back by kind, this process so far (decision 0102)", text);
        if std::env::var_os("RERAIL_WRITES").is_some() {
            eprintln!("RERAIL_WRITES queue peak {:.1} MB, producers held {} times ({:.3} s); {}", peak as f64 / 1048576.0, held.0, held.1, text());
        }
        if let Err(error) = outcome {
            let warning = error.to_string();
            let owner = ThreadStore::owner(root);
            if !owner.is_some_and(|owner| owner.warn(warning.clone())) {
                return Err(Error::Plan(warning));
            }
        }
    }
    store.atoms_handle().run_over();
    crate::code_rule_dsl::logic::profile::decision("chunks", || format!("{chunks} chunks of about {chunk_nodes} nodes; the next chunk is parsed and batched on a worker while this one runs"));
    process_phases.push(("finalize", process_cpu() - process_last));
    crate::code_rule_dsl::logic::profile::decision("run process CPU by phase", || {
        let mut totals: BTreeMap<&str, f64> = BTreeMap::new();
        for &(name, cpu) in &process_phases { *totals.entry(name).or_default() += cpu; }
        serde_json::json!({"root":root,"phases":totals}).to_string()
    });
    // `RERAIL_PROFILE_EACH` (a measurement aid): each run's report in a directory of its own (`run-NN`, in the order
    // the runs end), where a command of several runs (`run-policies`) kept only its last run's.
    let each_run = |d: std::path::PathBuf| -> std::path::PathBuf {
        if std::env::var_os("RERAIL_PROFILE_EACH").is_none() {
            return d;
        }
        let n = std::fs::read_dir(&d).map_or(0, |r| r.filter_map(|e| e.ok()).filter(|e| e.file_name().to_string_lossy().starts_with("run-")).count());
        d.join(format!("run-{n:02}"))
    };
    if profiling && let Some(dir) = crate::code_rule_dsl::logic::profile::directory().map(|d| if phase0::active() { d.join("phase-0") } else { d }).map(each_run) {
        let mut header = format!(
            "Profile of a corpus run: {} files, {nodes} nodes, {chunks} chunks; text tests {} relations, {tested} strings, {text_cpu:.3} s CPU\n\n== Phases (CPU = user + system; worker phases run beside the main thread)\n",
            docs.len(),
            vocabulary.tests.len()
        );
        for (name, user, sys, rss, n) in &phases {
            header.push_str(&format!("{:>9.2} s  {name:<16} rss {rss:.0} MB  {n} statements\n", user + sys));
        }
        header.push_str(&crate::code_rule_dsl::logic::profile::run_thread_report(&phase_clock));
        let lines: usize = programs.iter().map(|p| p.lines().filter(|l| !l.trim().is_empty()).count()).sum();
        header.push_str(&format!("\nProgram: {} lines in {} programs; rules are numbered as in the `rule #k` notes at the end.\n", lines, programs.len()));
        crate::code_rule_dsl::logic::profile::report::write(&dir, &header).map_err(|e| Error::Plan(format!("profile: {e}")))?;
    }
    // The index, when `@git_tracked` read it: it moves between runs (`strings::git`).
    if t.is_none() {
        let _s = crate::code_rule_dsl::logic::profile::span(|| "the Git index consulted".into());
        consulted.extend(crate::code_rule_dsl::logic::strings::git::consulted(root));
    }
    crate::code_rule_dsl::logic::profile::decision("files' tapes found and parsed in the waves (Q22)", || format!("{} found, {} parsed", file_tapes.0.load(std::sync::atomic::Ordering::Relaxed), file_tapes.1.load(std::sync::atomic::Ordering::Relaxed)));
    if tracking.get() {
        crate::code_rule_dsl::logic::profile::untrack_run_thread();
    }
    if !nested && !phase0::active() {
        crate::code_rule_dsl::logic::profile::run_ends(crate::code_rule_dsl::logic::profile::snapshot());
    }
    // A stage's held relations a guest's rows reach (decision 0431 §8: a tape value admitted inside its fixpoint, in
    // this run or a hit's) are not held for the program (decision 0734): a guest takes the next base of its host's
    // unit (0724 §9), so a row may name a node the program's chunk has not made when it binds the stage's rows
    // (`quoted_annotations_are_read_as_their_code`: `ann_tree_rr_dk`'s entry named an annotation's node, of no document
    // of the chunk's). Decided by the rows (`guest_rows`, over every entry kept or replayed), not by whether the run
    // made a guest: every node relation of a stage that did was dropped (150 of the data layer's first stage's 184,
    // which its run computed whole for the program all the same), where `ann_word_at` alone holds a guest's rows.
    if let Some(sh) = &stage_shared {
        let guests: BTreeSet<&str> = guest_table.iter().filter(|g| g.found.load(std::sync::atomic::Ordering::Relaxed)).map(|g| g.name.as_str()).collect();
        sh.inner.lock().held.retain(|r, _| !guests.contains(r.as_str()));
    }
    let corpus_docs = {
        let (made, documents) = corpus_batch.as_ref().map_or((0, 0), |b| b.documents_made());
        let built = |a: &std::sync::atomic::AtomicUsize| a.load(std::sync::atomic::Ordering::Relaxed);
        CorpusDocs { from_tape: built(&hit_docs_built.0), parsed: built(&hit_docs_built.1), made, documents }
    };
    crate::code_rule_dsl::logic::profile::decision("the corpus batch's documents (Q332)", || format!("{corpus_docs:?}"));
    let report = Report { corpus_docs, parsed: core::parses(), phases, phase_instructions, phase_clock, files: docs.len(), nodes, native: native.len(), rows, chunks, typing: typed, text: (vocabulary.tests.len(), tested, text_cpu), phase_runs, memo: (memo_hits, memo_unattributed), memo_partial: partial_hits.load(std::sync::atomic::Ordering::Relaxed), memo_partial_rules: partial_rules.load(std::sync::atomic::Ordering::Relaxed), constants_measured, settings: (!settings_scopes.is_empty()).then(|| settings.all()), memo_kept, stats_kept: stats_kept.into_inner(), prepared: origin, cross_strata, cross_kept, cone_kept, guests_unseen: guests_unseen.load(std::sync::atomic::Ordering::Relaxed), guest_parses: guest_parses.parsed(), programs: (programs_counted.0.load(std::sync::atomic::Ordering::Relaxed), programs_counted.1.load(std::sync::atomic::Ordering::Relaxed)), values_admitted: values_admitted.load(std::sync::atomic::Ordering::Relaxed), file_tapes: (file_tapes.0.load(std::sync::atomic::Ordering::Relaxed), file_tapes.1.load(std::sync::atomic::Ordering::Relaxed)), cone_rounds, stage_shared: shared_taken.len(), cross_maintained: (cross_maintained, cross_recursive, cross_derived_again), cross_quiet, cross_skipped, cross_unseen, unfillable, language_asked, cross_handed, cross_unloaded, cross_changed, cross_again, consulted, cone_inputs, not_per_document, files_observed: Default::default(), run: None, frame: None, outputs_image, plans: std::iter::once(memo::plan_digest(&memo_program)).chain(program_plans.iter().copied()).chain(part_keys.into_inner().expect("the parts' keys")).chain(nested_plans).collect() };
    handed.succeeded();
    Ok(report)
}

/// What binding a session's kept relations and sources keeps for after its run: each kept relation bound with the
/// statistics it is planned with (decision 0094 §4, 0101 §4).
pub(in crate::code_rule_dsl) struct Binder<'k> {
    constants: HashMap<String, BTreeSet<(usize, i64)>>,
    cell: Option<&'k retain::Retained>,
    measured_kept: HashMap<(String, usize), retain::Measured>,
    lazy_kept: bool,
    lazies: Vec<(String, Arc<crate::code_rule_dsl::logic::native::component::InRel>, Arc<crate::code_rule_dsl::logic::plan::LazyStats<LazyKept>>)>,
}

/// The driver's side of a session's maintained run (decision 0117 step 3, `plan::Maintain`): the kept rows a
/// reached stratum reads, read and bound here with their statistics, and what each stratum's run left of its delta
/// (decision 0364: the maintain mode, or derived again).
struct Driver<'d, 'k> {
    /// `cross`'s version: what the run reads of it.
    cross_placed: &'d super::body::Placed,
    /// Whether the files the callables are asked into changed (`retain::CALLS`): their answers may have.
    calls_moved: bool,
    kept: &'k retain::Retained,
    /// Where the kept part's frames are read from, when it was read from them (a session's); none when the caller
    /// holds the whole kept part in memory, its clean reads bound before the run (`maintained::run`).
    store: Option<&'d ContentStore>,
    /// The clean relations the part reads that are still stored (`need` binds them).
    clean_reads: BTreeSet<String>,
    /// What the caller reads after the run.
    at_end: BTreeSet<String>,
    binder: &'d mut Binder<'k>,
    modules: &'d Modules,
    db: &'d rusqlite::Connection,
    /// Relations whose deltas are relations of the run: given, or made by their stratum's run.
    has_delta: BTreeSet<String>,
    /// Relations that changed with no delta: derived again, their old rows not kept.
    no_delta: BTreeSet<String>,
    /// The same, shared with the run's hand-off (Q74): a relation derived again is written whole, so it can be
    /// handed off once no later stratum reads it.
    derived_again: &'d std::cell::RefCell<BTreeSet<String>>,
    /// Relations of the strata maintained so far.
    maintains: BTreeSet<String>,
    seeds: Vec<String>,
    /// The changed inputs' rows gone and added (`driven_part`).
    given: maintain::Given,
    /// The static check of the whole program (decision 0364 §5), when the caller has it.
    proofs: Option<Arc<crate::code_rule_dsl::logic::plan::wellfounded::Proofs>>,
}

impl crate::code_rule_dsl::logic::plan::Maintain for Driver<'_, '_> {
    fn kept(&mut self, rel: &str) -> Option<Arc<crate::code_rule_dsl::logic::native::component::InRel>> {
        self.kept.kept(rel).map(|(h, _)| h)
    }

    fn keeps(&self, rel: &str) -> bool {
        self.kept.keeps(rel)
    }

    fn need(&mut self, rels: &[String], model: &mut crate::code_rule_dsl::logic::plan::Model) -> Result<()> {
        if let Some(store) = self.store
            && !self.kept.admit(store, self.cross_placed, rels)?
        {
            return Err(Error::Plan("the kept part's frames changed during the run".into()));
        }
        // A clean relation the part reads, bound as an input is, with its statistics.
        for rel in rels {
            if !self.clean_reads.remove(rel) {
                continue;
            }
            let Some((held, width)) = self.kept.kept(rel) else { continue };
            let source = held.source((0..width).map(|c| super::sql_col(rel, c)).collect());
            model.stats.lazy.0.remove(rel);
            bind_kept(self.binder, self.modules, self.db, &mut model.stats, rel.clone(), source, Some(held))?;
            if !model.stats.lazy.0.contains_key(rel) {
                let _ = super::input_stats(&mut model.stats, &mut model.ndv, self.cross_placed.fields()?.arity(rel), rel);
            }
        }
        Ok(())
    }

    fn at_end(&self, rel: &str) -> bool {
        self.at_end.contains(rel)
    }

    fn has_delta(&self, rel: &str) -> bool {
        self.has_delta.contains(rel)
    }

    fn no_delta(&mut self, rel: &str) {
        self.no_delta.insert(rel.to_owned());
        self.derived_again.borrow_mut().insert(rel.to_owned());
    }

    fn delta_made(&mut self, rel: &str) {
        self.has_delta.insert(rel.to_owned());
    }

    fn seeds(&mut self) -> Vec<String> {
        std::mem::take(&mut self.seeds)
    }

    fn given(&self, rel: &str) -> Option<[Arc<dyn crate::code_rule_dsl::facts::vtab::Source>; 2]> {
        self.given.get(rel).cloned()
    }

    fn old_input(&self, rel: &str) -> Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> {
        self.kept.old_source(rel, rel).filter(|(_, held)| held.is_none()).map(|(s, _)| s)
    }

    fn proofs(&self) -> Option<Arc<crate::code_rule_dsl::logic::plan::wellfounded::Proofs>> {
        self.proofs.clone()
    }
    fn answers_moved(&self, _rel: &str) -> bool {
        self.calls_moved
    }

    fn mode_ran(&mut self, scc: &super::super::front::Comp, recursive: bool) {
        self.has_delta.extend(scc.iter().map(str::to_owned));
        self.maintains.extend(scc.iter().map(str::to_owned));
        if recursive {
            maintain::by_levels_ran();
        }
    }
}

/// The statistics a run kept of the relations it bound, as the next run binds them (`retain::after`'s `measured`):
/// the lazy statistics a plan made, as measured. Returns how many of them were made, of how many. Shared by the
/// session's run and `maintained::run`.
#[allow(clippy::type_complexity)]
pub(in crate::code_rule_dsl) fn kept_statistics(
    lazies: Vec<(String, Arc<crate::code_rule_dsl::logic::native::component::InRel>, Arc<super::LazyStats<LazyKept>>)>,
    measured_kept: &mut HashMap<(String, usize), retain::Measured>,
) -> (usize, usize) {
    let lazy_made = lazies.len();
    let mut made = 0;
    for (rel, h, lazy) in lazies {
        if let Some(LazyKept::Measured(m, counts, tested)) = lazy.made().map(|m| &m.2) {
            made += 1;
            measured_kept.insert((rel, Arc::as_ptr(&h) as *const u8 as usize), (m.clone(), counts.clone(), tested.clone()));
        }
    }
    (made, lazy_made)
}

/// A driven maintained run's program (decision 0117 step 3): the cut's base program, each changed input's delta that
/// `answer` gives declared as its inputs `r__plus` and `r__minus` (bound from `sources`). The seeds are the inputs that
/// changed with a delta not empty, or with none; `given` those with one. Each stratum's form is made when the run
/// reaches it (`Driver::form`). Shared by the session's run and `maintained::run`.
pub(in crate::code_rule_dsl) fn driven_part(cut: &retain::Cut, cross: &lower::Lowered, answer: &mut dyn FnMut(&str) -> Option<(Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)>) -> Result<(maintain::Maintained, Vec<String>, BTreeSet<String>)> {
    let mut seeds: Vec<String> = Vec::new();
    let mut given_rels: BTreeSet<String> = BTreeSet::new();
    let part = cut.program(cross)?;
    // Each changed input's rows gone and added, handed to the maintain mode as its versions (0364 R1): not declared
    // as relations of the program, nor bound under names of their own.
    let mut given = maintain::Given::new();
    for rel in &cut.changed {
        let Some((plus, minus)) = answer(rel) else {
            seeds.push(rel.clone());
            continue;
        };
        if plus.len() + minus.len() > 0 {
            seeds.push(rel.clone());
        }
        given.insert(rel.clone(), [minus, plus]);
        given_rels.insert(rel.clone());
    }
    Ok((maintain::Maintained { program: part, given, maintained: 0, derived_again: 0, recursive: 0, again: Vec::new() }, seeds, given_rels))
}

/// The constants the rules test `rel` by.
fn tested_of<'c>(constants: &'c HashMap<String, BTreeSet<(usize, i64)>>, rel: &str) -> Option<&'c BTreeSet<(usize, i64)>> {
    constants.get(rel)
}

/// Binds `rel` (a kept relation, adopted when `held`, or a source) for a session's run, with its statistics in
/// `stats`.
fn bind_kept(b: &mut Binder, modules: &Modules, db: &rusqlite::Connection, stats: &mut super::Stats, rel: String, source: Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, held: Option<Arc<crate::code_rule_dsl::logic::native::component::InRel>>) -> Result<()> {
    maintain::shape::held(&rel);
    let _bind = crate::code_rule_dsl::logic::profile::span(|| format!("bind {}", if held.is_some() { "kept" } else { "source" }));
    // A kept relation's statistics, measured when it was first bound so, while it is kept as it is.
    let tested = tested_of(&b.constants, &rel).cloned().unwrap_or_default();
    // A derived relation kept is read in place, with its indexes (decision 0090 step 3).
    if let Some(held) = &held {
        crate::code_rule_dsl::logic::native::component::adopt(db, &rel, Arc::clone(held));
    }
    let measured_before = held.as_ref().and_then(|h| b.cell.and_then(|k| k.measured(&rel, h)).filter(|m| m.2 == tested));
    // The engine's reads of it (an index's estimate, `Derived::statistics`) take them too, not measured again.
    if let (Some(h), Some((measured, _, _))) = (&held, &measured_before) {
        h.give_measured(measured);
    }
    // Kept, and not measured before for these constants: its statistics are made when a stratum first plans with
    // it (decisions 0101 §4, 0123), as the eager path below would make them. Most strata a step reaches are quiet
    // or join an empty delta and never do.
    if b.lazy_kept
        && let Some(h) = &held
    {
        let (h2, source2, tested2, rel2) = (Arc::clone(h), Arc::clone(&source), tested.clone(), rel.clone());
        let wanted = tested_of(&b.constants, &rel).cloned();
        let lazy = crate::code_rule_dsl::logic::plan::LazyStats::new(move || {
            let as_cols = |m: &[(String, i64, i64, i64, i64)]| m.iter().map(|(c, rows, ndv, sq, sqd)| (c.clone(), [*rows, *ndv, *sq, *sqd])).collect::<Vec<_>>();
            // Kept by the engine as its rows came (`InRel::kept_stats`): read, not counted.
            if let Some(stats) = h2.kept_stats(source2.columns()) {
                let counts = kept_counts(&stats, &tested2, source2.as_ref());
                let measured = stats.statistics(&|_| true);
                return (as_cols(&measured), counts.clone(), LazyKept::Measured(measured, counts, tested2));
            }
            // Measured by an earlier run of the same relation: as it was.
            if let Some((measured, counts, tested)) = measured_before {
                return (as_cols(&measured), counts.clone(), LazyKept::Measured(measured, counts, tested));
            }
            let _m = crate::code_rule_dsl::logic::profile::span(|| format!("measure {rel2}"));
            let measured = syntax::statistics(source2.as_ref());
            h2.give_measured(&measured);
            let counts = constant_counts(wanted.as_ref(), source2.as_ref());
            (as_cols(&measured), counts.clone(), LazyKept::Measured(measured, counts, tested2))
        });
        stats.lazily(&rel, h.rows(), lazy.clone());
        b.lazies.push((rel.clone(), Arc::clone(h), lazy));
        modules.bind(db, &rel, source)?;
        return Ok(());
    }
    let (measured, counts) = match measured_before {
        Some((measured, counts, _)) => (measured, counts),
        None => {
            let _m = crate::code_rule_dsl::logic::profile::span(|| format!("measure {rel}"));
            let measured = syntax::statistics(source.as_ref());
            if let Some(h) = &held {
                h.give_measured(&measured);
            }
            // The constants the rules test it by are counted too: a column measured without them reads as holding
            // none, so `kind(r, identifier)` was planned as one row and drove a delta rule.
            let counts = constant_counts(tested_of(&b.constants, &rel), source.as_ref());
            if let Some(h) = &held {
                b.measured_kept.insert((rel.clone(), Arc::as_ptr(h) as *const u8 as usize), (measured.clone(), counts.clone(), tested));
            }
            (measured, counts)
        }
    };
    stats.measured(&rel, measured.iter().map(|(c, rows, ndv, sq, sqd)| (c.clone(), [*rows, *ndv, *sq, *sqd])), counts);
    modules.bind(db, &rel, source)?;
    Ok(())
}

/// The rows of each constant `tested`, from the kept statistics' exact counts where its column has them (a column
/// of few values, as the ones rules test by constants are), else counted from `source` (`constant_counts`).
fn kept_counts(stats: &super::statkeep::RelStats, tested: &BTreeSet<(usize, i64)>, source: &dyn crate::code_rule_dsl::facts::vtab::Source) -> Vec<(String, i64, i64)> {
    let names = stats.columns();
    let mut exact: HashMap<usize, HashMap<i64, i64>> = HashMap::new();
    for &(c, _) in tested {
        if c < names.len() && !exact.contains_key(&c) {
            let Some(e) = stats.exact(c) else { return constant_counts(Some(tested), source) };
            exact.insert(c, e.collect());
        }
    }
    tested.iter().filter(|(c, _)| *c < names.len()).map(|&(c, v)| (names[c].clone(), v, exact[&c].get(&v).copied().unwrap_or(0))).collect()
}

fn constant_counts(tested: Option<&BTreeSet<(usize, i64)>>, source: &dyn crate::code_rule_dsl::facts::vtab::Source) -> Vec<(String, i64, i64)> {
    let mut wanted: BTreeMap<(usize, i64), i64> = tested.into_iter().flatten().map(|k| (*k, 0)).collect();
    if wanted.is_empty() {
        return Vec::new();
    }
    let names = source.columns();
    // A source whose rows do not change keeps its counts (a relation kept from an earlier run, `InRel`).
    let asked: Vec<(usize, i64)> = wanted.keys().copied().filter(|(c, _)| *c < names.len()).collect();
    if let Some(counts) = source.value_counts(&asked) {
        return asked.iter().zip(counts).map(|((c, v), n)| (names[*c].clone(), *v, n)).collect();
    }
    let by_column: BTreeSet<usize> = wanted.keys().map(|(c, _)| *c).filter(|c| *c < names.len()).collect();
    for c in by_column {
        let mut counts: HashMap<i64, i64> = HashMap::new();
        for row in 0..source.len() {
            *counts.entry(source.value(row, c)).or_default() += 1;
        }
        for ((_, v), n) in wanted.range_mut((c, i64::MIN)..=(c, i64::MAX)) {
            *n = counts.get(v).copied().unwrap_or(0);
        }
    }
    wanted.into_iter().filter(|((c, _), _)| *c < names.len()).map(|((c, v), n)| (names[c].clone(), v, n)).collect()
}

/// The relations a version's program derives, each with its declared width (`collect`'s), read from its fields.
fn derived_widths_in<'v>(f: &super::fields::Fields<'v>) -> BTreeMap<&'v str, usize> {
    f.v.rules().map(|r| f.v.rel_name(r.head().rel())).map(|rel| (rel, f.width(rel))).collect()
}

/// A relation of the cone where it lies, for the rest of the cross-file part to bind (decision 0353): what the
/// engine holds, read in place; only a SQL stratum's relation is in a table, read from it.
fn held_source(db: &Connection, got: &Outcome, rel: &str) -> Result<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> {
    if let Some(held) = crate::code_rule_dsl::logic::native::component::derived(db, rel) {
        return Ok(held);
    }
    if got.kept.contains(rel) {
        return Err(Error::Plan(format!("{rel} is not held")));
    }
    Ok(Arc::new(Rows::of(db, rel, &crate::code_rule_dsl::logic::sql::ident(rel))?))
}

/// A held relation's rows (`rows`, its location column `at`) put in their files' entries (`owners` of a row's
/// document), read where they lie: the location column counted first, so each file's rows are made once at their
/// size, then the rows read a batch at a time (a held relation's batches, `each_held_batch`; a source's rows
/// otherwise), each run of one document's rows appended to its files' rows, which then move into the entries. `Err`
/// names why a row cannot be attributed (a row naming no document, or another chunk's).
/// Whether a row of `rel` in `entry` is a guest's (decision 0431 §8): of another document than the entry's (`at`,
/// the relation's location: a value document's rows, put in each file that asked for it, `ann_word_at`), or naming in a
/// node column a node of one (`ann_tree`: a file's annotation read as its code). A guest's node takes the next base of
/// its host's unit (0724 §9), so a reader's chunk, which may not admit the value, may not have made it. `doc` is the
/// entry's document, whose nodes are `doc << 32 | index`.
fn guest_rows(entry: &memo::Entry, rel: &str, doc: i64, at: usize, nodes: &[usize]) -> bool {
    let Some((w, values)) = entry.rows.get(rel) else { return false };
    let w = *w;
    if w == 0 || nodes.is_empty() || at >= w {
        return false;
    }
    values.chunks(w).any(|row| {
        memo::document_of(row[at]) != doc || nodes.iter().any(|&c| rerail_blocks::located::is_located(row[c]) && rerail_blocks::located::Located(row[c]).key() as i64 != doc)
    })
}

fn held_into_entries<'o>(rel: &str, rows: &dyn crate::code_rule_dsl::facts::vtab::Source, at: usize, owners: &dyn Fn(i64) -> Owners<'o>, entries: &mut HashMap<i64, memo::Entry>) -> std::result::Result<(), String> {
    use rustc_hash::FxHashMap;
    let width = rows.columns().len();
    let n = rows.len();
    if width == 0 || n == 0 {
        return Ok(());
    }
    // Each document's files (`owners` depends on the document alone), and its rows.
    let mut of_doc: FxHashMap<i64, (Owners<'o>, usize)> = FxHashMap::default();
    for r in 0..n {
        let v = rows.value(r, at);
        let d = memo::document_of(v);
        match of_doc.get_mut(&d) {
            Some((_, k)) => *k += 1,
            None => {
                let of = owners(v);
                if of.is_empty() || !of.iter().all(|f| entries.contains_key(f)) {
                    return Err(format!("held {rel}: {}", if of.is_empty() { "a row naming no document" } else { "a row naming another chunk's document" }));
                }
                of_doc.insert(d, (of, 1));
            }
        }
    }
    let mut per_file: FxHashMap<i64, Vector<i64>> = FxHashMap::default();
    {
        let mut sizes: FxHashMap<i64, usize> = FxHashMap::default();
        for (of, k) in of_doc.values() {
            for f in of.iter() {
                *sizes.entry(*f).or_default() += k * width;
            }
        }
        for (f, size) in sizes {
            per_file.insert(f, Vector::with_capacity(size));
        }
    }
    let mut batch_into = |batch: &[i64]| {
        let m = batch.len() / width;
        let mut s = 0;
        while s < m {
            let d = memo::document_of(batch[s * width + at]);
            let mut e = s + 1;
            while e < m && memo::document_of(batch[e * width + at]) == d {
                e += 1;
            }
            for f in of_doc[&d].0.iter() {
                per_file.get_mut(f).expect("sized").extend_from_slice(&batch[s * width..e * width]);
            }
            s = e;
        }
    };
    if crate::code_rule_dsl::logic::native::component::each_held_batch(rows, width, &mut batch_into).is_none() {
        const BATCH: usize = 4096;
        let all: Vector<usize> = (0..width).collect();
        let mut scratch = vec![0i64; width * BATCH];
        for start in (0..n).step_by(BATCH) {
            let m = (n - start).min(BATCH);
            for r in 0..m {
                rows.row_at(start + r, &all, &mut scratch[r * width..(r + 1) * width]);
            }
            batch_into(&scratch[..m * width]);
        }
    }
    for (f, values) in per_file {
        let entry = entries.get_mut(&f).expect("checked");
        match entry.rows.get_mut(rel) {
            Some((_, had)) => had.extend_from_slice(&values),
            None => {
                entry.rows.insert(rel.to_owned(), (width, values));
            }
        }
    }
    Ok(())
}

/// Rows made once into a relation of `width` columns `c0`, `c1`, …: an answer's rows, or a view's the rounds made.
fn rows_source(width: usize, rows: &[Vector<i64>]) -> Arc<dyn crate::code_rule_dsl::facts::vtab::Source> {
    let names: Vec<String> = (0..width).map(|c| format!("c{c}")).collect();
    let columns = (0..width).map(|c| Some(rows.iter().map(|r| r[c]).collect())).collect();
    crate::code_rule_dsl::logic::native::component::columns_source(names, columns, rerail_blocks::order::Order::on(0, &[]))
}

fn held_rows(db: &Connection, got: &Outcome, rel: &str, width: usize) -> Result<Vec<Vector<i64>>> {
    use crate::code_rule_dsl::logic::native::component;
    // What the engine holds is read from it; only a SQL stratum's relation is in a table.
    let source: Arc<dyn crate::code_rule_dsl::facts::vtab::Source> = if let Some(held) = component::derived(db, rel) {
        held
    } else if got.kept.contains(rel) {
        return Err(Error::Plan(format!("{rel} is not held")));
    } else {
        Arc::new(Rows::of(db, rel, &crate::code_rule_dsl::logic::sql::ident(rel))?)
    };
    Ok((0..source.len()).map(|i| (0..width).map(|c| source.value(i, c)).collect()).collect())
}

#[allow(clippy::too_many_arguments)]
/// `run_atoms_native_over` with the run's text tests (`Hooks::texts`).
fn texts_run(lowered: &lower::Lowered, db: &Connection, given: super::Stats, kept: BTreeSet<String>, modes: &str, texts: &Arc<crate::code_rule_dsl::logic::strings::Vocabulary>) -> Result<Outcome> {
    super::run_atoms_native_hooked(lowered, db, "main", given, kept, modes, super::Hooks { texts: Some(Arc::clone(texts)), ..Default::default() })
}

/// The statements SQLite runs on a connection (`SQLITE_TRACE_STMT`: each statement's first step, those inside
/// `execute_batch` and those the native engine's SQL functions run on it included), counted until dropped.
///
/// `RDL_STMTS=<file>`: also each statement's cost at its end (`SQLITE_TRACE_PROFILE`): its time and SQLite's own
/// counters (VM steps, full-scan steps, sorts, automatic-index rows), summed by statement text and written to `<file>`
/// as tab-separated rows (phase, runs, ms, vm steps, full-scan steps, sorts, autoindex rows, text); another connection's
/// (`on_as`) to `<file><suffix>`.
pub(super) struct Statements {
    db: *mut rusqlite::ffi::sqlite3,
    suffix: &'static str,
    state: Box<StatementState>,
    /// The profile's span of the phase entered last (`logic::profile`).
    span: std::cell::RefCell<Option<crate::code_rule_dsl::logic::profile::Span>>,
}
#[derive(Default)]
struct StatementState {
    count: std::sync::atomic::AtomicUsize,
    phase: parking_lot::Mutex<&'static str>,
    costs: Option<parking_lot::Mutex<HashMap<(&'static str, String), [u64; 6]>>>,
}
impl Statements {
    pub(super) fn on(db: &Connection) -> Self {
        Self::on_as(db, "")
    }
    pub(super) fn on_as(db: &Connection, suffix: &'static str) -> Self {
        use rusqlite::ffi;
        unsafe extern "C" fn trace(event: u32, state: *mut std::ffi::c_void, p: *mut std::ffi::c_void, x: *mut std::ffi::c_void) -> std::ffi::c_int {
            // SAFETY: the state outlives the callback (removed on drop).
            let state = unsafe { &*state.cast::<StatementState>() };
            if event == ffi::SQLITE_TRACE_STMT {
                state.count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if crate::code_rule_dsl::logic::profile::strict() {
                    // SAFETY: for SQLITE_TRACE_STMT, P is the statement.
                    let text = unsafe { std::ffi::CStr::from_ptr(ffi::sqlite3_sql(p.cast::<ffi::sqlite3_stmt>())) }.to_string_lossy();
                    crate::code_rule_dsl::logic::profile::strict_statement("run", &text);
                }
                // The statement this thread now runs, for a dump of a run that has not ended (decision 0084).
                if crate::code_rule_dsl::logic::profile::on() {
                    // SAFETY: for SQLITE_TRACE_STMT, P is the statement.
                    let text = unsafe { std::ffi::CStr::from_ptr(ffi::sqlite3_sql(p.cast::<ffi::sqlite3_stmt>())) }.to_string_lossy().split_whitespace().collect::<Vec<_>>().join(" ");
                    crate::code_rule_dsl::logic::profile::statement(Some(text));
                }
                return 0;
            }
            let profiled = crate::code_rule_dsl::logic::profile::on();
            if profiled {
                crate::code_rule_dsl::logic::profile::statement(None);
            }
            if state.costs.is_none() && !profiled {
                return 0;
            }
            let stmt = p.cast::<ffi::sqlite3_stmt>();
            // SAFETY: for SQLITE_TRACE_PROFILE, P is the statement and X its time in nanoseconds.
            let (ns, text, vm, scan, sort, auto) = unsafe {
                let ns = *x.cast::<i64>() as u64;
                let text = std::ffi::CStr::from_ptr(ffi::sqlite3_sql(stmt)).to_string_lossy().split_whitespace().collect::<Vec<_>>().join(" ");
                let st = |op| ffi::sqlite3_stmt_status(stmt, op, 1) as u64;
                (ns, text, st(ffi::SQLITE_STMTSTATUS_VM_STEP), st(ffi::SQLITE_STMTSTATUS_FULLSCAN_STEP), st(ffi::SQLITE_STMTSTATUS_SORT), st(ffi::SQLITE_STMTSTATUS_AUTOINDEX))
            };
            if profiled {
                crate::code_rule_dsl::logic::profile::sql(text.clone(), ns, vm, scan, sort, auto);
                crate::code_rule_dsl::logic::profile::sql_in_wave("run", &text, ns);
            }
            let Some(costs) = &state.costs else { return 0 };
            let phase = *state.phase.lock();
            let mut costs = costs.lock();
            let c = costs.entry((phase, text)).or_default();
            for (a, b) in c.iter_mut().zip([1, ns, vm, scan, sort, auto]) {
                *a += b;
            }
            0
        }
        let state = Box::new(StatementState { costs: std::env::var_os("RDL_STMTS").map(|_| Default::default()), ..Default::default() });
        let profile = state.costs.is_some() || crate::code_rule_dsl::logic::profile::on();
        let mask = ffi::SQLITE_TRACE_STMT | if profile { ffi::SQLITE_TRACE_PROFILE } else { 0 };
        // SAFETY: the connection is live for the run; the state is boxed (a stable address) and outlives the callback.
        let db = unsafe { db.handle() };
        unsafe { ffi::sqlite3_trace_v2(db, mask, Some(trace), std::ptr::from_ref(&*state).cast_mut().cast()) };
        Statements { db, suffix, state, span: Default::default() }
    }
    pub(super) fn count(&self) -> usize {
        self.state.count.load(std::sync::atomic::Ordering::Relaxed)
    }
    /// The phase the statements from now on are charged to.
    fn enter(&self, phase: &'static str) {
        *self.state.phase.lock() = phase;
        // The last phase's span closes before this one opens (spans nest by a stack).
        drop(self.span.borrow_mut().take());
        *self.span.borrow_mut() = Some(crate::code_rule_dsl::logic::profile::span(|| phase.to_owned()));
    }
}
impl Drop for Statements {
    fn drop(&mut self) {
        drop(self.span.borrow_mut().take());
        // SAFETY: as in `on`; the connection is still open (dropped after this).
        unsafe { rusqlite::ffi::sqlite3_trace_v2(self.db, 0, None, std::ptr::null_mut()) };
        if let (Some(costs), Some(file)) = (&self.state.costs, std::env::var_os("RDL_STMTS")) {
            let mut all: Vec<((&str, String), [u64; 6])> = costs.lock().drain().collect();
            all.sort_by_key(|(_, c)| std::cmp::Reverse(c[1]));
            let text: String = all
                .iter()
                .map(|((phase, sql), [n, ns, vm, scan, sort, auto])| format!("{phase}\t{n}\t{:.3}\t{vm}\t{scan}\t{sort}\t{auto}\t{sql}\n", *ns as f64 / 1e6))
                .collect();
            let mut file = file;
            file.push(self.suffix);
            let _ = std::fs::write(file, text);
        }
    }
}

/// The cross-file pass's statistics of what the chunks wrote, as T's `stats.py` defines them, summed over the chunks
/// as each chunk's rows are written (from the rows in memory; no scan at the end). A document is in one chunk, so
/// per-document sums (`sqd`) add exactly, and node columns' values never cross documents, so their `ndv` and `sq`
/// add exactly too. A value column's values cross chunks: its `ndv` and `sq` are of each value's total, kept as
/// `ValTotals`: exact while it has `SMALL_NDV` values or fewer, else sketched (HyperLogLog and AMS, Q89). Its
/// tested values are always counted exactly: the planner reads a constant missing from `stat_val` as matching no
/// row (`const_freq`).
///
/// Everything lies in the run's blocks (`run_room`): the names once in a string table, and the totals under their
/// indexes. A relation forgotten (`forget`) starts a generation of its own: its entries of an earlier one stay where
/// they lie and are read as gone, so every relation forgotten in turn (an edit's exports, given whole) costs its own,
/// not a scan of every relation's.
struct Totals {
    /// The values the program tests, of any relation and column (`constants_tested_in`).
    tested: BlockHash<i64, ()>,
    /// The relations' and columns' names: the keys below are their indexes.
    names: BlockInterner,
    /// Per relation: its generation, the times it was forgotten (0 where it never was).
    gens: BlockHash<u32, u32>,
    /// Per relation: its rows.
    rels: BlockHash<u32, u64>,
    /// Per (relation, column) measured whole (a node column, or one `add` gave): [rows, ndv, sq, sqd, generation].
    cols: BlockHash<[u32; 2], [i64; 5]>,
    /// Per (relation, value column): its totals' index in `vals`.
    val_at: BlockHash<[u32; 2], u32>,
    vals: Vector<ValTotals>,
    /// Each value's rows (its column's index in `vals`, the value), while its column has few, and the column's value
    /// before it (`ValTotals::last`, a chain of the column's entries).
    few: BlockHash<[i64; 2], [i64; 2]>,
    /// The sketches of the columns with many values (`ValTotals::sketch`).
    sketches: Vector<super::sketch::Moments>,
    /// The tested values' rows (the column's index in `vals`, the value).
    tested_rows: BlockHash<[i64; 2], i64>,
    /// Constants' counts of columns whose statistics are given whole (`add`): (relation, column, value, count,
    /// generation).
    consts: Vector<[i64; 5]>,
}

/// A value column's totals over the chunks: a record in `Totals::vals`.
#[repr(C)]
#[derive(Clone, Copy)]
struct ValTotals {
    /// Its relation's and column's names (`Totals::names`).
    rel: u32,
    col: u32,
    /// The sum over documents of the square of each value's rows in it.
    sqd: i64,
    /// Its distinct values and the sum of their rows' squares, while it has few (`Totals::few`).
    few: i64,
    few_sq: i64,
    /// Whether its values outgrew `few` (a column starts with every value counted).
    many: u32,
    /// Its relation's generation when it was made (`Totals::gens`).
    born: u32,
    /// The value it gave `few` last: the head of its chain there (each entry names the column's value before it).
    last: i64,
    /// Its values' sketch (`Totals::sketches`), once it has many: made then, of `few`'s counts. A column of few values
    /// (most) has none, and a sketch is kilobytes (the export's totals held 7.6 MB of them at the M3's 300-file peak,
    /// one a value column from its first value).
    sketch: u64,
}
// SAFETY: `repr(C)`, integers only, no padding (two u32s, three i64s, two u32s, an i64, a u64).
rerail_blocks::pod_struct!(ValTotals { rel, col, sqd, few, few_sq, many, born, last, sketch });

impl Totals {
    /// Totals that count `tested`'s values exactly (`ValTotals`).
    fn new(tested: &rustc_hash::FxHashSet<i64>) -> Self {
        let room = crate::code_rule_dsl::facts::rows::run_room;
        Totals {
            tested: {
                let mut t = BlockHash::with_capacity(room(), tested.len());
                t.extend(tested.iter().map(|&v| (v, ())));
                t
            },
            names: BlockInterner::new(room()),
            gens: BlockHash::new(room()),
            rels: BlockHash::new(room()),
            cols: BlockHash::new(room()),
            val_at: BlockHash::new(room()),
            vals: Vector::new(),
            few: BlockHash::new(room()),
            sketches: Vector::new(),
            tested_rows: BlockHash::new(room()),
            consts: Vector::new(),
        }
    }
    fn name(&mut self, s: &str) -> u32 {
        self.names.intern(s) as u32
    }
    /// Relation `r`'s generation.
    fn born(&self, r: u32) -> u32 {
        self.gens.get(&r).copied().unwrap_or(0)
    }
    /// Whether a value column's totals are of its relation's generation now (not forgotten since).
    fn live(&self, t: &ValTotals) -> bool {
        t.born == self.born(t.rel)
    }
    /// A value column's (ndv, sq): exact while it has few values, else its sketch's.
    fn moments(&self, t: &ValTotals) -> (i64, i64) {
        if t.many == 0 {
            (t.few, t.few_sq)
        } else {
            let m = &self.sketches[t.sketch as usize];
            (m.ndv().round() as i64, m.sq().round() as i64)
        }
    }
    /// `rel`'s column `c`'s distinct values over the chunks, if it was measured (its sketch's estimate past its few).
    fn ndv(&self, rel: &str, c: usize) -> Option<i64> {
        let (r, col) = (self.names.find(rel)? as u32, self.names.find(&format!("c{c}"))? as u32);
        if let Some(&at) = self.val_at.get(&[r, col]) {
            let t = &self.vals[at as usize];
            return self.live(t).then(|| self.moments(t).0);
        }
        self.cols.get(&[r, col]).filter(|v| v[4] == i64::from(self.born(r))).map(|v| v[1])
    }
    /// `rel`'s rows measured, if it was.
    fn rows(&self, rel: &str) -> Option<usize> {
        self.names.find(rel).and_then(|r| self.rels.get(&(r as u32))).map(|&n| n as usize)
    }
    /// `rel`'s column `c`'s count of constant `v`, given with its statistics (`add`).
    fn constant(&mut self, rel: &str, c: usize, v: i64, n: i64) {
        let (r, col) = (self.name(rel), self.name(&format!("c{c}")));
        let g = self.born(r);
        self.consts.push([i64::from(r), i64::from(col), v, n, i64::from(g)]);
    }
    /// The value columns' totals, once applied: not read again.
    fn drop_values(&mut self) {
        self.val_at.clear();
        self.vals = Vector::new();
        self.few.clear();
        self.sketches = Vector::new();
        self.tested_rows.clear();
    }
    /// Drops the measurements of `rels` (to measure them again): each a generation of its own (`forget`), so none is a
    /// pass over the measures.
    fn forget_all(&mut self, rels: &std::collections::HashSet<&str>) {
        for rel in rels {
            self.forget(rel);
        }
    }
    /// Drops `rel`'s measurements (to measure it again): its rows, and its generation begun again, so its entries of
    /// the one before are read as gone where they lie.
    fn forget(&mut self, rel: &str) {
        let Some(r) = self.names.find(rel).map(|r| r as u32) else { return };
        self.rels.remove(&r);
        *self.gens.entry(r).or_default() += 1;
    }
    /// `from`'s measurements also under the name `to` (the same rows, measured once).
    fn alias(&mut self, from: &str, to: &str) {
        let Some(f) = self.names.find(from).map(|r| r as u32) else { return };
        let t = self.name(to);
        let (gf, gt) = (self.born(f), self.born(t));
        if let Some(&rows) = self.rels.get(&f) {
            self.rels.insert(t, rows);
        }
        let cols: Vector<u32> = self.cols.iter().filter(|(k, v)| k[0] == f && v[4] == i64::from(gf)).map(|(k, _)| k[1]).collect();
        for &c in cols.iter() {
            let mut v = *self.cols.get(&[f, c]).expect("listed");
            v[4] = i64::from(gt);
            self.cols.insert([t, c], v);
        }
        // Each of `from`'s value columns again, as `to`'s, with its values' rows.
        let moved: Vector<u32> = self.val_at.iter().filter(|(k, at)| k[0] == f && self.vals[*at as usize].born == gf).map(|(_, at)| at).collect();
        let base = self.vals.len() as i64;
        let renumber: BlockHash<i64, i64> = moved.iter().enumerate().map(|(i, &at)| (i64::from(at), base + i as i64)).collect();
        for &at in moved.iter() {
            let mut v = self.vals[at as usize];
            v.rel = t;
            v.born = gt;
            // Its sketch its own: the moved record goes on counting apart from the one it was moved from.
            if v.many != 0 {
                let m = self.sketches[v.sketch as usize];
                v.sketch = self.sketches.len() as u64;
                self.sketches.push(m);
            }
            self.val_at.insert([t, v.col], self.vals.len() as u32);
            self.vals.push(v);
        }
        // The moved columns' few (each entry's chain names values, so it holds under the new index) and tested values.
        let more: Vector<[i64; 4]> = self.few.iter().filter_map(|(k, [n, before])| renumber.get(&k[0]).map(|&to_at| [to_at, k[1], n, before])).collect();
        self.few.extend(more.iter().map(|&[at, v, n, before]| ([at, v], [n, before])));
        let more: Vector<[i64; 3]> = self.tested_rows.iter().filter_map(|(k, n)| renumber.get(&k[0]).map(|&to_at| [to_at, k[1], n])).collect();
        self.tested_rows.extend(more.iter().map(|&[at, v, n]| ([at, v], n)));
        let consts: Vector<[i64; 5]> = self.consts.iter().filter(|c| c[0] == i64::from(f) && c[4] == i64::from(gf)).map(|&[_, c, v, n, _]| [i64::from(t), c, v, n, i64::from(gt)]).collect();
        self.consts.extend_from_slice(&consts);
    }
    /// Column `[r, c]`'s whole measurement, of `r`'s generation now (zeros where it was of an earlier one).
    fn col_mut(&mut self, r: u32, c: u32) -> &mut [i64; 5] {
        let g = i64::from(self.born(r));
        let t = self.cols.entry([r, c]).or_default();
        if t[4] != g {
            *t = [0, 0, 0, 0, g];
        }
        t
    }
    fn add(&mut self, rel: &str, rows: usize, measured: &[(String, i64, i64, i64, i64)]) {
        let r = self.name(rel);
        *self.rels.entry(r).or_default() += rows as u64;
        for (col, rows, ndv, sq, sqd) in measured {
            let c = self.name(col);
            let t = self.col_mut(r, c);
            for (a, b) in t.iter_mut().zip([rows, ndv, sq, sqd]) {
                *a += *b;
            }
        }
    }
    /// A chunk's rows of `rel` (`inserted` of them new to `x`), with its columns' declared types.
    pub fn add_rows(&mut self, rel: &str, inserted: usize, rows: &dyn crate::code_rule_dsl::facts::vtab::Source, types: &[&str]) {
        self.held(rel, inserted);
        self.measure_rows(rel, rows, types);
    }
    /// `inserted` more rows of `rel`, measured elsewhere (a chunk's own totals, `absorb`).
    fn held(&mut self, rel: &str, inserted: usize) {
        let r = self.name(rel);
        *self.rels.entry(r).or_default() += inserted as u64;
    }
    /// Value column `[r, col]`'s totals' index in `vals`, of `r`'s generation now: made if it has none.
    fn val_of(&mut self, r: u32, col: u32) -> usize {
        let g = self.born(r);
        match self.val_at.get(&[r, col]) {
            Some(&at) if self.vals[at as usize].born == g => at as usize,
            _ => {
                self.val_at.insert([r, col], self.vals.len() as u32);
                self.vals.push(ValTotals { rel: r, col, sqd: 0, few: 0, few_sq: 0, many: 0, born: g, last: 0, sketch: 0 });
                self.vals.len() - 1
            }
        }
    }
    /// A chunk's rows of `rel` measured, their count left to the caller (`add_rows`, or `held` once the export is
    /// held): a chunk's job measures its exports on its worker into totals of its own (`absorb`).
    fn measure_rows(&mut self, rel: &str, rows: &dyn crate::code_rule_dsl::facts::vtab::Source, types: &[&str]) {
        let n = rows.len();
        // A row's document: its first node column's (`d << 32 | index`), or one document for a relation without one.
        let doc_col = types.iter().position(|t| *t == "node");
        let doc = |r: usize| doc_col.map_or(-1, |c| rerail_blocks::located::Located::key_wide(rows.value(r, c)));
        let r = self.name(rel);
        for (c, name) in rows.columns().iter().enumerate() {
            let col = self.name(name);
            if types.get(c) == Some(&"node") {
                let measured = column_moments(rows, c, &doc);
                let t = self.col_mut(r, col);
                for (a, b) in t.iter_mut().zip([n as i64, measured.0, measured.1, measured.2]) {
                    *a += b;
                }
                continue;
            }
            // Per value of this chunk: its rows, and the sum of squares of its rows per document.
            let at = self.val_of(r, col);
            let Totals { tested, vals, few, tested_rows, sketches, .. } = self;
            let t = &mut vals[at];
            value_runs(rows, c, &doc, |v, count, docs| {
                if tested.contains_key(&v) {
                    *tested_rows.entry([at as i64, v]).or_default() += count;
                }
                add_value(t, at, few, sketches, v, count);
                t.sqd += docs.iter().map(|k| k * k).sum::<i64>();
            });
        }
    }
    /// A chunk's own totals (`measure_rows` on its worker, `new_sharing`) in: each relation's measured columns, each
    /// value column's totals (its few values added as its rows would have been, or its sketch merged), and the
    /// tested values' rows. Rows are counted by the caller as each export is held (`held`). The chunk's totals never
    /// forget a relation: every entry of theirs is of its generation.
    fn absorb(&mut self, other: &Totals) {
        let name = |i: u32| other.names.get(i as usize).to_owned();
        for (k, [rows, ndv, sq, sqd, _]) in other.cols.iter() {
            let (r, c) = (self.name(&name(k[0])), self.name(&name(k[1])));
            let t = self.col_mut(r, c);
            for (a, b) in t.iter_mut().zip([rows, ndv, sq, sqd]) {
                *a += b;
            }
        }
        for (i, o) in other.vals.iter().enumerate() {
            let (r, c) = (self.name(&name(o.rel)), self.name(&name(o.col)));
            let at = self.val_of(r, c);
            let Totals { vals, few, sketches, .. } = self;
            let t = &mut vals[at];
            t.sqd += o.sqd;
            if o.many == 0 {
                // Their few values, by the column's chain there.
                let mut v = o.last;
                for _ in 0..o.few {
                    let [n, before] = other.few.get(&[i as i64, v]).copied().expect("the column's chain");
                    add_value(t, at, few, sketches, v, n);
                    v = before;
                }
            } else {
                if t.many == 0 {
                    sketch_few(t, at, few, sketches);
                }
                sketches[t.sketch as usize].merge(&other.sketches[o.sketch as usize]);
            }
        }
        for (k, n) in other.tested_rows.iter() {
            let o = &other.vals[k[0] as usize];
            let (r, c) = (self.name(&name(o.rel)), self.name(&name(o.col)));
            let at = self.val_of(r, c);
            *self.tested_rows.entry([at as i64, k[1]]).or_default() += n;
        }
        for &[r, c, v, n, _] in other.consts.iter() {
            let (r, c) = (self.name(&name(r as u32)), self.name(&name(c as u32)));
            let g = self.born(r);
            self.consts.push([i64::from(r), i64::from(c), v, n, i64::from(g)]);
        }
    }
    /// The totals as the planner's statistics (T's `stats.py` definitions), over `stats`. Per value, only what the
    /// planner reads (Q89): the values the program tests (`tested`), and every value of a column of `SMALL_NDV` or
    /// fewer (`small_values`). Every distinct value of every export column, kept, was 118 MB of a cold PostHog run's
    /// cross part that nothing read. Each entry is read once, those of a relation forgotten since passed over.
    fn apply(&self, stats: &mut super::Stats) {
        let name = |i: u32| self.names.get(i as usize).to_owned();
        let rows_of = |r: u32| self.rels.get(&r).map(|&n| n as i64);
        for (k, [_, ndv, sq, sqd, g]) in self.cols.iter() {
            if let Some(rows) = rows_of(k[0]).filter(|_| g == i64::from(self.born(k[0]))) {
                stats.measured(&name(k[0]), [(name(k[1]), [rows, ndv.max(1), sq, sqd])], []);
            }
        }
        for t in self.vals.iter().filter(|t| self.live(t)) {
            let (ndv, sq) = self.moments(t);
            stats.measured(&name(t.rel), [(name(t.col), [rows_of(t.rel).unwrap_or(0), ndv.max(1), sq, t.sqd])], []);
        }
        // Each column's values: its few while it has them, else its tested ones.
        let mut value = |k: [i64; 2], n: i64, many: u32| {
            let t = &self.vals[k[0] as usize];
            if self.live(t) && t.many == many {
                stats.measured(&name(t.rel), [], [(name(t.col), k[1], n)]);
            }
        };
        for (k, [n, _]) in self.few.iter() {
            value(k, n, 0);
        }
        for (k, n) in self.tested_rows.iter() {
            value(k, n, 1);
        }
        for &[r, c, v, n, g] in self.consts.iter() {
            if g == i64::from(self.born(r as u32)) {
                stats.measured(&name(r as u32), [], [(name(c as u32), v, n)]);
            }
        }
    }
}

/// Value `v`'s `count` more rows into column `t`'s totals (`at` its index in `Totals::vals`): into its few while it
/// has them, else its sketch. Past `SMALL_NDV` few values its few's rows are no longer read (`apply` reads a column's
/// few while it has them): left where they lie, no scan of every column's, and its values sketched (`sketch_few`).
fn add_value(t: &mut ValTotals, at: usize, few: &mut BlockHash<[i64; 2], [i64; 2]>, sketches: &mut Vector<super::sketch::Moments>, v: i64, count: i64) {
    if t.many != 0 {
        sketches[t.sketch as usize].add(v, count);
        return;
    }
    let had = few.get(&[at as i64, v]).copied();
    let now = had.map_or(0, |[n, _]| n) + count;
    let before = match had {
        Some([_, before]) => before,
        None => std::mem::replace(&mut t.last, v),
    };
    few.insert([at as i64, v], [now, before]);
    t.few += i64::from(had.is_none());
    t.few_sq += now * now - had.map_or(0, |[n, _]| n * n);
    if t.few > super::SMALL_NDV {
        sketch_few(t, at, few, sketches);
    }
}

/// Column `t`'s values sketched, of their counts so far (the column's chain in `few`), as each would have been when
/// added: it has many from now on.
fn sketch_few(t: &mut ValTotals, at: usize, few: &BlockHash<[i64; 2], [i64; 2]>, sketches: &mut Vector<super::sketch::Moments>) {
    let mut m = super::sketch::Moments::default();
    let mut at_v = t.last;
    for _ in 0..t.few {
        let [n, before] = few.get(&[at as i64, at_v]).copied().expect("the column's chain");
        m.add(at_v, n);
        at_v = before;
    }
    t.sketch = sketches.len() as u64;
    sketches.push(m);
    t.many = 1;
}

/// A node column's (ndv, sq, sqd) in one chunk: its values never cross documents.
fn column_moments(rows: &dyn crate::code_rule_dsl::facts::vtab::Source, c: usize, doc: &dyn Fn(usize) -> i64) -> (i64, i64, i64) {
    let (mut ndv, mut sq, mut sqd) = (0, 0, 0);
    value_runs(rows, c, doc, |_, n, docs| {
        ndv += 1;
        sq += n * n;
        sqd += docs.iter().map(|k| k * k).sum::<i64>();
    });
    (ndv, sq, sqd)
}

/// Column `c`'s values in runs, by one sort of (value, document): `f(v, n, per_doc)` for each distinct value v, with
/// its row count and its row count in each document it occurs in. No hash map per cell; the pairs in an array in the
/// run's blocks, none on the heap (an export's totals sorted a heap vector of every row's: 7.6 MB of `local/export
/// to cross/totals` at the M3's 300-file peak).
fn value_runs(rows: &dyn crate::code_rule_dsl::facts::vtab::Source, c: usize, doc: &dyn Fn(usize) -> i64, mut f: impl FnMut(i64, i64, &[i64])) {
    let mut pairs: Vector<[i64; 2]> = (0..rows.len()).map(|r| [rows.value(r, c), doc(r)]).collect();
    pairs.sort_unstable();
    let mut per_doc: Vector<i64> = Vector::new();
    for value in pairs.chunk_by(|a, b| a[0] == b[0]) {
        per_doc.clear();
        for d in value.chunk_by(|a, b| a[1] == b[1]) {
            per_doc.push(d.len() as i64);
        }
        f(value[0][0], value.len() as i64, &per_doc);
    }
}

/// The chunks' statistics of the base relations the cross part reads (decision 0458), merged as each chunk is filed:
/// each relation's counts, and how many files they are of. Read for a relation only where they are of every file the
/// cross part's batch holds (a run with memo hits counts as before).
#[derive(Default)]
struct ChunkCounts {
    by: HashMap<String, (usize, Option<Pending>)>,
    /// A text test's rows (`strtest_<k>(s)`): the distinct strings of the batch that pass it, the union of the chunks'
    /// (an atom is the store's, the same in every chunk), not their sum. `None` past `UNION_MOST`.
    unions: HashMap<String, (usize, Option<rustc_hash::FxHashSet<i64>>)>,
}
/// One chunk's counts (`Evaluated::base_counts`).
struct ChunkCounted {
    /// The files counted.
    files: usize,
    /// Each relation's counts (`None`: not countable here).
    counts: Vec<(String, Option<Counted>)>,
    /// Each text test's distinct values.
    unions: Vec<(String, Vec<i64>)>,
}
/// A run of rows' owning files (`owners` in the export's attribution): the askers' list where it lies, or one file.
enum Owners<'a> {
    Of(&'a [i64]),
    One([i64; 1]),
}
impl std::ops::Deref for Owners<'_> {
    type Target = [i64];
    fn deref(&self) -> &[i64] {
        match self {
            Owners::Of(f) => f,
            Owners::One(f) => f,
        }
    }
}

/// A chunk's count of a relation: counted into statistics of its own, or its relation handed on where it lies.
enum Counted {
    Kept(super::statkeep::RelStats),
    Placed(Placed),
}
/// A relation counted where it lies (`Source::placed`): the run's count reads its columns' orders (`placed_stats`).
struct Placed {
    rel: std::sync::Arc<crate::code_rule_dsl::facts::vtab::Relation>,
    /// The columns counted (the cross part's), and where each lies in the relation.
    names: Vec<String>,
    from: Vec<usize>,
    /// The chunk's documents, and those of them it counts (`chunk_base_count`'s `mine` and `own`).
    mine: std::sync::Arc<rustc_hash::FxHashSet<i64>>,
    own: std::sync::Arc<rustc_hash::FxHashSet<i64>>,
}
/// A relation's chunks' counts so far: those counted, merged, and those handed on where they lie.
#[derive(Default)]
struct Pending {
    counted: Option<super::statkeep::RelStats>,
    placed: Vec<Placed>,
}
impl Pending {
    fn of(c: Counted) -> Self {
        let mut p = Pending::default();
        p.add(c);
        p
    }
    /// `false` where the counts do not add (other columns).
    fn add(&mut self, c: Counted) -> bool {
        match c {
            Counted::Kept(b) => match &mut self.counted {
                Some(a) => a.merge(&b),
                None => {
                    self.counted = Some(b);
                    true
                }
            },
            Counted::Placed(p) => {
                if self.placed.first().is_some_and(|q| q.names != p.names) {
                    return false;
                }
                self.placed.push(p);
                true
            }
        }
    }
    /// The relation's statistics over every chunk's: those placed read together, and the counted merged in.
    fn stats(&self) -> Option<super::statkeep::RelStats> {
        if self.placed.is_empty() {
            return self.counted.clone();
        }
        let mut s = placed_stats(&self.placed)?;
        match &self.counted {
            Some(c) => s.merge(c).then_some(s),
            None => Some(s),
        }
    }
}

/// The statistics of the relations the chunks handed on where they lie (`Placed`), over the documents each counts:
/// every column's values read in value order across them all (each one's index, merged), so a value two chunks hold
/// is one value, with every row's document (`RelStats::from_postings`). `None` where a relation holds a row of
/// another chunk's document (as `chunk_base_count`).
fn placed_stats(placed: &[Placed]) -> Option<super::statkeep::RelStats> {
    use crate::code_rule_dsl::facts::vtab::Source;
    use std::cmp::Reverse;
    let first = |p: &Placed, r: usize| Source::value(p.rel.as_ref(), r, 0);
    let mut rows = 0i64;
    for p in placed {
        for r in 0..p.rel.len() {
            let d = super::statkeep::document_of(first(p, r));
            if !p.mine.contains(&d) {
                return None;
            }
            rows += i64::from(p.own.contains(&d));
        }
    }
    let mut firsts: Vec<i64> = Vec::new();
    let mut s = super::statkeep::RelStats::from_postings(placed[0].names.clone(), rows, &mut |c, visit| {
        let mut its: Vec<_> = placed
            .iter()
            .map(|p| p.rel.in_value_order(p.from[c]).filter(move |&(_, r)| p.own.contains(&super::statkeep::document_of(first(p, r)))).peekable())
            .collect();
        let mut heap: std::collections::BinaryHeap<Reverse<(i64, usize)>> = its.iter_mut().enumerate().filter_map(|(i, it)| it.peek().map(|&(v, _)| Reverse((v, i)))).collect();
        while let Some(&Reverse((v, _))) = heap.peek() {
            firsts.clear();
            while let Some(&Reverse((w, i))) = heap.peek() {
                if w != v {
                    break;
                }
                heap.pop();
                while let Some(&(_, r)) = its[i].next_if(|&(x, _)| x == v).as_ref() {
                    firsts.push(first(&placed[i], r));
                }
                if let Some(&(x, _)) = its[i].peek() {
                    heap.push(Reverse((x, i)));
                }
            }
            visit(v, &firsts);
        }
        true
    })?;
    // Kept as a count's are (`RelStats::new`): no (document, value) sketch.
    for col in s.cols_mut() {
        col.pairs = None;
    }
    Some(s)
}

/// The most strings a text test's union holds before it is given up (counted off the batch instead).
const UNION_MOST: usize = 1 << 16;
impl ChunkCounts {
    fn add(&mut self, counts: Option<ChunkCounted>) {
        let Some(ChunkCounted { files, counts, unions }) = counts else { return };
        for (rel, values) in unions {
            let (n, have) = self.unions.entry(rel).or_insert_with(|| (0, Some(Default::default())));
            *n += files;
            if let Some(set) = have {
                set.extend(values);
                if set.len() > UNION_MOST {
                    *have = None;
                }
            }
        }
        for (rel, k) in counts {
            match self.by.entry(rel) {
                std::collections::hash_map::Entry::Vacant(e) => {
                    e.insert((files, k.map(Pending::of)));
                }
                std::collections::hash_map::Entry::Occupied(mut e) => {
                    let (n, have) = e.get_mut();
                    *n += files;
                    let merged = match (have.as_mut(), k) {
                        (Some(a), Some(b)) => a.add(b),
                        _ => false,
                    };
                    if !merged {
                        *have = None;
                    }
                }
            }
        }
    }
    /// Whether the chunks' counts are read (`RERAIL_CHUNK_COUNTS=off`, a measurement aid: counted off the corpus
    /// batch, as before).
    fn on() -> bool {
        !crate::code_rule_dsl::logic::profile::var("RERAIL_CHUNK_COUNTS").is_ok_and(|v| v == "off")
    }
    /// `rel`'s counts, where they are of all `files` files.
    fn of(&self, rel: &str, files: usize) -> Option<super::statkeep::RelStats> {
        if !Self::on() {
            return None;
        }
        // A text test's: its union counted as the batch counts its rows, one row a string.
        if let Some((n, Some(set))) = self.unions.get(rel)
            && *n == files
        {
            let mut flat: Vec<i64> = set.iter().copied().collect();
            flat.sort_unstable();
            let mut k = super::statkeep::RelStats::new(vec!["s".to_owned()]);
            k.documents(&flat, 1, 1);
            return Some(k);
        }
        self.by.get(rel).filter(|(n, _)| *n == files).and_then(|(_, k)| k.as_ref()?.stats())
    }
}

/// One chunk's statistics of a base relation the cross part reads (decision 0458), counted over its own files' rows
/// where its batch holds them, at the columns the cross part's rules read (`held`, in the source's column order).
/// `None` when a document's rows do not lie together (a count reads whole documents at a time), or a row names none
/// of the chunk's documents (`mine`): a text test's rows are strings, which other chunks hold too. Of the chunk's
/// documents, those it counts are `own`'s.
fn chunk_base_count(source: &dyn crate::code_rule_dsl::facts::vtab::Source, held: &[String], mine: &rustc_hash::FxHashSet<i64>, own: &rustc_hash::FxHashSet<i64>) -> Option<super::statkeep::RelStats> {
    let columns = source.columns();
    let from: Vec<usize> = (0..columns.len()).filter(|&c| held.contains(&columns[c])).collect();
    let names: Vec<String> = from.iter().map(|&c| columns[c].clone()).collect();
    let mut k = super::statkeep::RelStats::new(names);
    // Each run of one document's rows, by the document its first column names.
    let mut runs: Vec<(usize, usize, i64)> = Vec::new();
    source.for_rows(&[0], &mut |r, row| {
        let d = memo::document_of(row[0]);
        match runs.last_mut() {
            Some(run) if run.2 == d && run.1 == r => run.1 = r + 1,
            _ => runs.push((r, r + 1, d)),
        }
    });
    let mut seen: rustc_hash::FxHashSet<i64> = Default::default();
    for &(_, _, d) in &runs {
        if !seen.insert(d) || !mine.contains(&d) {
            return None;
        }
    }
    for &(lo, hi, d) in &runs {
        if own.contains(&d) {
            k.documents_scanned_range(source, lo, hi, &from, 1);
        }
    }
    Some(k)
}

/// A chunk's rows of a relation (columns `c0`, `c1`, …), read once to measure them.
struct Rows {
    columns: Vec<String>,
    values: Vec<Vector<i64>>,
}
impl Rows {
    /// The relation `rel`'s rows: a view the run read in place from its input (`vtab::view_columns`), else its table
    /// `table`, read by SQL.
    fn of(db: &Connection, rel: &str, table: &str) -> Result<Self> {
        if let Some(values) = crate::code_rule_dsl::facts::vtab::view_columns(db, rel) {
            return Ok(Rows { columns: (0..values.len()).map(|i| format!("c{i}")).collect(), values });
        }
        Self::read(db, table)
    }
    fn read(db: &Connection, table: &str) -> Result<Self> {
        let mut st = db.prepare(&format!("SELECT * FROM {table}"))?;
        let columns: Vec<String> = (0..st.column_count()).map(|i| format!("c{i}")).collect();
        let mut values = vec![Vector::new(); columns.len()];
        let mut q = st.query([])?;
        while let Some(r) = q.next()? {
            for (c, v) in values.iter_mut().enumerate() {
                v.push(r.get::<_, i64>(c)?);
            }
        }
        Ok(Rows { columns, values })
    }
}
impl crate::code_rule_dsl::facts::vtab::Source for Rows {
    /// Its rows as read, stated in order on every column, a run where a row falls.
    fn laid(&self) -> rerail_blocks::order::Laid {
        rerail_blocks::order::Laid::stated(self.len() as u32, rerail_blocks::order::Order::every(self.columns.len()), &|r, c| self.value(r as usize, c))
    }
    fn columns(&self) -> Vec<String> {
        self.columns.clone()
    }
    fn len(&self) -> usize {
        self.values.first().map_or(0, |v| v.len())
    }
    fn estimated_matches(&self, _: usize, _: bool) -> usize {
        1
    }
    fn indexed(&self, _: usize) -> bool {
        false
    }
    fn lookup(&self, _: usize, _: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
        None
    }
    fn value(&self, row: usize, column: usize) -> i64 {
        self.values[column][row]
    }
}

/// What a memo hit's document is built with (`hit_document`): the run's root and grammar, the tapes' store (none for a
/// document made when first read, `syntax::Pending`, which holds its tape's frame), whether its tape is kept,
/// whether its file is one no regular package holds, and, for a file the run reads for its programs (decision 0512),
/// the keys its tree and programs take, the batch's shape and the guests the program sees (`guests::file_and_tree`,
/// `Guests::programs`, as its chunk makes them).
struct HitBuild<'a> {
    root: &'a Path,
    label: &'static str,
    tapes: Option<&'a crate::content_store::ContentStore>,
    keep_tapes: bool,
    unpackaged: bool,
    split: Option<(&'a Arc<crate::content_store::guest_keys::GuestKeys>, syntax::Shape, guests::Seen)>,
}

/// A memo hit's documents of `source` (decision 0458), made from its tape `frame` (parsed in memory where there is
/// none): its file's, or a host file's (`HitBuild::split`): its text, its own language's tree, and the tree's programs,
/// as its chunk makes them.
fn hit_document(how: &HitBuild<'_>, key: i64, path: &str, module: Option<Arc<str>>, source: String, frame: Option<&crate::content_store::TapeFrame>) -> Result<Vec<syntax::Document>> {
    let _doc = crate::code_rule_dsl::logic::profile::span(|| "a document from its tape (decision 0458)".into());
    let document = |facts: Arc<core::Facts>, tape| {
        let digest = core::digest(&facts);
        syntax::Document { key: key as u32, path: path.to_owned(), core: format!("/c#core:{path}"), digest, facts, guest: None, module, tape, unpackaged: how.unpackaged }
    };
    // A host file's tree is in its own language; any other file of another grammar is text alone.
    let language = match how.split {
        Some(_) => crate::code_rule_dsl::language::label_of_path(path).unwrap_or(how.label),
        None if text_document(how.root, path, how.label) => return Ok(vec![document(Arc::new(core::text(Arc::new(source.into()))), None)]),
        None => how.label,
    };
    let file = core::Source { language: language.to_owned(), source: Arc::new(source.into()) };
    let built = match (how.tapes, frame) {
        (Some(cache), Some(frame)) => core::build_in_wave_with_tape(&file, cache, None, Some(frame), true, how.keep_tapes),
        (None, Some(frame)) => core::build_with_frame(&file, frame, how.keep_tapes),
        _ => core::build_with_tape(&file, how.keep_tapes),
    };
    let (built, tape) = built.map_err(|e| Error::Plan(format!("{path}: {e:?}")))?;
    let facts = match built {
        Built::Facts(f) => Arc::new(f),
        Built::Unparsed => return Err(Error::Plan(format!("{path} did not parse"))),
    };
    let tape = tape.filter(|_| how.keep_tapes).map(|doc| (doc, Arc::new(file) as Arc<dyn crate::code_rule_dsl::facts::core::SourceFile>));
    let d = document(facts, tape);
    let Some((keys, shape, seen)) = how.split.filter(|_| core::facts_tag(&d.facts) != core::TEXT) else { return Ok(vec![d]) };
    let [text, tree] = guests::file_and_tree(d, keys);
    let programs = guests::Guests::new(how.label, shape, Arc::clone(keys)).seeing(seen).programs(std::slice::from_ref(&tree)).map_err(Error::Plan)?;
    Ok([text, tree].into_iter().chain(programs).collect())
}

/// Whether two contents are one: the same stored source, or the same digest (a content the store does not hold yet,
/// or held).
fn same_content(a: memo::Content, b: memo::Content) -> bool {
    match (a, b) {
        (memo::Content::Stored(x), memo::Content::Stored(y)) => x == y,
        (memo::Content::Unstored(x), memo::Content::Unstored(y)) => x == y,
        _ => false,
    }
}

/// Whether the corpus runner reads the file at `path` as text only in a run of `label`'s grammar: it is not of that
/// grammar, so it is in the run only because a `.scope text` glob reads it (`scoped`), and it has `doc` and the
/// source text's relations and no tree.
fn text_document(root: &Path, path: &str, label: &str) -> bool {
    match crate::git_workspace::snapshot::source_language(&root.join(path)) {
        Some(grammar) => grammar.as_deref() != Some(label),
        None => crate::code_rule_dsl::language::label_of_path(path) != Some(label),
    }
}

/// The language a corpus run reads: the one its program names (`.language`: any dialect of the registry this build
/// parses), else Rust or Python by `Typing::rust`, or by whichever has more files.
/// The grammar a run of `prog` reads (`corpus_language`, as `run_observed` picks it): its `.language`'s, else the
/// tree's own, of the files its scope selects. A batch's policies that read one grammar run as one pack (decision 0168).
pub fn run_language(root: &Path, prog: &(impl ProgramFields + ?Sized), options: &serde_json::Value) -> Result<&'static str> {
    let language = prog.setting_values("language").into_iter().next().map(|v| v.trim_matches('"').to_owned());
    if let Some(label) = language.as_deref().and_then(crate::code_rule_dsl::language::label_named) {
        return Ok(label);
    }
    Ok(corpus_language(language.as_deref(), &Typing::default(), &corpus_documents(root, prog, options)?))
}

/// The dialects a run of `program` reads, when its `.language` names a language of several (TypeScript's: `.ts`,
/// `.tsx` and `.js` files): those with files in the program's scope among the run's (`run_listing`), the named one
/// first. A program is lowered for one dialect (its kind names are that grammar's ids), so each is a run of its own,
/// which reads the others' files as text (`lane::text_dialects`). Empty when the language has one dialect: the run
/// reads it as before.
pub fn run_dialects(root: &Path, prog: &crate::code_rule_dsl::logic::program_image::Version, options: &serde_json::Value) -> Result<Vec<&'static str>> {
    if crate::git_workspace::snapshot::contains(root) && git::metadata_only(prog) {
        return Ok(Vec::new());
    }
    run_dialects_in(&|| run_listing(root, options), prog, options)
}

/// [`run_dialects`] over a corpus listing `files` makes (once, for many programs).
pub fn run_dialects_in(files: &dyn Fn() -> Result<CorpusFiles>, prog: &(impl ProgramFields + ?Sized), options: &serde_json::Value) -> Result<Vec<&'static str>> {
    use crate::code_rule_dsl::language::{CodeRuleLanguage, label};
    let Some(name) = prog.setting_values("language").into_iter().next().map(|v| v.trim_matches('"').to_owned()) else {
        return Ok(Vec::new());
    };
    let Some(language) = CodeRuleLanguage::ALL.into_iter().find(|l| l.name() == name) else { return Ok(Vec::new()) };
    if language.dialects().len() < 2 {
        return Ok(Vec::new());
    }
    let found = scoped(files()?, prog, options);
    let mut labels: Vec<&'static str> = language.dialects().iter().filter_map(|d| label(*d)).filter(|l| found.count(l) > 0).collect();
    labels.sort_by_key(|l| *l != name);
    Ok(labels)
}

/// The Python files among `paths` (relative to `root`) whose module, as Python imports it, is not their path's name
/// (`syntax::module`), each with that module. Python names a module from its package root: the highest folder
/// reached by climbing from the file's own while each holds an `__init__.py` (`model::python_module_in`, the name the
/// hosts send). Below a source root the two differ: `src/shop/base.py` is `shop.base`, which `from shop.base import
/// Base` names, not `src.shop.base`. A file in no package (a script, or a folder of the root without `__init__.py`)
/// keeps its path's name, as does one whose names keep a dot.
///
/// Also the Python files no regular package holds: a file of the root, or one whose folder has no `__init__.py`
/// (core.rerail's `unpackaged`). Ruff names such a file's module by its stem and resolves no relative import from it.
/// `packages` gains each folder whose marker was looked up, and whether it holds one: in a revision they are read
/// from its tree, and are its run's inputs.
pub(in crate::code_rule_dsl) fn package_root_modules(root: &Path, paths: &[String], packages: &mut HashMap<String, bool>) -> (BTreeMap<String, String>, BTreeSet<String>) {
    let mut is_package = |dir: &str| *packages.entry(dir.to_owned()).or_insert_with(|| crate::git_workspace::snapshot::is_file(root.join(dir).join("__init__.py")));
    let (mut out, mut unpackaged) = (BTreeMap::new(), BTreeSet::new());
    for p in paths.iter().filter(|p| p.ends_with(".py") || p.ends_with(".pyi")) {
        let Some((dir, _)) = p.rsplit_once('/') else {
            unpackaged.insert(p.clone());
            continue;
        };
        // Climbs while each folder holds an `__init__.py`; `top` is the package root's first segment's index.
        let segments: Vec<&str> = dir.split('/').collect();
        let mut top = segments.len();
        while top > 0 && is_package(&segments[..top].join("/")) {
            top -= 1;
        }
        if top == segments.len() {
            unpackaged.insert(p.clone());
        }
        if top == 0 {
            // The root's own marker decides that the tree's root is no package's folder.
            is_package("");
        }
        if top == segments.len() || top == 0 {
            // In no package, or the root's own folders are packages up to the tree's root: the path's name.
            continue;
        }
        let m = syntax::module(&segments[top..].iter().copied().chain(p.rsplit_once('/').map(|(_, f)| f)).collect::<Vec<_>>().join("/"));
        if m != syntax::module(p) {
            out.insert(p.clone(), m);
        }
    }
    (out, unpackaged)
}

#[doc(hidden)]
pub fn sampled_statistics(source: &dyn crate::code_rule_dsl::facts::vtab::Source) -> Vec<(String, i64, i64, i64, i64)> {
    if let Some(known) = source.estimated_statistics() { return known; }
    // Sampling must not force a lookup-driven producer to enumerate its domain.
    if source.made_on_lookup() { return Vec::new(); }
    let rows = source.len();
    let count = rows.min(STAT_SAMPLE_ROWS);
    let names = source.columns();
    let columns: Vector<usize> = (0..names.len()).collect();
    let mut values = vec![Vector::with_capacity(count); names.len()];
    let mut row = vec![0; names.len()];
    for i in 0..count {
        // Deterministic strata cover the whole relation without a full scan.
        let at = (i as u128 * rows as u128 / count as u128) as usize;
        source.row_at(at, &columns, &mut row);
        for (column, value) in values.iter_mut().zip(&row) { column.push(*value); }
    }
    crate::code_rule_dsl::logic::profile::work(crate::code_rule_dsl::logic::profile::Unit::Value, (count * names.len()) as u64);
    let sample = Rows { columns: names, values };
    let measured = syntax::measured(&sample);
    crate::code_rule_dsl::logic::profile::decision("statistics sample", || format!("{count} of {rows} rows (limit {STAT_SAMPLE_ROWS})"));
    if count == rows { measured } else { syntax::scaled_statistics(&measured, count, rows) }
}

/// `sampled_statistics` of `rel`'s columns its layout does not answer (decision 0361 item 5): an answered column's
/// statistic is its facts' estimate (`Shapes::statistic`), not counted, and a relation they answer whole reads none
/// of its rows.
#[doc(hidden)]
pub fn sampled_statistics_unanswered(rel: &str, source: &dyn crate::code_rule_dsl::facts::vtab::Source, shapes: &super::shapes::Shapes, counts: super::shapes::Counts) -> Vec<(String, i64, i64, i64, i64)> {
    if let Some(known) = source.estimated_statistics() { return known; }
    if source.made_on_lookup() { return Vec::new(); }
    let rows = source.len();
    let names = source.columns();
    let answered: Vec<Option<(i64, i64, i64, i64)>> = names.iter().map(|n| shapes.statistic(rel, n, rows as i64, counts)).collect();
    let open: Vector<usize> = (0..names.len()).filter(|&c| answered[c].is_none()).collect();
    let mut counted: HashMap<usize, (String, i64, i64, i64, i64)> = HashMap::new();
    if !open.is_empty() {
        let count = rows.min(STAT_SAMPLE_ROWS);
        let mut values = vec![Vector::with_capacity(count); open.len()];
        let mut row = vec![0; open.len()];
        for i in 0..count {
            let at = (i as u128 * rows as u128 / count as u128) as usize;
            source.row_at(at, &open, &mut row);
            for (column, value) in values.iter_mut().zip(&row) { column.push(*value); }
        }
        crate::code_rule_dsl::logic::profile::work(crate::code_rule_dsl::logic::profile::Unit::Value, (count * open.len()) as u64);
        let sample = Rows { columns: open.iter().map(|&c| names[c].clone()).collect(), values };
        let measured = syntax::measured(&sample);
        let measured = if count == rows { measured } else { syntax::scaled_statistics(&measured, count, rows) };
        counted = open.iter().copied().zip(measured).collect();
    }
    names
        .iter()
        .enumerate()
        .map(|(c, n)| match answered[c] {
            Some((r, ndv, sq, sqd)) => (n.clone(), r, ndv, sq, sqd),
            None => counted.remove(&c).expect("counted"),
        })
        .collect()
}

/// Whether a document of `docs` may embed a program (decision 0563 A). Not where its language embeds none; nor where
/// the store records its text (its digest in `consulted`), in its grammar, as loaded with no programs
/// (`ContentStore::programs_counts`); nor, for a text the store does not know (a new file, an edit, an empty
/// store), where its language embeds only by call argument and the text (`text`, as the run reads it) names none of
/// the places' callees: the embedder's own test (`embed::call_argument`, which then builds nothing). Any other
/// embedding (an HTML file's scripts, a Vue file's blocks) is of the file's structure, so such a text may.
fn may_embed(docs: &[(i64, String)], consulted: &[(String, String, String)], store: &ContentStore, text: &dyn Fn(&str) -> Option<Arc<crate::code_rule_dsl::tape::Text>>) -> bool {
    use crate::code_rule_dsl::language::{Via, dialect_by_label, label_of_path};
    let digests: HashMap<&str, &str> = consulted.iter().filter(|c| c.0 == "doc").map(|c| (c.1.as_str(), c.2.as_str())).collect();
    let mut asked: Vec<(&str, crate::code_rule_dsl::language::GrammarDialect, Option<(crate::content_store::HashKey, i64)>)> = Vec::new();
    for (_, path) in docs {
        let Some(dialect) = label_of_path(path).and_then(dialect_by_label) else { continue };
        if dialect.embeds().is_empty() {
            continue;
        }
        let key = digests.get(path.as_str()).and_then(|h| crate::content_store::observe::unhex(h)).zip(label_of_path(path).and_then(crate::code_rule_dsl::facts::core::label_tag)).map(|(d, tag)| (crate::content_store::HashKey::from_sha256_digest(d), tag));
        asked.push((path, dialect, key));
    }
    if asked.is_empty() {
        return false;
    }
    let (gv, fv) = (crate::code_rule_dsl::build_ids::grammar_version(), i64::from(crate::code_rule_dsl::tape::formats::stored_version()));
    let keys: Vec<(crate::content_store::HashKey, i64)> = asked.iter().filter_map(|(_, _, k)| *k).collect();
    let Ok(counts) = store.programs_counts(&keys, gv, fv) else { return true };
    let mut counts = counts.into_iter();
    asked.iter().any(|(path, dialect, key)| {
        if key.is_some() && counts.next().flatten() == Some(0) {
            return false;
        }
        if !dialect.embeds().iter().all(|(via, _)| *via == Via::CallArgument) {
            return true;
        }
        let Some(text) = text(path) else { return true };
        dialect.embed_places().iter().any(|(_, _, callee, _)| callee.rsplit('.').next().is_some_and(|last| memchr::memmem::find(text.as_bytes(), last.as_bytes()).is_some()))
    })
}

/// Rows held as columns that keep no statistics of their own (`Rows`), for a test of a measurement.
#[doc(hidden)]
pub fn unmeasured_rows(columns: Vec<String>, values: Vec<Vector<i64>>) -> impl crate::code_rule_dsl::facts::vtab::Source {
    Rows { columns, values }
}

// A chunk's own statistics (`Own`) are `own`'s, under the memo, which keeps them.
pub use own::{OWN_DOCS, OWN_EDGES, OWN_FIELDS, OWN_KINDS, OWN_POSTINGS, Own, STAT_SAMPLE_ROWS, constants_tested_in};

#[cfg(test)]
pub mod tests {
    /// A relation its chunks hand on where it lies (`Placed`) is counted as the chunks' own counts merge
    /// (`chunk_base_count`, `RelStats::merge`): a value two chunks hold is one value, a document key column and an
    /// atom column, and a document one chunk made but another counts (a guest claimed first elsewhere) left out.
    #[test]
    fn relations_counted_where_they_lie_are_counted_as_the_chunks_count_them() {
        use crate::code_rule_dsl::facts::vtab::Relation;
        use rustc_hash::FxHashSet;
        use std::sync::Arc;
        let rel = |rows: &[[i64; 2]]| Arc::new(Relation::from_rows(&["d", "t"], rerail_blocks::order::Order::on(0, &[]), &mut rows.iter().map(|r| r.iter().copied().collect())).counted_in_place());
        // Two chunks: documents 1, 2 and 2, 3 (2 a guest both made, counted by the first), tapes 7 and 8 in both.
        let a = rel(&[[1, 7], [1, 8], [2, 7]]);
        let b = rel(&[[2, 7], [3, 7], [3, 8], [3, 9]]);
        let set = |d: &[i64]| Arc::new(d.iter().copied().collect::<FxHashSet<i64>>());
        let chunks = [(a, set(&[1, 2]), set(&[1, 2])), (b, set(&[2, 3]), set(&[3]))];
        let names = vec!["d".to_owned(), "t".to_owned()];
        let mut want: Option<super::super::statkeep::RelStats> = None;
        let mut got = super::Pending::default();
        for (r, mine, own) in &chunks {
            let k = super::chunk_base_count(r.as_ref(), &names, mine, own).expect("countable");
            match &mut want {
                Some(w) => assert!(w.merge(&k)),
                None => want = Some(k),
            }
            assert!(got.add(super::Counted::Placed(super::Placed { rel: Arc::clone(r), names: names.clone(), from: vec![0, 1], mine: Arc::clone(mine), own: Arc::clone(own) })));
        }
        let (want, got) = (want.unwrap(), got.stats().expect("placed"));
        assert_eq!(got.statistics(&|_| true), want.statistics(&|_| true));
        assert_eq!(got, want);
        // A row of a document not the chunk's: not counted here.
        let stray = super::Placed { rel: rel(&[[4, 7]]), names, from: vec![0, 1], mine: set(&[1]), own: set(&[1]) };
        assert!(super::placed_stats(&[stray]).is_none());
    }

    /// The chunks' totals give the planner every column's moments, but per value only what it reads (Q89): the
    /// values the program tests (`binding_domains`' lookups by constant), and every value of a column of few
    /// (`small_values`). Held whole, every distinct value of every export column was 118 MB of the cross part's
    /// statistics, which nothing read.
    #[test]
    fn the_totals_keep_per_value_counts_only_for_what_the_planner_reads() {
        use crate::code_rule_dsl::logic::plan::{Constant, Stats};
        let p = crate::code_rule_dsl::logic::plan::body::Placed::whole(crate::code_rule_dsl::logic::rr::parse_version(".decl e(a: number, b: number)\n.output e\n").unwrap());
        let many: rerail_blocks::vector::Vector<i64> = (0..1000).map(|i| 100 + i % 500).collect();
        let few: rerail_blocks::vector::Vector<i64> = (0..1000).map(|i| i % 3).collect();
        let source = crate::code_rule_dsl::logic::native::component::columns_source(vec!["c0".into(), "c1".into()], vec![Some(many), Some(few)], rerail_blocks::order::Order::on(0, &[]));
        let mut totals = super::Totals::new(&[107].into_iter().collect());
        // Two chunks holding the same values: each value's rows are its total over both.
        totals.add_rows("e", 1000, source.as_ref(), &["number", "number"]);
        totals.add_rows("e", 1000, source.as_ref(), &["number", "number"]);
        let mut stats = Stats::empty_of(&p.fields().unwrap());
        totals.apply(&mut stats);
        let of = |col: &str| stats.memo.get("e", col).map_or(0, |f| f.len());
        assert_eq!(of("c0"), 1, "a column of many values keeps the tested one alone");
        assert_eq!(stats.memo.get("e", "c0").and_then(|f| f.get(&Constant::Int(107))), Some(&4));
        assert_eq!(of("c1"), 3, "a column of few keeps them all");
        let col = |c: &str| *stats.col.get("e", c).unwrap();
        let [rows, ndv, sq, _] = col("c0");
        assert_eq!(rows, 2000);
        assert!((ndv - 500).abs() <= 25, "a column of many: its distinct values sketched, {ndv} for 500");
        assert!(sq * 2 > 500 * 16 && sq < 500 * 16 * 2, "its squared postings sketched, {sq} for {}", 500 * 16);
        assert_eq!(col("c1")[..3], [2000, 3, 668 * 668 + 2 * 666 * 666], "a column of few, exact: (2·334)² + 2·(2·333)²");
    }

    /// The corpus lists the files a host's walk reads: under every directory but the host's ignored directories (at
    /// any depth), hidden ones (`.github`) included, from Git's listing and from the walk alike. A site directory
    /// (one holding a `*.dist-info`) is no repository: its packages are listed whatever their names.
    #[test]
    fn the_corpus_skips_the_hosts_ignored_directories_only() {
        let listed = [".github/workflows/a.yml", ".vscode/b.yml", "wf/a.yml"];
        let skipped: Vec<String> = crate::git_workspace::ignored_directories().iter().flat_map(|d| [format!("{d}/a.yml"), format!("src/{d}/b.yml")]).collect();
        let make = |root: &std::path::Path| {
            for path in listed.iter().copied().chain(skipped.iter().map(String::as_str)) {
                let path = root.join(path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, "uses: ./.github/actions/php\n").unwrap();
            }
        };
        let files = |root: &std::path::Path| {
            let found = super::corpus_files(root).unwrap();
            let mut all: Vec<String> = found.by_label.into_values().flatten().chain(found.text).collect();
            all.sort();
            all
        };
        let walked = tempfile::tempdir().unwrap();
        make(walked.path());
        assert_eq!(files(walked.path()), listed, "the walk");
        let work = tempfile::tempdir().unwrap();
        let git = |args: &[&str]| assert!(std::process::Command::new("git").env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_CONFIG_NOSYSTEM", "1").arg("-C").arg(work.path()).args(args).output().unwrap().status.success(), "git {args:?}");
        git(&["init", "-q"]);
        make(work.path());
        // Each file by name (a shell may refuse `add -A`), but those under `.git`, which no commit holds.
        let named: Vec<&str> = listed.iter().copied().chain(skipped.iter().map(String::as_str)).filter(|p| !p.split('/').any(|c| c == ".git")).collect();
        git(&[&["add", "--"][..], &named].concat());
        git(&["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "-m", "every directory committed"]);
        assert_eq!(files(work.path()), listed, "Git's listing");
        let site = tempfile::tempdir().unwrap();
        make(site.path());
        std::fs::create_dir(site.path().join("vendor-1.0.dist-info")).unwrap();
        std::fs::write(site.path().join("vendor-1.0.dist-info/RECORD"), "vendor/a.yml,,\n").unwrap();
        let mut every: Vec<String> = listed.iter().map(|p| p.to_string()).chain(skipped).chain(["vendor-1.0.dist-info/RECORD".to_owned()]).collect();
        every.sort();
        assert_eq!(files(site.path()), every, "a site directory");
    }

    /// A walked path is named with `/` on every platform, as Git's listing names it: Windows' `\` divides its parts,
    /// elsewhere it is a character of a name.
    #[test]
    fn a_walked_path_is_named_with_slashes() {
        assert_eq!(super::slashed_by(r"pkg\sub\a.py", '\\'), "pkg/sub/a.py");
        assert_eq!(super::slashed_by(r"pkg/odd\name.py", '/'), r"pkg/odd\name.py");
    }

    /// A corpus in a directory Git ignores has no file Git sees, and that answer is kept too (`git_files`'s record):
    /// unkept, every run read the work tree's whole status again to find none. In a process of its own, whose store
    /// is named (`RERAIL_TAPE_CACHE`), so the observer asks the journal, as a run's does.
    #[test]
    fn git_seeing_no_file_under_the_root_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let work = dir.path().join("work");
        std::fs::create_dir_all(work.join("ignored/pkg")).unwrap();
        // Git as the test states it, not as the host's configuration does (a farm host's signing or hooks failed the
        // commit): no global or system configuration, no signing.
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .env("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" })
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .args(["-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null", "-C"])
                .arg(&work)
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        };
        git(&["init", "-q"]);
        std::fs::write(work.join(".gitignore"), "/ignored/\n").unwrap();
        std::fs::write(work.join("ignored/pkg/a.py"), "x = 1\n").unwrap();
        git(&["add", ".gitignore"]);
        git(&["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "-m", "a work tree with a head"]);
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "code_rule_dsl::logic::plan::corpus::tests::git_seeing_no_file_under_the_root_is_kept_child", "--ignored", "--test-threads", "1", "--nocapture"])
            .env("RERAIL_TAPE_CACHE", { let store = dir.path().join("store.sqlite"); super::test_store::begun(&store); store })
            .env("RERAIL_GIT_FILES_CHILD", work.join("ignored"))
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success() && stdout.contains("1 passed"), "{stdout}\n{}", String::from_utf8_lossy(&out.stderr));
    }

    #[test]
    #[ignore = "run by git_seeing_no_file_under_the_root_is_kept"]
    fn git_seeing_no_file_under_the_root_is_kept_child() {
        let Some(root) = std::env::var_os("RERAIL_GIT_FILES_CHILD").map(std::path::PathBuf::from) else { return };
        // Each in a run of its own (`ObservedBatch`): the observer asks the journal for a run under way.
        {
            let _run = super::ObservedBatch::begin();
            assert_eq!(super::git_files(&root), None, "Git sees no file under an ignored directory");
        }
        let real = dunce::canonicalize(&root).unwrap();
        let record = super::observe(|o| o.run_record(&format!("git-files:{}", real.display())));
        // As `git_files` writes it: the overlays' count (eight bytes), then the files' list.
        let mut empty = 0u64.to_le_bytes().to_vec();
        // Typed apart: Relax's rustc does not infer `&[][..] as &[String]` (E0283), as cargo's does.
        let no_files: &[String] = &[];
        empty.extend(super::reuse::encode_lists(&[no_files]));
        assert_eq!(record.map(|(_, files)| files), Some(empty), "the empty answer is kept, with no overlay and no file");
        let _run = super::ObservedBatch::begin();
        assert_eq!(super::git_files(&root), None, "and answered from the record");
    }

    /// Q20: an evaluated document no old entry names, whose rows this run are its kept digest's, is unchanged without
    /// its kept rows read (`no-reads-of-unchanged`): here the kept source holds other rows than the digest says, so a
    /// read of them is an error. A document whose rows changed is patched from its kept rows as before.
    #[test]
    fn an_unchanged_evaluated_owners_kept_rows_are_not_read() {
        use super::*;
        let doc = 7i64;
        let rows = [rerail_blocks::vector![doc, 1], rerail_blocks::vector![doc, 2]];
        let sum = rows.iter().map(|r| super::super::row_digest(r)).fold(0u64, u64::wrapping_add);
        let docs: retain::DocDigests = [(doc, (sum, 2))].into_iter().collect();
        let ranges: retain::Ranges = [(doc, (0u32, 2u32))].into_iter().collect();
        let kept_of = |c1: Vector<i64>| retain::KeptInput::laid(crate::code_rule_dsl::logic::native::component::columns_source(vec!["c0".into(), "c1".into()], vec![Some(rerail_blocks::vector![doc; 2]), Some(c1)], rerail_blocks::order::Order::on(0, &[])), docs.clone(), ranges.clone());
        let evaluated: BTreeSet<i64> = [doc].into_iter().collect();
        let cells = super::super::Cells::plain(2);
        let other = kept_of(rerail_blocks::vector![9, 9]);
        let holders = rustc_hash::FxHashMap::default();
        let patch = patch_owners("defs", &other, 0, &holders, &evaluated, &[], &rows.concat(), &cells, None, &|_| false).unwrap();
        assert!(patch.changed.is_empty() && patch.docs.is_none(), "its rows are its kept digest's: {:?}", patch.changed);
        // Held once: this run's rows, a row twice among them, are its kept set.
        let twice = [rerail_blocks::vector![doc, 2], rerail_blocks::vector![doc, 1], rerail_blocks::vector![doc, 2]];
        let patch = patch_owners("defs", &other, 0, &holders, &evaluated, &[], &twice.concat(), &cells, None, &|_| false).unwrap();
        assert!(patch.changed.is_empty() && patch.docs.is_none(), "an export's rows are its kept set: {:?}", patch.changed);
        let kept = kept_of(rerail_blocks::vector![1, 2]);
        let patch = patch_owners("defs", &kept, 0, &holders, &evaluated, &[], &[doc, 1, doc, 3], &cells, None, &|_| false).unwrap();
        assert_eq!(patch.changed, vec![(doc, vec![rerail_blocks::vector![doc, 1], rerail_blocks::vector![doc, 3]])]);
        // Named by place: the second of the appended rows, the second kept one.
        assert_eq!((patch.plus, patch.minus), (rerail_blocks::vector![1], rerail_blocks::vector![1]));
    }

    /// Decision 0117 step 2 on a loading run: a document's kept rows are the union of the entries that hold them (its
    /// own file's, and each file that loaded it). Rebuilt before the waves from the unchanged holders, its rows at
    /// the waves' end are this run's whole; a memo hit's document that only a changed file's new rows name keeps its
    /// kept rows beside them.
    #[test]
    fn a_documents_rows_held_by_several_files_are_patched_as_their_union() {
        use super::*;
        let doc = 7i64;
        let kept_rows = [rerail_blocks::vector![doc, 1], rerail_blocks::vector![doc, 2], rerail_blocks::vector![doc, 3]];
        let sum = kept_rows.iter().map(|r| super::super::row_digest(r)).fold(0u64, u64::wrapping_add);
        let docs: retain::DocDigests = [(doc, (sum, 3))].into_iter().collect();
        let ranges: retain::Ranges = [(doc, (0u32, 3u32))].into_iter().collect();
        let kept = retain::KeptInput::laid(crate::code_rule_dsl::logic::native::component::columns_source(vec!["c0".into(), "c1".into()], vec![Some(rerail_blocks::vector![doc; 3]), Some(rerail_blocks::vector![1, 2, 3])], rerail_blocks::order::Order::on(0, &[])), docs, ranges);
        let evaluated: BTreeSet<i64> = [doc].into_iter().collect();
        let cells = super::super::Cells::plain(2);
        let holders = rustc_hash::FxHashMap::default();
        // The changed file held (7, 3) and now (7, 4); the unchanged holders' rows (7, 1) and (7, 2) were added before
        // the waves. Its kept rows are not the changed file's, and are not asked for.
        let rebuilt: rustc_hash::FxHashSet<i64> = [doc].into_iter().collect();
        let old_rows = [doc, 3];
        let old: Vec<&[i64]> = vec![&old_rows[..]];
        let new = [doc, 1, doc, 4, doc, 2];
        let patch = patch_owners("defs", &kept, 0, &holders, &evaluated, &old, &new, &cells, Some(&rebuilt), &|_| true).unwrap();
        assert_eq!(patch.changed, vec![(doc, vec![rerail_blocks::vector![doc, 1], rerail_blocks::vector![doc, 2], rerail_blocks::vector![doc, 4]])]);
        // Not rebuilt: the old rows of one holder are not the owner's rows, which is the kept inputs given up.
        assert!(patch_owners("defs", &kept, 0, &holders, &evaluated, &old, &[doc, 4], &cells, None, &|_| true).is_err());
        // Rows not of the input's width are refused.
        assert!(patch_owners("defs", &kept, 0, &holders, &evaluated, &[], &[doc, 4, doc], &cells, None, &|_| true).is_err());
        // A memo hit's document a changed file's new rows name (and no old ones): its kept rows and the new.
        let new = [doc, 5];
        let patch = patch_owners("defs", &kept, 0, &holders, &evaluated, &[], &new, &cells, None, &|d| d == doc).unwrap();
        assert_eq!(patch.changed, vec![(doc, vec![rerail_blocks::vector![doc, 1], rerail_blocks::vector![doc, 2], rerail_blocks::vector![doc, 3], rerail_blocks::vector![doc, 5]])]);
        // An evaluated document's rows are this run's alone.
        let patch = patch_owners("defs", &kept, 0, &holders, &evaluated, &[], &new, &cells, None, &|_| false).unwrap();
        assert_eq!(patch.changed, vec![(doc, vec![rerail_blocks::vector![doc, 5]])]);
    }

    #[test]
    fn constant_demands_reach_projected_input_columns() {
        let v=crate::code_rule_dsl::logic::rr::parse_version(".decl raw(d:number,n:number,k:number)\n.input raw\n.decl tags(n:number,k:number)\ntags(n,k) :- raw(_,n,k).\n.decl alias(n:number,k:number)\nalias(n,k) :- tags(n,k).\n.decl out(n:number)\nout(n) :- alias(n,9).\n").unwrap();
        let demands=super::constants_tested_in(&v);
        assert!(demands["alias"].contains(&(1,9)));
        assert!(demands["tags"].contains(&(1,9)));
        assert!(demands["raw"].contains(&(2,9)),"measure the actual source column before planning its consumers");
    }

    /// A kind's or a field's name in a rule is a branded atom (decision 0270): its postings are counted as an
    /// integer constant's are (Q36: unread, `field($l, "left", $t)` was priced at one row, 1,159 read). The names are
    /// branded as lowering brands them (`plan::lower`, which needs a language's tables): by hand here. A kind is no
    /// input since 0329 (`kind(n, k)` is a view of `node`, counted by the view's statistics, `node_column_counts`),
    /// so its constant has no posting of its own.
    #[test]
    fn branded_constants_have_their_postings_counted() {
        use super::*;
        let p = super::preparation::pruned(crate::code_rule_dsl::logic::rr::parse_version(".decl left_name(l: node)\n.output left_name\nleft_name(l) :- field(l, \"left\", t), kind(t, \"identifier\").\n").unwrap()).unwrap();
        // Lowered for its dialect, as the run's prepared program is (`Own::constants_of(&prepared_placed.v)`): the
        // names are branded by lowering (0281 step 6b), not by the parse.
        let python = crate::code_rule_dsl::language::dialect_by_label("python").unwrap();
        let mut atoms: HashMap<String, u32> = HashMap::new();
        let lowered = crate::code_rule_dsl::logic::plan::lower::lowered(p, python, &mut |s| {
            Ok(s.iter().map(|s| { let n = atoms.len() as u32 + 1; *atoms.entry((*s).to_owned()).or_insert(n) }).collect())
        })
        .unwrap();
        let placed = lowered.placed().unwrap();
        let constants = Own::constants_of(&placed.v);
        let of = |rel: &str| constants.iter().filter(|((r, _), _)| r == rel).map(|(_, v)| v.len()).sum::<usize>();
        // `kind` copies `node`'s columns (Q37): its test is counted at `node`'s kind column.
        assert_eq!((of("field"), of("node")), (1, 1), "{constants:?}");
    }

    #[cfg(feature = "tape-cache")]
    #[test]
    fn a_warm_run_resumes_deferred_collection() {
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("rerail-warm-collection-{}-{nonce}.sqlite", std::process::id()));
        let store = crate::content_store::ContentStore::open(&path).unwrap();
        let source = store.put_source(b"rooted", &[]).unwrap();
        let orphan_hash = crate::content_store::HashKey::sha256(b"unrooted");
        store.put_source(b"unrooted", &[]).unwrap();
        store.collect(100, 100).unwrap();
        let root = path.with_extension("root");
        let program = [7; 32];
        // Simulate another active run deferring the first run's background collection.
        let reader = store.hold_collection().unwrap();
        super::record_run(&store, &root, &[source], &program, &[], None, None, &[], &Default::default(), None, true).unwrap().unwrap().join().unwrap().unwrap().1.unwrap();
        assert!(store.corpus_collection_due().unwrap());
        // Same files and plan: the manifest is unchanged, but pending collection must still run.
        let started = std::time::Instant::now();
        let (passes, outcome) = super::record_run(&store, &root, &[source], &program, &[], None, None, &[], &Default::default(), Some(reader), true).unwrap().unwrap().join().unwrap().unwrap();
        let outcome = outcome.unwrap();
        assert!(!store.corpus_collection_due().unwrap(), "collection still due after {passes} passes in {:?}: {outcome}", started.elapsed());
        assert_eq!(store.source_by_hash(orphan_hash).unwrap(), None);
    }

    #[test]
    fn a_chunks_mix_is_the_file_types_holding_a_tenth_of_its_source_bytes() {
        assert_eq!(super::chunk_mix([("a/b.py", 900), ("c.ts", 50), ("d.ts", 60)].into_iter()), "py,ts/4");
        assert_eq!(super::chunk_mix([("a/b.py", 950), ("c.ts", 50)].into_iter()), "py/4");
        assert_eq!(super::chunk_mix([("Makefile", 10), ("x.v1/README", 10)].into_iter()), "/1");
        // Many small files and a few large ones of one language are two mixes.
        assert_ne!(super::chunk_mix([("a.py", 20), ("b.py", 30)].into_iter()), super::chunk_mix([("c.py", 2000)].into_iter()));
    }
}

/// What a kept relation's lazy statistics leave the session (decision 0101 §4): its measure.
pub(in crate::code_rule_dsl) enum LazyKept {
    Measured(Vec<(String, i64, i64, i64, i64)>, Vec<(String, i64, i64)>, BTreeSet<(usize, i64)>),
}

/// Where the requests answered inside the fixpoint spent their time (decision 0114 §6), on the thread that
/// answers them: requests taken (resolved and ordered), chunks waited for (built and evaluated on workers), chunks
/// begun and filed here, answer rows read back, and the time this thread waited for the cone's next request.
#[derive(Default)]
struct AnswerTimes {
    calls: usize,
    rows: usize,
    fresh: usize,
    again: usize,
    total: f64,
    take: f64,
    built: f64,
    evaluate: f64,
    rows_of: f64,
    idle: f64,
}

impl AnswerTimes {
    fn report(&self) {
        let text = || {
            format!(
                "{} requests ({} rows), {} documents loaded, {} answered again: {:.3} s answering (taking {:.3} s, waiting for chunks built and evaluated on workers {:.3} s, begun and filed on this thread {:.3} s, answer rows {:.3} s); {:.3} s waiting for the cone's next request",
                self.calls, self.rows, self.fresh, self.again, self.total, self.take, self.built, self.evaluate, self.rows_of, self.idle
            )
        };
        crate::code_rule_dsl::logic::profile::decision("requests answered inside the fixpoint (decision 0114 §6)", text);
        if std::env::var_os("RERAIL_STRATA_COUNTS").is_some() {
            eprintln!("RERAIL_ANSWERS {}", text());
        }
    }
}

/// Runs its closure when dropped: a measurement taken on every way out of a block.
struct Finally<F: FnMut()>(F);

impl<F: FnMut()> Drop for Finally<F> {
    fn drop(&mut self) {
        (self.0)();
    }
}

/// The cone's side of its requests (decision 0114 §3): each posted with a ticket to the thread that answers them,
/// and its answer taken back by that ticket, in place (`ask`) or as it comes (`Posting`). The fixpoint's answers
/// are recorded for a closing round (`recorded`).
struct Asks {
    tx: std::sync::mpsc::Sender<(u64, String, crate::code_rule_dsl::logic::native::component::Asked)>,
    rx: std::sync::mpsc::Receiver<(u64, std::result::Result<Vec<(String, crate::code_rule_dsl::logic::native::component::Given)>, String>)>,
    next: u64,
    /// Answers come before they were taken.
    early: BTreeMap<u64, Vec<(String, crate::code_rule_dsl::logic::native::component::Given)>>,
    /// Each ticket's request, until its answer comes.
    posted: HashMap<u64, (String, crate::code_rule_dsl::logic::native::component::Asked)>,
    recorded: Option<cone_rounds::Answers>,
    /// Requests posted since the cone last said it waits (`waits`).
    unsaid: bool,
}

/// The request channel's mark that the cone waits for an answer (no relation is named ""): the requests the answering
/// thread holds for it (callables', `calls::Calls::answer_all`) are answered then, together.
const CONE_WAITS: &str = "";

impl Asks {
    fn post(&mut self, rel: &str, rows: &crate::code_rule_dsl::logic::native::component::Asked) -> Result<u64> {
        let ticket = self.next;
        self.next += 1;
        // A handle on the request's rows where they lie (`Asked`), not the rows.
        self.tx.send((ticket, rel.to_owned(), rows.clone())).map_err(|_| Error::Plan("the request channel closed".to_owned()))?;
        self.posted.insert(ticket, (rel.to_owned(), rows.clone()));
        self.unsaid = true;
        Ok(ticket)
    }

    /// Says the cone waits (`CONE_WAITS`), once after the requests it posted since it last did.
    fn waits(&mut self) -> Result<()> {
        if std::mem::take(&mut self.unsaid) {
            self.tx.send((u64::MAX, CONE_WAITS.to_owned(), crate::code_rule_dsl::logic::native::component::Asked::rows(Vec::new()))).map_err(|_| Error::Plan("the request channel closed".to_owned()))?;
        }
        Ok(())
    }

    /// An answer come: recorded, and kept until taken.
    fn came(&mut self, ticket: u64, reply: std::result::Result<Vec<(String, crate::code_rule_dsl::logic::native::component::Given)>, String>) -> Result<()> {
        let given = reply.map_err(Error::Plan)?;
        if let (Some(rec), Some((rel, rows))) = (self.recorded.as_mut(), self.posted.remove(&ticket)) {
            rec.record(&rel, &rows, &given);
        }
        self.early.insert(ticket, given);
        Ok(())
    }

    /// What has come, waiting up to `wait` for the first answer when none has.
    fn poll(&mut self, wait: std::time::Duration) -> Result<()> {
        if self.early.is_empty() && !wait.is_zero() {
            self.waits()?;
            match self.rx.recv_timeout(wait) {
                Ok((t, r)) => self.came(t, r)?,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    // Every pool worker can be waiting here while the callers need a queued chunk to answer them.
                    if rerail_accel::exec::on_pool() { rerail_accel::exec::help_once(); }
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return Err(Error::Plan("the answer channel closed".to_owned())),
            }
        }
        loop {
            match self.rx.try_recv() {
                Ok((t, r)) => self.came(t, r)?,
                Err(std::sync::mpsc::TryRecvError::Empty) => return Ok(()),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => return Err(Error::Plan("the answer channel closed".to_owned())),
            }
        }
    }

    /// A request answered in place: posted, then its own answer waited for (the others come are kept).
    fn ask(&mut self, rel: &str, rows: &crate::code_rule_dsl::logic::native::component::Asked) -> Result<Vec<(String, crate::code_rule_dsl::logic::native::component::Given)>> {
        let ticket = self.post(rel, rows)?;
        self.taken(ticket)
    }

    /// Requests answered in place together: every one posted, then the cone waits once (`waits`), so the answering
    /// thread answers the callables' among them in one call; their answers in their order.
    fn ask_all(&mut self, all: &[(String, crate::code_rule_dsl::logic::native::component::Asked)]) -> Result<Vec<Vec<(String, crate::code_rule_dsl::logic::native::component::Given)>>> {
        let tickets: Vec<u64> = all.iter().map(|(rel, rows)| self.post(rel, rows)).collect::<Result<_>>()?;
        tickets.into_iter().map(|t| self.taken(t)).collect()
    }

    /// Ticket `ticket`'s answer, waited for (the others come are kept).
    fn taken(&mut self, ticket: u64) -> Result<Vec<(String, crate::code_rule_dsl::logic::native::component::Given)>> {
        self.waits()?;
        loop {
            if let Some(given) = self.early.remove(&ticket) {
                return Ok(given);
            }
            let rx = &self.rx;
            let (t, r) = rerail_accel::exec::help_until_as("the cone: an answer", || match rx.try_recv() {
                Ok(got) => Some(Ok(got)),
                Err(std::sync::mpsc::TryRecvError::Empty) => None,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => Some(Err(Error::Plan("the answer channel closed".to_owned()))),
            })?;
            self.came(t, r)?;
        }
    }
}

/// The cone's fixpoint's requests, posted and taken as they come (`plan::Asking`).
struct Posting<'r>(&'r std::cell::RefCell<Asks>);

impl super::Asking for Posting<'_> {
    fn post(&mut self, rel: &str, rows: &crate::code_rule_dsl::logic::native::component::Asked) -> Result<u64> {
        self.0.borrow_mut().post(rel, rows)
    }
    fn arrived(&mut self, wait: std::time::Duration) -> Result<Vec<(u64, Vec<(String, crate::code_rule_dsl::logic::native::component::Given)>)>> {
        let mut a = self.0.borrow_mut();
        a.poll(wait)?;
        Ok(std::mem::take(&mut a.early).into_iter().collect())
    }
}

/// The cone of requests of the cross-file part `cross`, answered inside the fixpoint (decision 0065 §2a): a load's
/// answer is the loaded document's rows of every per-file relation the cone reads (an export, `exports`; a base
/// relation, `base`, is refused), made by the chunk path as any file's are; the rest of the cross-file part reads the
/// cone's rows as inputs. A derivation of the part's version alone (`answers::gate`, `answers::split`), reading no
/// tree: made once for a prepared split (`Prepared::cone`).
fn cone_of(cross: &super::body::Placed, exports: &[String], base: &[String], prog: &dyn ProgramFields, calls: bool) -> Result<Cone> {
    let f = cross.fields()?;
    let mut answers = world::answers(&f);
    // A callable relation's requests (the spike, `preparation::callable`): answered by calls, as the caller states,
    // in the cone where the cross-file part does not ask them itself (`calls`).
    for &(req, by) in f.answers().iter().filter(|_| calls) {
        let (req, by) = (cross.v.rel_name(req), cross.v.rel_name(by));
        if req.ends_with(preparation::callable::REQUEST) && f.derives(req) {
            answers.entry(req.to_owned()).or_default().push(by.to_owned());
        }
    }
    if answers.is_empty() {
        return Err(Error::Plan("a program that reads the file system makes no request in its cross-file part".to_owned()));
    }
    // A constant of the run (an earlier phase's export, the observer's facts) is one set of rows for the run, not
    // a document's: the cone reads it as it is bound, and a load does not answer it.
    let cone = crate::code_rule_dsl::logic::answers::cone(cross, answers.keys().map(String::as_str));
    let v: &crate::code_rule_dsl::logic::program_image::Version = &cross.v;
    let per_file: BTreeSet<String> = cross
        .rules()
        .filter(|r| cone.contains(v.rel_name(r.head().rel())))
        .flat_map(|r| r.reads())
        .map(|a| v.rel_name(a.rel()).to_owned())
        .filter(|r| {
            (exports.contains(r) || base.contains(r))
                && !answers.values().flatten().any(|answer| answer == r)
                && !crate::code_rule_dsl::typing::file_local::run_constant(prog, r)
        })
        .collect();
    if let Some(base) = per_file.iter().find(|r| base.contains(*r)) {
        let rule = cross.rules().find(|r| cone.contains(v.rel_name(r.head().rel())) && r.reads().any(|a| v.rel_name(a.rel()) == base.as_str())).map(|r| v.show_rule(r)).unwrap_or_default();
        return Err(Error::Plan(format!("the cone of requests reads base relation {base}: a load answers exports only (decision 0065 §2a); in `{rule}`")));
    }
    if let Some(produced) = answers.get_mut(world::LOAD) {
        produced.extend(per_file);
    }
    let gated = crate::code_rule_dsl::logic::answers::gate(cross, &answers).map_err(Error::Plan)?;
    let whole = super::body::Placed::whole(gated);
    let mut parts = crate::code_rule_dsl::logic::answers::split(&whole).expect("the program has answers");
    // Git answers start empty and are produced by the fixpoint. Unlike a
    // document load's exports, they have no caller-supplied seed rows.
    parts.load_inputs.retain(|rel| !matches!(rel.as_str(), "git_view_revision_of" | "git_revision_of" | "git_object_of" | git_content::ANSWER | "git_inventory_child_of" | analysis_history::ANSWER));
    // The rest reads the answers as inputs: the runner binds what it gave.
    for rel in answers.values().flatten().filter(|r| !exports.contains(r)) {
        if !parts.rest_inputs.contains(rel) {
            parts.rest_inputs.push(rel.clone());
        }
    }
    let (load, rest) = parts.parts(&whole.v).map_err(Error::Plan)?;
    // A callable the rest asks itself (`calls` off) keeps its request's answers declared there: the gate and the split
    // are of the file reads' requests alone.
    let callable: Vec<(String, String)> = f
        .answers()
        .iter()
        .map(|&(req, by)| (cross.v.rel_name(req).to_owned(), cross.v.rel_name(by).to_owned()))
        .filter(|(req, _)| !calls && req.ends_with(preparation::callable::REQUEST) && f.derives(req))
        .collect();
    let rest = if callable.is_empty() {
        rest
    } else {
        let mut kept: BTreeMap<String, Vec<String>> = ProgramFields::answers(&*rest);
        for (req, by) in callable {
            let produced = kept.entry(req).or_default();
            if !produced.contains(&by) {
                produced.push(by);
            }
        }
        let mut b = crate::code_rule_dsl::logic::program_image::Builder::on(&rest);
        b.fields().set_answers(&kept);
        b.finish_overlay().map_err(Error::Plan)?
    };
    crate::code_rule_dsl::logic::profile::decision("requests (decision 0065 §2a)", || {
        let gates = super::body::Placed::whole(load.clone()).fields().map_or(0, |f| f.gates().len());
        format!(
            "{} rules make and answer requests inside one fixpoint ({gates} gated negations), before the rest of the cross-file part; answers: {}",
            load.size(),
            answers.iter().map(|(r, p)| format!("{r} → {}", p.join(", "))).collect::<Vec<_>>().join("; ")
        )
    });
    Ok(Cone { load, reads: parts.reads, rest })
}

/// `part` with its qualifiers edited by `edit` (given its rules' heads): on its version (an overlay of that field,
/// decision 0244).
fn qualify(part: &mut lower::Lowered, edit: impl FnOnce(&BTreeSet<String>, &mut BTreeMap<String, BTreeSet<String>>)) -> Result<()> {
    {
        let v = part.version.clone();
        let about = crate::code_rule_dsl::logic::program_image::manager::analysis::<crate::code_rule_dsl::logic::program_image::About>(&v).expect("a version's about rows are read");
        let mut qualifiers: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (r, w) in &about.qualifiers {
            qualifiers.entry(v.text(*r).to_owned()).or_default().insert(v.text(*w).to_owned());
        }
        let heads: BTreeSet<String> = v.rules().map(|r| v.rel_name(r.head().rel()).to_owned()).collect();
        edit(&heads, &mut qualifiers);
        let words: Vec<(&str, &str)> = qualifiers.iter().flat_map(|(r, ws)| ws.iter().map(move |w| (r.as_str(), w.as_str()))).collect();
        let made = set_qualifiers(&v, &words).map_err(Error::Plan)?;
        part.version = made;
        Ok(())
    }
}

/// `v` with its qualifiers `words` (`passes::SetQualifiers`): an overlay of that field, never folded.
fn set_qualifiers(v: &Arc<crate::code_rule_dsl::logic::program_image::Version>, words: &[(&str, &str)]) -> std::result::Result<Arc<crate::code_rule_dsl::logic::program_image::Version>, String> {
    use crate::code_rule_dsl::logic::program_image::{manager::Pipeline, passes::SetQualifiers};
    let mut p = Pipeline::new("qualify", v.clone());
    p.program(&mut SetQualifiers(words));
    Ok(p.finish()?.0)
}

/// `maintained_cross(cross)`, made once for a prepared program (`Prepared::maintained`) and shared: made again only
/// for another part than the one kept (another digest) or other settings, and then not kept.
fn maintained_cross_of(slot: &std::sync::OnceLock<(MaintainedOf, lower::Lowered)>, cross: &lower::Lowered) -> Result<lower::Lowered> {
    let settings = [std::env::var("RERAIL_SESSION_INLINE").is_ok_and(|v| v == "on"), maintain::levels_wanted()];
    let digest = cross.digest()?;
    if let Some((of, made)) = slot.get() {
        if *of == (digest, settings) {
            return Ok(made.clone());
        }
        return maintained_cross(cross);
    }
    let made = maintained_cross(cross)?;
    Ok(slot.get_or_init(|| ((digest, settings), made)).1.clone())
}

/// The cross-file part as a run that keeps it maintains it (decision 0077): each derived relation stored, not
/// inlined (decision 0099), so the next run has its old rows, unless the program declares it `inline`
/// (`RERAIL_SESSION_INLINE=on` inlines as a full run does); its recursive relations with their levels where wanted
/// (decision 0090). No rule's derivations are kept (decision 0364: counting and its support relations are gone).
/// Made where a run first needs it: the kept inputs' key at the waves' end (decision 0117 step 1), else the cross
/// part.
///
/// The qualifiers are set on the cross part's own heads (`qualify`), on its version, copying no tree.
fn maintained_cross(cross: &lower::Lowered) -> Result<lower::Lowered> {
    let inline_too = std::env::var("RERAIL_SESSION_INLINE").is_ok_and(|v| v == "on");
    // Read from the part's version, not its tree.
    let (declared_inline, heads) = {
        let p = cross.placed()?;
        let f = p.fields()?;
        let declared_inline: BTreeSet<String> = f.decls_by_name().into_iter().map(|(r, _)| r).filter(|r| f.qualified(r, "inline")).map(String::from).collect();
        (declared_inline, p.v.rules().map(|r| p.v.rel_name(r.head().rel()).to_owned()).collect::<BTreeSet<String>>())
    };
    let levels = maintain::levels_wanted();
    let mut stored = cross.clone();
    qualify(&mut stored, |_, qualifiers| {
        for rel in heads {
            if levels {
                qualifiers.entry(rel.clone()).or_default().insert("levels".to_owned());
            }
            if !inline_too && !declared_inline.contains(rel.as_str()) {
                qualifiers.entry(rel).or_default().insert("no_inline".to_owned());
            }
        }
    })?;
    if crate::code_rule_dsl::logic::version_trace::on() {
        crate::code_rule_dsl::logic::version_trace::note("session.maintained", &cross.version, &stored.version);
    }
    Ok(stored)
}

/// An input's change by owner (decision 0117 step 2, `patch_owners`): each changed owner's rows now, the rows the
/// input gained and lost as a set (`r__plus`, `r__minus`), and its digests by owner and digest after it (`None`, the
/// kept ones, when no owner's rows changed). The rows gained and lost are named where they lie (0364 R2): `plus`
/// by their places in `changed`'s rows, one after another (the layered input's appended rows), `minus` by their
/// places in the kept rows. Neither is copied.
struct OwnerPatch {
    changed: Vec<(i64, Vec<Vector<i64>>)>,
    plus: Vector<u32>,
    minus: Vector<u32>,
    docs: Option<retain::Docs>,
    digest: u64,
    /// Measured (`RERAIL_STATS_KEEP_TRACE`): the owners read, the kept rows read, the owners found unchanged.
    read: (usize, usize, usize),
}

/// Decision 0117 step 2: input `rel` after an edit, from its kept rows `kept` (each owner's a range, owner by
/// column `g`), the changed files' old entries' rows (`old`, one list a file) and this run's rows of them (`new`),
/// each list flat, the input's width a row, read where they lie: only a changed owner's rows are made rows of their
/// own (`OwnerPatch::changed`). On callreal's one-file edit each row was a vector of its own first, cloned into sets,
/// 90 ms of the edit's samples.
/// Only the owners those rows name are read. An input is an export (the base relations are read off the corpus
/// batch, decision 0458), which holds each row once: an owner's rows are this run's if a changed file holds it now;
/// else its kept rows while another file holds it (a value document: the keeper's `holders`), else none. A value
/// document's rows are the same in every file that holds it, which is checked.
/// `Err` when the kept rows do not hold what the old entries say (the run then decodes its hits whole).
/// `rebuilt`: the owners whose rows this run holds whole (rebuilt before the waves from the entries that hold them):
/// their rows are this run's. `hit`: whether a document is a memo hit's, not evaluated: a hit's document, or a value
/// document, that this run's rows name and no changed file's old ones keeps its kept rows with this run's (another
/// file's rows of it).
#[allow(clippy::too_many_arguments)]
fn patch_owners(rel: &str, kept: &retain::KeptInput, g: usize, holders: &rustc_hash::FxHashMap<i64, i64>, evaluated: &BTreeSet<i64>, old: &[&[i64]], new: &[i64], cells: &super::Cells, rebuilt: Option<&rustc_hash::FxHashSet<i64>>, hit: &dyn Fn(i64) -> bool) -> std::result::Result<OwnerPatch, String> {
    use rustc_hash::FxHashMap;
    let width = kept.source.columns().len();
    let values = crate::code_rule_dsl::facts::vtab::syntax::HIDDEN_KEYS as i64;
    // A string's rows (`memo::Owner::Text`): its owner is the string, held once by each file whose text holds it, never
    // a document evaluated.
    let text = matches!(memo::owner(rel), memo::Owner::Text(_));
    if width == 0 {
        // A relation of no columns is its rows' count (`write_kept`): none of its rows names an owner.
        return if old.iter().all(|v| v.is_empty()) && new.is_empty() { Ok(OwnerPatch { changed: Vec::new(), plus: rerail_blocks::vector::Vector::new(), minus: rerail_blocks::vector::Vector::new(), docs: None, digest: kept.digest, read: (0, 0, 0) }) } else { Err(format!("{rel}: a relation of no columns changed")) };
    }
    if old.iter().any(|v| !v.len().is_multiple_of(width)) || !new.len().is_multiple_of(width) {
        return Err(format!("{rel}: rows not {width} wide"));
    }
    let mut by_old: BTreeMap<i64, Vec<Vec<&[i64]>>> = BTreeMap::new();
    for rows in old {
        let mut per: FxHashMap<i64, Vec<&[i64]>> = FxHashMap::default();
        for r in rows.chunks_exact(width) {
            per.entry(retain::owner_of(r, g)).or_default().push(r);
        }
        for (o, rows) in per {
            by_old.entry(o).or_default().push(rows);
        }
    }
    let mut by_new: BTreeMap<i64, Vec<&[i64]>> = BTreeMap::new();
    for r in new.chunks_exact(width) {
        by_new.entry(retain::owner_of(r, g)).or_default().push(r);
    }
    // Every owner a changed file's old rows or this run's name, and every evaluated document the kept rows hold: an
    // evaluated file that has no rows of this input now has its kept ones removed.
    // The evaluated documents the kept rows hold: from the smaller side (an input keeps a few owners, or many).
    let mut touched: BTreeSet<i64> = by_old.keys().chain(by_new.keys()).chain(rebuilt.into_iter().flatten()).copied().collect();
    // The kept layout is read only where an owner may be touched: a rule edit evaluates none (Q91).
    if !evaluated.is_empty() {
        let ranges = kept.ranges()?;
        if ranges.len() < evaluated.len() {
            touched.extend(ranges.keys().copied().filter(|o| evaluated.contains(o)));
        } else {
            touched.extend(evaluated.iter().copied().filter(|o| ranges.contains_key(o)));
        }
    }
    if touched.is_empty() {
        return Ok(OwnerPatch { changed: Vec::new(), plus: rerail_blocks::vector::Vector::new(), minus: rerail_blocks::vector::Vector::new(), docs: None, digest: kept.digest, read: (0, 0, 0) });
    }
    let (kept_docs, kept_ranges) = (kept.docs()?, kept.ranges()?);
    let all: Vector<usize> = (0..width).collect();
    let mut docs: Option<retain::Docs> = None;
    let (mut changed, mut plus, mut minus) = (Vec::new(), Vector::new(), Vector::new());
    fn set<'a>(rows: &[&'a [i64]]) -> BTreeSet<&'a [i64]> {
        rows.iter().copied().collect()
    }
    let mut read = (0usize, 0usize, 0usize);
    // The rows of `changed` so far: where the next changed owner's rows start among the appended ones.
    let mut appended = 0u32;
    // An owner's kept rows, read into this one buffer (`was_flat`) a row after another.
    let mut was_flat: Vec<i64> = Vec::new();
    let mut row = rerail_blocks::vector![0i64; width];
    for o in touched {
        // A real document evaluated this run, which no changed file's old entry names: its rows are this run's
        // (below), so when they are its kept digest's it is unchanged, and its kept rows are not read (Q20: read,
        // copied and sorted for every evaluated owner of every input, 84 G of an edit on ep2).
        // An export's real document is held once: its rows are the set of this run's, so the same test reads their
        // distinct rows.
        let real = o < values && !text && !by_old.contains_key(&o);
        if real {
            let rows = by_new.get(&o).map_or(&[][..], |v| v.as_slice());
            let distinct: rustc_hash::FxHashSet<&[i64]> = rows.iter().copied().collect();
            let (sum, n) = (distinct.iter().map(|r| cells.row(r)).fold(0u64, u64::wrapping_add), distinct.len());
            if kept_docs.get(&o) == (n > 0).then_some((sum, n as u64)) {
                by_new.remove(&o);
                continue;
            }
        }
        // Read (`RERAIL_STATS_KEEP_TRACE`): an owner found unchanged above reads no kept rows and is not counted.
        read.0 += 1;
        read.1 += kept_ranges.get(&o).map_or(0, |r| r.1 as usize);
        // The owner's kept rows, checked against its digest: the only kept rows the edit reads.
        let was_at = kept_ranges.get(&o).map_or(0, |r| r.0);
        was_flat.clear();
        if let Some(&(start, n)) = kept_ranges.get(&o) {
            for r in start..start + n {
                kept.source.row_at(r as usize, &all, &mut row);
                was_flat.extend_from_slice(&row);
            }
            let sum = cells.rows(&was_flat).into_iter().fold(0u64, u64::wrapping_add);
            if kept_docs.get(&o) != Some((sum, n as u64)) {
                return Err(format!("{rel}: owner {o}'s kept rows are not its digest's"));
            }
        }
        let was: Vec<&[i64]> = was_flat.chunks_exact(width).collect();
        let old_rows = by_old.remove(&o).unwrap_or_default();
        let new_rows = by_new.remove(&o);
        let now: Vec<&[i64]> = if rebuilt.is_some_and(|r| r.contains(&o)) {
            new_rows.map(|rows| set(&rows).into_iter().collect()).unwrap_or_default()
        } else if !text && old_rows.is_empty() && (o >= values || hit(o)) {
            // Another file's rows of a document no file changed: with its kept ones.
            let mut all = set(&was);
            all.extend(new_rows.into_iter().flatten());
            all.into_iter().collect()
        } else {
            let kept_set = set(&was);
            if let Some(rows) = old_rows.iter().find(|rows| set(rows) != kept_set) {
                let old = set(rows);
                return Err(format!(
                    "{rel}: owner {o}'s kept rows are not a changed file's old ones ({} kept, {} old; kept alone {:?}, old alone {:?})",
                    kept_set.len(), old.len(), kept_set.difference(&old).next(), old.difference(&kept_set).next()
                ));
            }
            let held = if o >= values { holders.get(&o).copied().unwrap_or(0) } else { i64::from(new_rows.is_some()) };
            match (held > 0, new_rows) {
                (false, _) => Vec::new(),
                (true, Some(rows)) => {
                    let rows: Vec<&[i64]> = set(&rows).into_iter().collect();
                    // A value document's rows are its key's (its text, parsed): the same in every file that
                    // holds it, so rows kept of it that differ are another run's mistake.
                    if o >= values && !kept_set.is_empty() && rows.iter().ne(kept_set.iter()) {
                        return Err(format!("{rel}: value document {o}'s rows differ between the files that hold it"));
                    }
                    rows
                }
                (true, None) if !was.is_empty() => {
                    let mut was = was.clone();
                    was.sort_unstable();
                    was
                }
                (true, None) => return Err(format!("{rel}: value document {o} is held, but no rows of it are")),
            }
        };
        let was_sorted = {
            let mut w = was.clone();
            w.sort_unstable();
            w
        };
        if now == was_sorted {
            read.2 += 1;
            continue;
        }
        let (a, b) = (set(&was), set(&now));
        // Each row once, at its first place.
        let mut once: rustc_hash::FxHashSet<&[i64]> = Default::default();
        minus.extend(was.iter().enumerate().filter(|(_, r)| !b.contains(*r) && once.insert(r)).map(|(i, _)| was_at + i as u32));
        once.clear();
        plus.extend(now.iter().enumerate().filter(|(_, r)| !a.contains(*r) && once.insert(r)).map(|(i, _)| appended + i as u32));
        appended += now.len() as u32;
        // This run's documents over the kept ones, none of those read into a table of its own (decision 0353 step 8).
        let d = docs.get_or_insert_with(|| retain::Docs::over(Arc::clone(kept_docs)));
        d.set(o, (!now.is_empty()).then(|| (cells.rows(&now.concat()).into_iter().fold(0u64, u64::wrapping_add), now.len() as u64)));
        changed.push((o, now.iter().map(|r| Vector::from(*r)).collect()));
    }
    let digest = docs.as_ref().map_or(kept.digest, retain::Docs::digest);
    Ok(OwnerPatch { changed, plus, minus, docs, digest, read })
}

/// Keeps `once` for `key` where no earlier chunk's is kept: the earliest chunk's stands, whichever finished first.
fn once_keep<K: std::hash::Hash + Eq, T>(map: &mut HashMap<K, Once<T>>, key: K, once: Once<T>) {
    match map.get(&key) {
        Some(o) if o.0 <= once.0 => {}
        _ => {
            map.insert(key, once);
        }
    }
}


/// A version of a base relation's rows, each as its hash with its row, sorted (decision 0458's versions): its rows
/// compared with another version's where they lie, each read once to hash, a hash's rows read again only to tell two
/// of them apart. Nothing of a row is copied.
struct RowHashes(Vec<(u64, u32)>);

impl RowHashes {
    fn of(s: &dyn crate::code_rule_dsl::facts::vtab::Source, width: usize) -> RowHashes {
        let mut h: Vec<(u64, u32)> = (0..s.len() as u32).map(|r| (row_hash(s, r, width), r)).collect();
        h.sort_unstable();
        RowHashes(h)
    }

    /// Whether this version (rows of `s`) holds row `r` of `x`.
    fn holds(&self, s: &dyn crate::code_rule_dsl::facts::vtab::Source, x: &dyn crate::code_rule_dsl::facts::vtab::Source, r: u32, width: usize) -> bool {
        let h = row_hash(x, r, width);
        let from = self.0.partition_point(|&(k, _)| k < h);
        self.0[from..].iter().take_while(|&&(k, _)| k == h).any(|&(_, o)| (0..width).all(|c| s.value(o as usize, c) == x.value(r as usize, c)))
    }

    /// The rows of each of two versions (`a`, `b`, each its rows' source and hashes) that the other does not hold, each
    /// in row order: one merge of their hashes, a row of one compared with the other's rows of its hash only.
    fn apart(a: Option<(&dyn crate::code_rule_dsl::facts::vtab::Source, &RowHashes)>, b: Option<(&dyn crate::code_rule_dsl::facts::vtab::Source, &RowHashes)>, width: usize) -> (Vector<u32>, Vector<u32>) {
        let all = |v: Option<(&dyn crate::code_rule_dsl::facts::vtab::Source, &RowHashes)>| -> Vec<u32> { v.map_or_else(Vec::new, |(_, h)| h.0.iter().map(|&(_, r)| r).collect()) };
        let (mut only_a, mut only_b) = match (a, b) {
            (Some((sa, ha)), Some((sb, hb))) => {
                let (mut only_a, mut only_b) = (Vec::new(), Vec::new());
                let (mut i, mut j) = (0, 0);
                let mut compared = 0;
                while i < ha.0.len() || j < hb.0.len() {
                    let h = match (ha.0.get(i), hb.0.get(j)) {
                        (Some(&(x, _)), Some(&(y, _))) => x.min(y),
                        (Some(&(x, _)), None) => x,
                        (None, Some(&(y, _))) => y,
                        (None, None) => break,
                    };
                    let ga = i + ha.0[i..].iter().take_while(|&&(k, _)| k == h).count();
                    let gb = j + hb.0[j..].iter().take_while(|&&(k, _)| k == h).count();
                    let mut held_b = vec![false; gb - j];
                    for &(_, r) in &ha.0[i..ga] {
                        let mut held = false;
                        for (q, &(_, o)) in hb.0[j..gb].iter().enumerate() {
                            compared += 1;
                            if (0..width).all(|c| sa.value(r as usize, c) == sb.value(o as usize, c)) {
                                held = true;
                                held_b[q] = true;
                            }
                        }
                        if !held {
                            only_a.push(r);
                        }
                    }
                    only_b.extend(hb.0[j..gb].iter().zip(&held_b).filter(|&(_, &h)| !h).map(|(&(_, o), _)| o));
                    (i, j) = (ga, gb);
                }
                crate::code_rule_dsl::prof::count("logic.base_versions_rows", (ha.0.len() + hb.0.len()) as _);
                crate::code_rule_dsl::prof::count("logic.base_versions_rows_compared", compared);
                (only_a, only_b)
            }
            _ => (all(a), all(b)),
        };
        only_a.sort_unstable();
        only_b.sort_unstable();
        (only_a.into_iter().collect(), only_b.into_iter().collect())
    }
}

/// Row `r` of `s`'s hash over its first `width` columns.
fn row_hash(s: &dyn crate::code_rule_dsl::facts::vtab::Source, r: u32, width: usize) -> u64 {
    use std::hash::Hasher as _;
    let mut h = rustc_hash::FxHasher::default();
    for c in 0..width {
        h.write_i64(s.value(r as usize, c));
    }
    h.finish()
}

/// A memo entry's rows of export `rel` (`values`, row-major, `width` each, `inserted` of them new to the export)
/// added to `measured`'s columns of it, for its statistics to be measured once over a batch (`Totals::add_rows`):
/// scratch on the path that measures, dropped once measured.
fn gather_measured(measured: &mut BTreeMap<String, (usize, Vec<Vector<i64>>)>, rel: &str, width: usize, values: &[i64], inserted: usize) {
    let (n, cols) = measured.entry(rel.to_owned()).or_insert_with(|| (0, (0..width).map(|_| Vector::new()).collect()));
    *n += inserted;
    for row in values.chunks_exact(width.max(1)) {
        // A measurement's scratch columns, dropped once measured.
        for (c, v) in row.iter().enumerate() {
            cols[c].push(*v);
        }
    }
}

/// A cone an executor makes in a program (`swap_cones`).
#[derive(Clone, Debug)]
pub struct Swapped {
    pub executor: &'static str,
    /// The cone's relations no longer made.
    pub dropped: Vec<String>,
    /// Its exits made as rows, each a form.
    pub rows: Vec<String>,
    /// Its exits read only by the executors that call it, by value.
    pub by_value: Vec<String>,
}

/// `v` with each cone a registered executor makes (decision 0766) read from it: matched by key, those with no calls
/// first, each matched cone's exits then inputs of the cones matched after it. A matched cone's relations lose their
/// rules but for its exits that a rule left reads, or that leave the program: each of those is a form
/// (`.form EXIT cone.NAME.EXIT reads …`, made one by the Forms pass). `None` where none matched, or under
/// `RERAIL_CONES=rules`.
pub fn swap_cones(v: &Arc<crate::code_rule_dsl::logic::program_image::Version>) -> Result<Option<(Arc<crate::code_rule_dsl::logic::program_image::Version>, Vec<Swapped>)>> {
    use crate::code_rule_dsl::facts::vtab::syntax::cones as exec;
    use crate::code_rule_dsl::logic::program_image::{RelId, cones};
    if crate::code_rule_dsl::logic::profile::var("RERAIL_CONES").is_ok_and(|m| m == "rules") {
        return Ok(None);
    }
    let mut all = exec::executors();
    if all.is_empty() {
        return Ok(None);
    }
    // Callees before their callers, and an executor that reads another's exits after it: a callee's exits are its
    // callers' inputs, and an exit read as rows is a base of its reader's cone. Matched the other way, the reader's cone
    // took the rules that read the exits, and the maker's cone, found from what reads them, lost them (python.links,
    // matched before python.refs, left python.refs' per-file exits' rules in the program).
    let after = |e: &dyn exec::Executor, f: &dyn exec::Executor| e.calls().contains(&f.name()) || f.exits().iter().any(|(x, _)| e.reads().contains(x));
    let mut ordered: Vec<&'static dyn exec::Executor> = Vec::with_capacity(all.len());
    while !all.is_empty() {
        let at = all.iter().position(|e| !all.iter().any(|f| f.name() != e.name() && after(*e, *f))).ok_or_else(|| Error::Plan(format!("cone executors read each other's exits in a cycle: {}", all.iter().map(|e| e.name()).collect::<Vec<_>>().join(", "))))?;
        ordered.push(all.remove(at));
    }
    let all = ordered;
    let about = crate::code_rule_dsl::logic::program_image::About::of(v);
    let mut taken: std::collections::BTreeSet<RelId> = Default::default();
    let mut matched: Vec<(&'static dyn exec::Executor, cones::Cone, Vec<(&'static str, String)>)> = Vec::new();
    for e in all {
        if e.calls().iter().any(|c| !matched.iter().any(|(m, _, _)| m.name() == *c)) {
            continue;
        }
        // What it reads as rows is an input of its cone, made by rules (or another executor) outside it.
        // So is what it answers from the tape.
        // But a read this program derives from the executor's own relations (`rf_module_alias`, made across files from
        // python.refs' `rf_member_import` in the stage that makes it) is no input here: it reads the cone. Cut there, the
        // exits it reads looked unread, and the cone took their inputs in and dropped their rules.
        let own: std::collections::BTreeSet<RelId> = e.relations().iter().filter_map(|(n, _)| v.find(n).and_then(|a| v.rel_of(a))).collect();
        let parsed_id = v.find("parsed").and_then(|a| v.rel_of(a));
        let mut downstream: std::collections::BTreeSet<RelId> = std::collections::BTreeSet::new();
        loop {
            let mut more: Vec<RelId> = v.rules().filter(|r| !downstream.contains(&r.head().rel()) && !own.contains(&r.head().rel()) && r.reads().any(|a| own.contains(&a.rel()) || downstream.contains(&a.rel()))).map(|r| r.head().rel()).collect();
            // A rule downstream of the executor that asks `parsed(...)` puts every tape-reading relation and `parsed`'s
            // readers (`ann_host`, ...) into one recursive stratum with the request (`answers::gate`), where a Rust
            // form may not run (decision 0766 / `plan.rs`).
            if let Some(pid) = parsed_id
                && !downstream.contains(&pid)
                && v.rules().any(|r| r.reads().any(|a| a.rel() == pid) && r.reads().any(|a| own.contains(&a.rel()) || downstream.contains(&a.rel())))
            {
                more.push(pid);
            }
            if more.is_empty() {
                break;
            }
            downstream.extend(more);
        }
        if !e.cross() && parsed_id.is_some_and(|pid| downstream.contains(&pid)) {
            crate::code_rule_dsl::logic::profile::decision("cones run by their rules", || format!("{}: downstream asks parsed(...) (recursive guest stratum)", e.name()));
            continue;
        }
        let reads_as_rows: std::collections::BTreeSet<RelId> = e.reads().iter().chain(e.tape()).filter_map(|n| v.find(n).and_then(|a| v.rel_of(a))).filter(|r| !downstream.contains(r)).collect();
        // A read of the executor's the program derives from its relations leaves the cone, as an output does: never in
        // it. (Only those: a dead relation reading its internals, taken for leaving, would push them out of the cone.)
        let read_downstream: std::collections::BTreeSet<RelId> = e.reads().iter().filter_map(|n| v.find(n).and_then(|a| v.rel_of(a))).filter(|r| downstream.contains(r)).collect();
        let g = cones::Graph::taking_named(v, &about, &|r| read_downstream.contains(&r), &|_| None, &|r| taken.contains(&r) || reads_as_rows.contains(&r), &|n| e.reads().contains(&n)).map_err(|e| Error::Plan(format!("the cones: {e}")))?;
        let exits: Vec<RelId> = e.exits().iter().filter_map(|(n, _)| g.rel(n)).filter(|r| g.derived(*r)).collect();
        if exits.is_empty() {
            continue;
        }
        // No live cone: its exits are read by nothing that runs, so nothing is made either way.
        let Some(cone) = g.cone_of(&exits) else { continue };
        // Its relations must be the executor's, each with the executor's rules: a stage cut from the program holds
        // some of them (decision 0766).
        let table = e.relations();
        let off: Vec<String> = cone
            .relations
            .iter()
            .filter_map(|r| {
                // By content: a relation a merge of identical relations renamed (`rf_start` as `start`) is the same one.
                let (n, d) = (g.name(*r), g.digest(*r));
                if table.iter().any(|(_, k)| *k == d) {
                    return None;
                }
                match table.iter().find(|(x, _)| *x == n) {
                    Some(_) => Some(format!("{n} (other rules)")),
                    None => Some(format!("{n} (not the executor's)")),
                }
            })
            .collect();
        if !off.is_empty() {
            crate::code_rule_dsl::logic::profile::decision("cones run by their rules", || format!("{}: {}", e.name(), off.join(", ")));
            // Where RERAIL_CONES_REPORT names a file, the cone as the program has it: the relations the executor does
            // not make, its relations' digests (to pin an executor's), its inputs, and its rules.
            if let Ok(to) = crate::code_rule_dsl::logic::profile::var("RERAIL_CONES_REPORT") {
                let names = |rs: &[RelId]| rs.iter().map(|r| g.name(*r)).collect::<Vec<_>>().join(" ");
                let mut text = format!("# executor {}: the program's cone holds relations it does not make: {}\nexits: {}\ninputs: {}\nbases: {}\n", e.name(), off.join(", "), names(&cone.exits), names(&cone.inputs), names(&cone.bases));
                for r in &cone.relations {
                    text.push_str(&format!("pin (\"{}\", 0x{:016x}),\n", g.name(*r), g.digest(*r)));
                }
                for r in &cone.inputs {
                    text.push_str(&format!("input (\"{}\", 0x{:016x}),\n", g.name(*r), g.digest(*r)));
                }
                for r in v.rules().filter(|r| cone.relations.binary_search(&r.head().rel()).is_ok()) {
                    text.push_str(&v.show_rule(r));
                    text.push('\n');
                }
                use std::io::Write as _;
                std::fs::OpenOptions::new().create(true).append(true).open(&to).and_then(|mut f| f.write_all(text.as_bytes())).map_err(|e| Error::Plan(format!("{to}: {e}")))?;
            }
            continue;
        }
        // The reads its cone here reaches, with those of the executors it calls: each by its own name, or by a
        // stage's copy of it (`staged_…__NAME`), among the cones' inputs and bases. One no cone reaches is not read
        // (`ExecCall::read_opt`): what reads it is not made here.
        let mut reach: std::collections::BTreeSet<String> = cone.inputs.iter().chain(&cone.bases).map(|r| g.name(*r).to_owned()).collect();
        // An input that is one of the executor's own relations (by content: a program that reads it outside the cone
        // keeps its rules, `rf_link` and `rf_edge` where the reference stages' test reads them) it makes all the same,
        // from its own reads: the relations that input's rules read, to their bases, are reached too. Else it is made
        // with those reads missing (python.links with no `rf_named_sym`: no edge).
        let mut up: std::collections::BTreeSet<RelId> = std::collections::BTreeSet::new();
        let mut todo: Vec<RelId> = cone.inputs.iter().copied().filter(|r| table.iter().any(|(_, k)| *k == g.digest(*r))).collect();
        while let Some(r) = todo.pop() {
            for x in v.rules().filter(|x| x.head().rel() == r) {
                for a in x.reads() {
                    if up.insert(a.rel()) {
                        todo.push(a.rel());
                    }
                }
            }
        }
        reach.extend(up.iter().map(|r| v.rel_name(*r).to_owned()));
        let mut callees: Vec<&str> = e.calls().to_vec();
        while let Some(c) = callees.pop() {
            if let Some((ce, _, cr)) = matched.iter().find(|(m, _, _)| m.name() == c) {
                reach.extend(cr.iter().map(|(_, p)| p.clone()));
                callees.extend(ce.calls());
            }
        }
        let mut reads: Vec<(&'static str, String)> = Vec::new();
        for n in exec::all_reads(e).map_err(Error::Plan)? {
            let staged = format!("__{n}");
            if let Some(p) = reach.iter().find(|p| p.as_str() == n).or_else(|| reach.iter().find(|p| p.starts_with("staged_") && p.ends_with(&staged))) {
                reads.push((n, p.clone()));
            } else if let Some(r) = v.find(n).and_then(|a| v.rel_of(a)).filter(|r| !v.rules().any(|x| x.head().rel() == *r)) {
                // A base relation the program holds, which no exit made here needs, given all the same: a stage that
                // makes part of the cone then makes the value every stage reads (`cones::held`), with each read it has.
                reads.push((n, v.rel_name(r).to_owned()));
            }
        }
        // Where RERAIL_CONES_REPORT names a file, a matched cone's relations and rules too, to compare a program's with
        // another's (the digests are of these texts).
        if let Ok(to) = crate::code_rule_dsl::logic::profile::var("RERAIL_CONES_REPORT") {
            let names = |rs: &[RelId]| rs.iter().map(|r| g.name(*r)).collect::<Vec<_>>().join(" ");
            let mut text = format!("# matched executor {}\nexits: {}\ninputs: {}\nbases: {}\nreads: {}\n", e.name(), names(&cone.exits), names(&cone.inputs), names(&cone.bases), reads.iter().map(|(n, p)| format!("{n}={p}")).collect::<Vec<_>>().join(" "));
            for r in &cone.relations {
                text.push_str(&format!("pin (\"{}\", 0x{:016x}),\n", g.name(*r), g.digest(*r)));
            }
            for r in &cone.inputs {
                text.push_str(&format!("input (\"{}\", 0x{:016x}),\n", g.name(*r), g.digest(*r)));
            }
            // Each of its reads the program holds: by rules, as a base, or downstream of the executor's relations.
            for n in e.reads() {
                let held = v.find(n).and_then(|a| v.rel_of(a)).map(|r| if downstream.contains(&r) { "downstream" } else if v.rules().any(|x| x.head().rel() == r) { "derived" } else { "base" });
                text.push_str(&format!("held {n} {}\n", held.unwrap_or("absent")));
            }
            for r in v.rules().filter(|r| cone.relations.binary_search(&r.head().rel()).is_ok()) {
                text.push_str(&v.show_rule(r));
                text.push('\n');
            }
            use std::io::Write as _;
            std::fs::OpenOptions::new().create(true).append(true).open(&to).and_then(|mut f| f.write_all(text.as_bytes())).map_err(|e| Error::Plan(format!("{to}: {e}")))?;
        }
        // An input it does not read is one its exits need and it would not have: the cone is not its to make.
        // One of its own relations (by content) is no read: it makes it itself, though the program, whose other rules
        // read it, makes it too (`start`, merged with python.refs' `rf_start`).
        let unread: Vec<&str> = cone.inputs.iter().filter(|r| !table.iter().any(|(_, k)| *k == g.digest(**r))).map(|r| g.name(*r)).filter(|n| !reads.iter().any(|(_, p)| p == n)).collect();
        if !unread.is_empty() {
            crate::code_rule_dsl::logic::profile::decision("cones run by their rules", || format!("{}: reads {} it does not read", e.name(), unread.join(", ")));
            continue;
        }
        taken.extend(cone.exits.iter().copied());
        matched.push((e, cone, reads));
    }
    if matched.is_empty() {
        return Ok(None);
    }
    // What no rule makes now: every matched cone's relations but its exits.
    let gone: std::collections::BTreeSet<RelId> = matched.iter().flat_map(|(_, c, _)| c.relations.iter().copied().filter(|r| c.exits.binary_search(r).is_err())).collect();
    let outputs: std::collections::BTreeSet<RelId> = v.outputs().filter_map(|a| v.rel_of(a)).collect();
    // An exit is read as rows where a rule outside every matched cone reads it (its own cone's exits' rules are the
    // form's), or it leaves.
    let in_cone: std::collections::BTreeSet<RelId> = gone.iter().chain(&taken).copied().collect();
    let mut read_by_rules: std::collections::BTreeSet<RelId> = Default::default();
    for r in v.rules() {
        if !in_cone.contains(&r.head().rel()) {
            read_by_rules.extend(r.reads().map(|a| a.rel()));
        }
    }
    for n in about.natives.iter().filter(|n| !in_cone.contains(&n.rel)) {
        read_by_rules.extend(n.reads.iter().copied());
    }
    // And where another matched executor's form reads it as rows (python.links reads python.refs' per-file exits): its
    // reads are the program's relations it is given.
    for (_, _, reads) in &matched {
        read_by_rules.extend(reads.iter().filter_map(|(_, p)| v.find(p).and_then(|a| v.rel_of(a))));
    }
    let mut b = crate::code_rule_dsl::logic::program_image::Builder::on(v);
    // A matched cone's relation made by a form of the program's (`.form nameref tape.text …`) is the executor's now:
    // its form goes with its rules.
    let swapped: std::collections::BTreeSet<&str> = gone.iter().chain(&taken).map(|r| v.rel_name(*r)).collect();
    b.fields().retain_settings_with(&|key, text| key != "form" || !text.split_whitespace().next().is_some_and(|r| swapped.contains(r)));
    let mut out = Vec::new();
    let mut drop: std::collections::BTreeSet<RelId> = gone.clone();
    for (e, cone, reads) in &matched {
        let (rows, by_value): (Vec<RelId>, Vec<RelId>) = cone.exits.iter().partition(|r| read_by_rules.contains(r) || outputs.contains(r));
        for r in &rows {
            let name = v.rel_name(*r);
            // The form's args name its reads as the executor does (`ExecCall::read`), its reads as the program does.
            let reads = if reads.is_empty() { String::new() } else { format!(" args {} reads {}", reads.iter().map(|(n, _)| *n).collect::<Vec<_>>().join(" "), reads.iter().map(|(_, p)| p.as_str()).collect::<Vec<_>>().join(" ")) };
            b.fields().add_setting("form", &format!("{name} {}{reads}", exec::form_name(*e, name)));
            // A cross-file executor's exit is the cross part's, as its rules' were (`rf_edge` is declared so): made
            // natively from per-file relations alone, the split would place it in each chunk, over that chunk's files.
            if e.cross() {
                b.fields().add_qualifiers(&[(name, "cross_file")]);
            }
        }
        drop.extend(by_value.iter().copied());
        let names = |rs: &[RelId]| rs.iter().map(|r| v.rel_name(*r).to_owned()).collect::<Vec<_>>();
        let dropped: Vec<RelId> = cone.relations.iter().copied().filter(|r| cone.exits.binary_search(r).is_err()).collect();
        out.push(Swapped { executor: e.name(), dropped: names(&dropped), rows: names(&rows), by_value: names(&by_value) });
    }
    let ids: Vec<_> = v.rules().filter(|r| drop.contains(&r.head().rel())).map(|r| r.id()).collect();
    for id in ids {
        b.remove(id);
    }
    let (now, _) = b.finish().map_err(Error::Plan)?;
    for s in &out {
        crate::code_rule_dsl::logic::profile::decision("cones made by their executors", || format!("{}: {} relations not made, {} exits as rows, {} by value", s.executor, s.dropped.len(), s.rows.len(), s.by_value.len()));
    }
    Ok(Some((now, out)))
}

/// `v` with its cones swapped for their executors (`swap_cones`), in place.
fn state_cones(v: &mut Arc<crate::code_rule_dsl::logic::program_image::Version>) -> Result<()> {
    if let Some((now, _)) = swap_cones(v)? {
        *v = now;
    }
    Ok(())
}

/// The `.references` setting's facts as the run states them (`constants::state_references`), after the capture's
/// program (`cones_captured`): appended to its facts, a row a line.
fn cone_capture_setting(v: &crate::code_rule_dsl::logic::program_image::Version) -> Result<()> {
    use std::io::Write as _;
    let Some(dir) = crate::code_rule_dsl::logic::native::setfix::cone_capture::dir() else { return Ok(()) };
    let mut facts = String::new();
    for f in v.all_facts() {
        let name = v.text(f.name()).to_owned();
        if !crate::code_rule_dsl::logic::rr::lower::findings::REFERENCE_SETTING.contains(&name.as_str()) {
            continue;
        }
        for row in f.rows() {
            let cells: Vec<String> = row
                .map(|c| match c {
                    crate::code_rule_dsl::logic::program_image::Cell::Int(i) => i.to_string(),
                    crate::code_rule_dsl::logic::program_image::Cell::Str(a) => format!("{:?}", v.text(a)),
                    crate::code_rule_dsl::logic::program_image::Cell::Branded(b) => format!("{b:?}"),
                })
                .collect();
            facts.push_str(&format!("{name}\t{}\n", cells.join("\t")));
        }
    }
    let to = std::path::Path::new(&dir).join("facts.tsv");
    if facts.is_empty() || !to.exists() {
        return Ok(());
    }
    std::fs::OpenOptions::new().append(true).open(&to).and_then(|mut f| f.write_all(facts.as_bytes())).map_err(|e| Error::Plan(format!("{}: {e}", to.display())))
}

/// The program's cones (decision 0766), as a table, where RERAIL_CONES_REPORT names a file: the whole program, before
/// the stage cut makes each layer's exports its outputs, each relation's module the library file of the run's
/// programs that declares it (`rr::modules`). Appended, after a line naming its outputs.
fn cones_report(v: &crate::code_rule_dsl::logic::program_image::Version, programs: &[&str]) -> Result<()> {
    if let Some(dir) = crate::code_rule_dsl::logic::native::setfix::cone_capture::dir() {
        cones_captured(v, programs, std::path::Path::new(&dir))?;
    }
    let Ok(to) = crate::code_rule_dsl::logic::profile::var("RERAIL_CONES_REPORT") else { return Ok(()) };
    let (_, _, text) = cones_table(v, programs)?;
    use std::io::Write as _;
    std::fs::OpenOptions::new().create(true).append(true).open(&to).and_then(|mut f| f.write_all(text.as_bytes())).map_err(|e| Error::Plan(format!("{to}: {e}")))
}

/// The cone baseline lab's capture of a program (`RERAIL_CONE_CAPTURE=DIR`, the page "Where order pays", its lab):
/// `cones.tsv`, the cones' table (`cones_table`), and `rules.tsv`, each derived relation's rules as its cone's key
/// reads them (`cones::canonical`), a line each: the relation's name, a tab, the rule. Each program the run plans
/// appends its own, after a line naming its outputs; the rows the run reads and makes are setfix's (`cone_capture`).
fn cones_captured(v: &crate::code_rule_dsl::logic::program_image::Version, programs: &[&str], dir: &std::path::Path) -> Result<()> {
    use std::io::Write as _;
    let (g, _, text) = cones_table(v, programs)?;
    let mut rules = format!("# program: {}\n", v.outputs().map(|a| v.text(a).to_owned()).collect::<Vec<_>>().join(" "));
    for r in g.relations() {
        for rule in g.rules(r) {
            rules.push_str(&format!("{}\t{rule}\n", g.name(r)));
        }
    }
    let append = |name: &str, text: &str| {
        let to = dir.join(name);
        std::fs::create_dir_all(dir).and_then(|_| std::fs::OpenOptions::new().create(true).append(true).open(&to)).and_then(|mut f| f.write_all(text.as_bytes())).map_err(|e| Error::Plan(format!("{}: {e}", to.display())))
    };
    // The program's facts, a row a line: the relation's name, then its cells, a text quoted (`"..."`, as a rule's
    // constant is written), an integer as it is.
    let mut facts = rules.lines().next().map(|l| format!("{l}\n")).unwrap_or_default();
    for f in v.all_facts() {
        let name = v.text(f.name()).to_owned();
        for row in f.rows() {
            let cells: Vec<String> = row
                .map(|c| match c {
                    crate::code_rule_dsl::logic::program_image::Cell::Int(i) => i.to_string(),
                    crate::code_rule_dsl::logic::program_image::Cell::Str(a) => format!("{:?}", v.text(a)),
                    crate::code_rule_dsl::logic::program_image::Cell::Branded(b) => format!("{b:?}"),
                })
                .collect();
            facts.push_str(&format!("{name}\t{}\n", cells.join("\t")));
        }
    }
    // Each text constant of the rules and facts as a kind and as a field of every dialect with a tape tag, a line
    // each: the text, the tag, its kind atom, its field atom (`-` where the dialect has none): the lab gives a constant
    // the one its column's domain and the run's dialect name (`plan::lower`'s `Constants::sym`).
    let mut texts: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for line in rules.lines().skip(1).chain(facts.lines().skip(1)) {
        let mut quoted = false;
        let mut cur = String::new();
        let mut chars = line.chars();
        while let Some(c) = chars.next() {
            match (quoted, c) {
                (false, '"') => quoted = true,
                (true, '\\') => {
                    if let Some(n) = chars.next() {
                        cur.push(n);
                    }
                }
                (true, '"') => {
                    quoted = false;
                    texts.insert(std::mem::take(&mut cur));
                }
                (true, c) => cur.push(c),
                _ => {}
            }
        }
    }
    let mut names = rules.lines().next().map(|l| format!("{l}\n")).unwrap_or_default();
    for d in crate::code_rule_dsl::language::GrammarDialect::all() {
        let Some(tag) = crate::code_rule_dsl::language::tape_tag(*d) else { continue };
        let kinds = d.kinds();
        for s in &texts {
            let kind = kinds.kind_id(s);
            let kind = if kind == 0 { "-".to_owned() } else { crate::code_rule_dsl::facts::core::kind_atom(tag, kind).to_string() };
            let field = kinds.field_id(s).map_or("-".to_owned(), |f| crate::code_rule_dsl::facts::vtab::syntax::field_atom(tag, f).to_string());
            if kind != "-" || field != "-" {
                names.push_str(&format!("{s}\t{tag}\t{kind}\t{field}\n"));
            }
        }
    }
    append("cones.tsv", &text)?;
    append("names.tsv", &names)?;
    append("facts.tsv", &facts)?;
    append("rules.tsv", &rules)
}

/// The program's cones (`cones_report`): its graph, its cones, and their table after a line naming its outputs and one
/// naming each module.
pub fn cones_table(v: &crate::code_rule_dsl::logic::program_image::Version, programs: &[&str]) -> Result<(crate::code_rule_dsl::logic::program_image::cones::Graph, crate::code_rule_dsl::logic::program_image::cones::Cones, String)> {
    use crate::code_rule_dsl::logic::program_image::cones;
    let mut module: HashMap<String, usize> = HashMap::new();
    let mut files: Vec<std::path::PathBuf> = Vec::new();
    for text in programs {
        let Ok(Some(m)) = crate::code_rule_dsl::logic::rr::modules(text) else { continue };
        for (path, _, declared) in m.files {
            let at = files.iter().position(|f| *f == path).unwrap_or_else(|| {
                files.push(path.clone());
                files.len() - 1
            });
            for rel in declared {
                module.entry(rel).or_insert(at);
            }
        }
    }
    let about = crate::code_rule_dsl::logic::program_image::About::of(v);
    let g = cones::Graph::of(v, &about, &|_| false, &|r| module.get(r).copied()).map_err(|e| Error::Plan(format!("the cones: {e}")))?;
    let outputs: Vec<String> = v.outputs().map(|a| v.text(a).to_owned()).collect();
    let names: Vec<String> = files.iter().enumerate().map(|(i, f)| format!("# module {i}: {}", f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())).collect();
    let all = g.cones();
    let text = format!("# program: {}\n{}\n{}", outputs.join(" "), names.join("\n"), cones::table(&g, &all));
    Ok((g, all, text))
}

/// A run's stages, held in the order they were cut (each binds the run's stages with its own added) and let go in the
/// reverse: a binding of the run's context drops after those bound inside it (decision 0442).
struct Layers(Vec<phases::Staged>);

/// `v`'s stage layers (decision 0729 rule 4, `phases::cut`: kept in the store under the combined program's texts
/// `texts` and the reader keys' digest `keys`), `v` left as the program they leave: a staged relation over a per-file
/// relation that reads another staged one is the next stage's, cut from the program the first left, which reads the
/// first's exports as inputs. With the per-file relations a stage and the program it left both derive and read,
/// derived in the stage's run alone (decision 0734): the stage's run holds them in its entries, and the chunks of each
/// run reading its exports (the program, a later layer's stage) read them there. Every layer's: an earlier layer's, the
/// program derived again (the data layer's `mf_def`, `pt_nameref`, `mf_up`, made in the first stage and again in the
/// program).
fn cut_stages(v: &mut Arc<crate::code_rule_dsl::logic::program_image::Version>, options: &serde_json::Value, texts: &[u8; 32], keys: &[u8; 32]) -> Result<(Layers, Option<crate::code_rule_dsl::logic::profile::Bound>)> {
    let stages = Layers(phases::cut(v, options, texts, keys)?);
    let shared = crate::code_rule_dsl::logic::profile::var("RERAIL_STAGE_SHARED").map_or(true, |v| v != "off").then(|| {
        let all: Vec<Arc<calls::Shared>> = stages.0.iter().filter(|st| !st.shared.is_empty() && !st.exports.is_empty())
            .map(|st| Arc::new(calls::Shared { stage: st.name.clone(), rels: st.shared.clone(), inner: calls::SharedInners::of(&st.name) })).collect();
        (!all.is_empty()).then(|| crate::code_rule_dsl::logic::profile::bind(calls::SharedBound(all)))
    }).flatten();
    Ok((stages, shared))
}

/// The files a run's declarations read imports from (`typing::facts`), text documents left out: T's documents, the
/// files given (`inputFiles`), or the tree's of the run's language. Read before phase 1, which loads the documents: no
/// program that declares `declared_ret` reads phase 1's libraries (`sources__library`), and a file phase 1 makes no
/// document of is the run's still.
fn declaration_files(v: &crate::code_rule_dsl::logic::program_image::Version, root: &Path, t_facts: Option<&Path>, typing: &Typing, options: &serde_json::Value, git_metadata_only: bool) -> Result<Vec<String>> {
    let language = v.setting_values("language").into_iter().next().map(|value| value.trim_matches('"').to_owned());
    let (files, label): (Vec<String>, &str) = if let Some(t_facts) = t_facts {
        let t = Connection::open_with_flags(t_facts, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let files: Vec<String> = t.prepare("SELECT path FROM doc ORDER BY d")?.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        let label = if files.first().is_some_and(|p| p.ends_with(".rs")) { "rust" } else { "python" };
        (files, label)
    } else if git_metadata_only {
        return Ok(Vec::new());
    } else if let Some(supplied) = options.get("inputFiles").and_then(|s| s.as_array()) {
        let files: Vec<String> = supplied.iter().filter_map(|value| value.as_str().map(str::to_owned)).collect();
        let label = match language.as_deref().and_then(crate::code_rule_dsl::language::label_named) {
            Some(label) => label,
            None if files.iter().filter(|p| p.ends_with(".rs")).count() > files.len() / 2 => "rust",
            None => "python",
        };
        (files, label)
    } else {
        let found = corpus_documents(root, v, options)?;
        let label = corpus_language(language.as_deref(), typing, &found);
        (found.of(label), label)
    };
    Ok(files.into_iter().filter(|p| !text_document(root, p, label)).collect())
}

impl Drop for Layers {
    fn drop(&mut self) {
        while self.0.pop().is_some() {}
    }
}
