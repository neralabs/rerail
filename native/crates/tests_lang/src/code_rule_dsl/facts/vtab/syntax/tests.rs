use rerail_blocks::vector::Vector;
use super::*;
use super::candidates::PythonCandidates as _;
use crate::code_rule_dsl::facts::core::{self, Built};
use crate::code_rule_dsl::language::{GrammarDialect, dialect_by_label, tape_tag};
use crate::code_rule_dsl::model::FileInput;
use crate::content_store::Binding;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::fixtures::{corpus, documents, facts, root};

fn temp(what: &str) -> PathBuf {
    let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    std::env::temp_dir().join(format!("rerail-vtab-{what}-{}-{nonce}.sqlite", std::process::id()))
}

/// How a column's integers decode to T's text.
#[derive(Clone, Copy)]
enum Ty {
    Int,
    Node,
    Kind,
    Field,
    Sym,
}
const RELATIONS: &[(&str, &[Ty])] = &[
    ("doc", &[Ty::Int, Ty::Sym, Ty::Sym]),
    ("pkg", &[Ty::Int, Ty::Sym]),
    ("node", &[Ty::Int, Ty::Node, Ty::Kind, Ty::Int, Ty::Int]),
    ("child", &[Ty::Node, Ty::Node, Ty::Int]),
    ("field", &[Ty::Node, Ty::Field, Ty::Node]),
    ("text", &[Ty::Node, Ty::Sym]),
    ("intval", &[Ty::Node, Ty::Int]),
    ("op_t", &[Ty::Node, Ty::Sym]),
    ("tape", &[Ty::Node, Ty::Node, Ty::Int, Ty::Int]),
];

/// Every relation holds T's exporter's rows for the same files: node ids map to T's global ids by each document's
/// first id, and atoms decode to T's strings.
#[test]
fn relations_hold_t_exporters_rows() {
    let store = ContentStore::open(&temp("store")).unwrap();
    let db = Connection::open_in_memory().unwrap();
    let modules = Modules::default();
    // T numbers nodes in preorder: an id's low bits map back to its local id (they differ per definition).
    let projected: HashMap<i64, Projected> = documents()
        .into_iter()
        .map(|d| {
            let dialect = Dialect::new(core::facts_tag(&d.facts)).unwrap();
            (i64::from(d.key), Projected::new(d.key, Arc::clone(&d.facts), Some(&dialect), Shape::T, false, None))
        })
        .collect();
    for (name, source) in sources(&store, documents()).unwrap() {
        modules.bind(&db, name, source).unwrap();
    }
    let t = Connection::open_in_memory().unwrap();
    let dump = zstd::decode_all(std::fs::File::open(root().join("logic/plan/golden/facts.sql.zst")).unwrap()).unwrap();
    t.execute_batch(std::str::from_utf8(&dump).unwrap()).unwrap();
    let first: HashMap<i64, i64> =
        t.prepare("SELECT d, min(n) FROM node GROUP BY d").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
    let python: GrammarDialect = dialect_by_label("python").unwrap();
    let (tag, catalog) = (tape_tag(python).unwrap(), python.kinds());
    // A node's document and its position in it, as the bound batch's cells place it (decision 0724 §9).
    let cells = crate::code_rule_dsl::facts::vtab::cells_of(&db).expect("the batch's cells");
    let split = |v: i64| -> (i64, u32) {
        let d = cells.document(v).expect("a node's document");
        (d, u32::try_from(v - cells.range(d).expect("its document's cells")[0]).expect("a position in its document"))
    };
    let mut failures = Vec::new();
    for &(rel, types) in RELATIONS {
        let mut got = BTreeSet::new();
        let mut stmt = db.prepare(&format!("SELECT * FROM {rel}")).unwrap();
        let mut rows = stmt.query([]).unwrap();
        while let Some(r) = rows.next().unwrap() {
            let row: Vec<String> = types
                .iter()
                .enumerate()
                .map(|(i, ty)| {
                    let v: i64 = r.get(i).unwrap();
                    match ty {
                        Ty::Int => v.to_string(),
                        Ty::Node if v == -1 => "-1".to_owned(),
                        Ty::Node => {
                            let (d, at) = split(v);
                            (first[&d] + i64::from(projected[&d].local_of(at).unwrap())).to_string()
                        }
                        Ty::Kind => {
                            assert_eq!(crate::code_rule_dsl::facts::core::kind_tag(v as u32), tag);
                            catalog.kind_name(crate::code_rule_dsl::facts::core::kind_code(v as u32)).unwrap().to_owned()
                        }
                        Ty::Field => {
                            assert_eq!(v >> 16, i64::from(tag));
                            catalog.field_name((v & 0xffff) as u16).unwrap().to_owned()
                        }
                        Ty::Sym => store.atom_value(v as u32).unwrap().unwrap(),
                    }
                })
                .collect();
            got.insert(row.join("\t"));
        }
        // T's `op` is `op_t` here (O79): `op` is `core.rerail`'s, every anonymous token.
        let t_rel = if rel == "op_t" { "op" } else { rel };
        let mut stmt = t.prepare(&format!("SELECT * FROM {t_rel}")).unwrap();
        let expected: BTreeSet<String> = stmt
            .query_map([], |r| {
                Ok((0..types.len())
                    .map(|i| match r.get_ref(i).unwrap() {
                        rusqlite::types::ValueRef::Integer(v) => v.to_string(),
                        rusqlite::types::ValueRef::Text(s) => String::from_utf8_lossy(s).into_owned(),
                        other => panic!("{rel}: {other:?}"),
                    })
                    .collect::<Vec<_>>()
                    .join("\t"))
            })
            .unwrap()
            .map(Result::unwrap)
            .collect();
        if got != expected {
            let missing: Vec<_> = expected.difference(&got).take(3).collect();
            let extra: Vec<_> = got.difference(&expected).take(3).collect();
            failures.push(format!(
                "{rel}: {} rows, T {}; missing {missing:?}, extra {extra:?}",
                got.len(),
                expected.len()
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Lookups by node, parent, document and kind and ranges over ids return exactly the rows a scan filters to.
#[test]
fn lookups_agree_with_scans() {
    let store = ContentStore::open(&temp("lookups")).unwrap();
    let db = Connection::open_in_memory().unwrap();
    let modules = Modules::default();
    for (name, source) in sources(&store, documents().into_iter().take(3).collect()).unwrap() {
        modules.bind(&db, name, source).unwrap();
    }
    let python: GrammarDialect = dialect_by_label("python").unwrap();
    let call = core::kind_atom(tape_tag(python).unwrap(), python.kinds().kind_id("call"));
    // Document 1's nodes, as the bound batch's cells place them (decision 0724 §9).
    let [first, past] = crate::code_rule_dsl::facts::vtab::cells_of(&db).expect("the batch's cells").range(1).expect("document 1's cells");
    // A node of document 1 with fields, found by scanning (`+` hides the constraints).
    let n: i64 = db
        .query_row(
            &format!("SELECT p FROM field WHERE +p >= {first} AND +p < {past} GROUP BY +p ORDER BY count(*) DESC, +p LIMIT 1"),
            [],
            |r| r.get(0),
        )
        .unwrap();
    // `+` on every column reference hides the constraint from xBestIndex: SQLite scans and filters.
    let column = regex::Regex::new(r"\b(n|p|c|d|kind|par|idx) ").unwrap();
    for (rel, filter) in [
        ("node", format!("n = {n}")),
        ("node", "d = 2".to_owned()),
        ("node", format!("kind = {call}")),
        ("node", format!("n BETWEEN {} AND {}", n, n + 30)),
        ("node", format!("n > {} AND n < {}", first - 5, first + 3)),
        ("child", format!("p = {n}")),
        ("child", format!("c IN ({n}, {}, 0, 7)", n + 1)),
        ("child", format!("p = {n} AND idx = 1")),
        ("child", "idx = 0".to_owned()),
        ("field", format!("p = {n}")),
        ("field", format!("c = {}", n + 1)),
        ("tape", "par = -1".to_owned()),
        ("tape", format!("par = {n}")),
        ("tape", format!("n >= {n} AND n <= {}", n + 10)),
    ] {
        let key = |sql: &str| -> Vec<String> {
            let mut stmt = db.prepare(sql).unwrap();
            let width = stmt.column_count();
            let mut out: Vec<String> = stmt
                .query_map([], |r| Ok((0..width).map(|i| r.get::<_, i64>(i).unwrap().to_string()).collect::<Vec<_>>().join(",")))
                .unwrap()
                .map(Result::unwrap)
                .collect();
            out.sort();
            out
        };
        let indexed = key(&format!("SELECT * FROM {rel} WHERE {filter}"));
        let hidden = column.replace_all(&filter, "+$1 ");
        let scanned = key(&format!("SELECT * FROM {rel} WHERE {hidden}"));
        assert!(!indexed.is_empty() || filter.contains("0, 7"), "{rel} {filter}: no rows");
        assert_eq!(indexed, scanned, "{rel} {filter}");
    }
}

/// `text` read by its string (`Projected::text_rows_of`: a binary search at each place the text occurs in the source)
/// gives the rows a scan that compares each row's text finds, in the same order: every text a row has, and texts no
/// row has.
#[test]
fn a_text_read_by_its_string_gives_the_rows_with_that_text() {
    let store = ContentStore::open(&temp("text-by-s")).unwrap();
    let db = Connection::open_in_memory().unwrap();
    let modules = Modules::default();
    for (name, source) in sources(&store, documents().into_iter().take(4).collect()).unwrap() {
        modules.bind(&db, name, source).unwrap();
    }
    let texts: Vec<i64> = db.prepare("SELECT DISTINCT s FROM text").unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
    assert!(texts.len() > 100, "{} texts", texts.len());
    let rows = |sql: &str, s: i64| -> Vec<i64> { db.prepare(sql).unwrap().query_map([s], |r| r.get(0)).unwrap().map(Result::unwrap).collect() };
    let mut found = 0;
    for &s in texts.iter().chain(&[-1, 1 << 40]) {
        let read = rows("SELECT n FROM text WHERE s = ?1", s);
        let scanned = rows("SELECT n FROM text WHERE +s = ?1", s);
        assert_eq!(read, scanned, "text {s}");
        found += read.len();
    }
    assert!(found > 1000, "{found} rows found by their text");
}

/// A view's statistics (`measured`, read through its walk) are those its per-row reads give: rows, ndv, sq and sqd
/// of every column of `node`, `child`, `field` and `tape` over several documents. The measure of the cross part's
/// base relations (decision 0458) had read each value by its row, locating it in the batch: 0.9 s of a hogql run.
#[test]
fn a_views_measured_statistics_are_its_per_row_reads() {
    let store = ContentStore::open(&temp("measured")).unwrap();
    for (name, source) in sources(&store, documents().into_iter().take(4).collect()).unwrap() {
        if !["node", "child", "field", "tape"].contains(&name) {
            continue;
        }
        let n = source.len();
        let per_row: Vec<(String, i64, i64, i64, i64)> = source
            .columns()
            .into_iter()
            .enumerate()
            .map(|(c, col)| {
                let mut pairs: Vec<(i64, i64)> = (0..n).map(|r| (source.value(r, c), source.value(r, 0) >> 32)).collect();
                pairs.sort_unstable();
                let mut values: BTreeMap<i64, BTreeMap<i64, i64>> = BTreeMap::new();
                for (v, d) in pairs {
                    *values.entry(v).or_default().entry(d).or_default() += 1;
                }
                let sq = values.values().map(|d| d.values().sum::<i64>().pow(2)).sum();
                let sqd = values.values().flat_map(|d| d.values()).map(|k| k * k).sum();
                (col, n as i64, values.len() as i64, sq, sqd)
            })
            .collect();
        assert_eq!(super::measured(source.as_ref()), per_row, "{name}");
        assert_eq!(super::measured_sorted(source.as_ref()), per_row, "{name}: sorted");
        assert!(per_row.iter().any(|m| m.2 < m.1), "{name}: a column with repeated values, counted");
    }
}

/// A view's walk of the rows whose own column is in a set (`for_rows_keyed`: a semi-join's rows at its exports'
/// nodes, decision 0458) gives the rows, in row order, and the values that reading those rows one at a time gives:
/// for every view that has it, at every third row's key, and a stop where `each` says.
#[test]
fn a_views_keyed_walk_gives_the_rows_a_per_row_read_finds() {
    let store = ContentStore::open(&temp("keyed-walk")).unwrap();
    let mut tried = 0;
    // Each view, and the view as a chunk binds it (`Layered`, no value admitted): the same walk.
    let views = sources(&store, documents().into_iter().take(4).collect()).unwrap();
    let layered = views.iter().map(|(name, s)| (format!("{name} layered"), Arc::new(super::values::Layered::new(name, Arc::clone(s), Default::default())) as Arc<dyn Source>));
    for (name, source) in views.iter().map(|(n, s)| (n.to_string(), Arc::clone(s))).chain(layered).collect::<Vec<_>>() {
        let n = source.len();
        let all: Vector<usize> = (0..source.columns().len()).collect();
        for c in 0..all.len() {
            let keys: rustc_hash::FxHashSet<i64> = (0..n).step_by(3).map(|r| source.value(r, c)).collect();
            let mut walked: Vec<(usize, Vector<i64>)> = Vec::new();
            if !source.for_rows_keyed(c, &keys, &all, &mut |r, row| {
                walked.push((r, rerail_blocks::vector::Vector::from(row)));
                true
            }) {
                continue;
            }
            let per_row: Vec<(usize, Vector<i64>)> = (0..n).filter(|&r| keys.contains(&source.value(r, c))).map(|r| (r, all.iter().map(|&k| source.value(r, k)).collect())).collect();
            assert_eq!(walked, per_row, "{name} column {c}");
            let mut stopped = 0;
            source.for_rows_keyed(c, &keys, &all, &mut |_, _| {
                stopped += 1;
                stopped < 2
            });
            assert_eq!(stopped, 2.min(per_row.len()), "{name} column {c}: a stop");
            tried += 1;
        }
    }
    assert!(tried >= 8, "{tried} views walked by key");
}

/// `token`'s and `rr_token_anon`'s parent `p` is a node of the row's own document, declared so (`syntax::node_columns`):
/// a row's unit is read off its nodes by its relation's declared columns (decision 0724 §9), and their first column's
/// name routes none. Every row's `p` is a cell of one of the batch's documents.
#[test]
fn a_tokens_parent_is_a_declared_node_of_its_document() {
    use crate::code_rule_dsl::facts::vtab::Cells;
    let store = ContentStore::open(&temp("token-nodes")).unwrap();
    let file = |k: u32| document(k, &format!("m{k}.py"), "python", &format!("def f{k}(x, y=[1, 2]):\n    return g(x, *y) + 1\n"));
    let parts = super::ProjectionParts { spans: Default::default(), token_text: true, core_shape: false, partial: Default::default(), error_triple: false, derived: Default::default(), rx_spans: Vec::new(), ast_patterns: Vec::new() };
    let projection = Projection::of_parts(parts, ["token", "rr_token_anon"].into_iter().map(String::from).collect());
    let (batch, _, _, _) = Batch::build(&store, vec![file(20), file(23)], &projection, &[], &[], false).unwrap();
    let batch = Arc::new(batch);
    let keys: Vec<i64> = (0..2).map(|i| i64::from(batch.docs.key(i))).collect();
    let made = super::made_sources(&batch);
    let mut read = 0;
    for name in ["token", "rr_token_anon"] {
        let Some((_, _, source)) = made.iter().find(|(n, _, _)| *n == name) else { continue };
        assert_eq!(super::node_columns(&batch, name), vec![0], "{name}: its parent declared a node");
        source.for_rows(&[0], &mut |r, row| {
            let doc = batch.document(row[0]);
            assert!(doc.is_some_and(|d| keys.contains(&d)), "{name} row {r}: p {:#x} is of document {doc:?}, not one of {keys:?}", row[0]);
            read += 1;
        });
    }
    assert!(read > 0, "token rows read: made {:?}", made.iter().map(|(n, _, _)| *n).collect::<Vec<_>>());
}

/// A layered `node`'s bits by kind (`Source::value_bits`) answer for the chunk's nodes alone: a tape value's node is of
/// a document they do not answer for (`ValueBits::is_other`), by its cell's range in the value's batch (decision 0724
/// §9: a cell's high bits are 0, so its key named none), and no chunk node is.
#[test]
fn a_layered_nodes_bits_leave_out_the_values_nodes() {
    use crate::code_rule_dsl::facts::nearest::Binding;
    let store = ContentStore::open(&temp("layered-bits")).unwrap();
    let tests = Arc::new(crate::code_rule_dsl::logic::strings::Vocabulary::default());
    let projection = Projection::core();
    let file = |k: u32| document(k, &format!("m{k}.py"), "python", &format!("def f{k}(x, y=[1, 2]):\n    return g(x, *y)\n"));
    let (sources, mut grower) = Grower::start(&store, vec![file(20), file(23)], &[], &Matchers::default(), &tests, Binding::Cpu, &projection, &HashMap::new()).unwrap();
    let values = Arc::new(super::values::Values::default());
    values.add(&[5], &[], grower.admit(&store, vec![file(5)], &[], &tests, Binding::Cpu, &projection).unwrap());
    let base = Arc::clone(&sources.iter().find(|(n, _)| *n == "node").unwrap().1);
    let chunk_rows = base.len();
    let node: Arc<dyn Source> = Arc::new(super::values::Layered::new("node", base, Arc::clone(&values)));
    let python: GrammarDialect = dialect_by_label("python").unwrap();
    let call = i64::from(core::kind_atom(tape_tag(python).unwrap(), python.kinds().kind_id("call")));
    node.build_value_bits(1, 2, call).expect("the bits built");
    let bits = node.value_bits(1, 2, call).expect("the bits");
    assert!(node.len() > chunk_rows, "the value's rows past the chunk's");
    for r in 0..node.len() {
        let n = node.value(r, 1);
        assert_eq!(bits.is_other(n), r >= chunk_rows, "row {r}, node {n:#x}: {}", if r >= chunk_rows { "the value's" } else { "the chunk's" });
    }
}

/// A source's lookup read by position (`Source::lookup_seq`, what a probe's candidates are counted and drawn from with
/// none listed) is its lookup's rows, in order, and is refused where the lookup is: for every source of a chunk, and the
/// source as the chunk binds it with a tape value admitted (`Layered`, its rows past the chunk's), at every fifth
/// row's value of each column. Counted from a list of them, a search at a run's end spent 15 s listing a file's
/// every node (t50 step 9).
#[test]
fn a_lookups_rows_by_position_are_its_rows() {
    use crate::code_rule_dsl::facts::nearest::Binding;
    let store = ContentStore::open(&temp("lookup-runs")).unwrap();
    let tests = Arc::new(crate::code_rule_dsl::logic::strings::Vocabulary::default());
    let projection = Projection::core();
    let file = |k: u32| document(k, &format!("m{k}.py"), "python", &format!("def f{k}(x, y=[1, 2]):\n    return g(x, *y)\n"));
    let (sources, mut grower) = Grower::start(&store, vec![file(20), file(23)], &[], &Matchers::default(), &tests, Binding::Cpu, &projection, &HashMap::new()).unwrap();
    let values = Arc::new(super::values::Values::default());
    values.add(&[5], &[], grower.admit(&store, vec![file(5)], &[], &tests, Binding::Cpu, &projection).unwrap());
    let layered = sources.iter().map(|(name, s)| (format!("{name} layered"), Arc::new(super::values::Layered::new(name, Arc::clone(s), Arc::clone(&values))) as Arc<dyn Source>));
    let mut tried = 0;
    for (name, source) in sources.iter().map(|(n, s)| (n.to_string(), Arc::clone(s))).chain(layered).collect::<Vec<_>>() {
        for c in 0..source.columns().len() {
            let probed: BTreeSet<i64> = (0..source.len()).step_by(5).map(|r| source.value(r, c)).collect();
            for &v in &probed {
                let seq = source.lookup_seq(c, v);
                let rows = source.lookup(c, &[v]);
                assert_eq!(seq.is_some(), rows.is_some(), "{name} column {c} = {v:#x}: refused where its lookup is");
                let read: Vec<usize> = seq.iter().flat_map(|s| s.iter().collect::<Vec<_>>()).collect();
                assert_eq!(read, rows.unwrap_or_default(), "{name} column {c} = {v:#x}");
                tried += usize::from(seq.is_some());
            }
        }
    }
    assert!(tried > 50, "{tried} lookups");
}

/// A view's filter scan, document by document, holds the rows a per-row read finds: over several documents, for
/// filters on each column of `node`, `child`, `field` and `tape`, and on two at once. It is the view's own scan (a
/// merge had left it outside the `Source` impl, where the trait's per-row scan shadowed it).
#[test]
fn a_views_filter_scan_holds_the_rows_a_per_row_read_finds() {
    let store = ContentStore::open(&temp("filter-eq")).unwrap();
    let python: GrammarDialect = dialect_by_label("python").unwrap();
    let call = core::kind_atom(tape_tag(python).unwrap(), python.kinds().kind_id("call"));
    let mut tried = 0;
    for (name, source) in sources(&store, documents().into_iter().take(4).collect()).unwrap() {
        if !["node", "child", "field", "tape"].contains(&name) {
            continue;
        }
        let width = source.columns().len();
        let n = source.len();
        assert!(n > 0, "{name}: no rows");
        // The view's row pass (`for_rows`) gives the rows a per-row read gives: every column, and the
        // last alone (no parent read, so no walk).
        for cols in [(0..width).collect::<Vec<_>>(), vec![width - 1]] {
            let per_row: Vector<i64> = (0..n).flat_map(|r| cols.iter().map(move |&c| (r, c))).map(|(r, c)| source.value(r, c)).collect();
            let mut passed = Vec::new();
            source.for_rows(&cols, &mut |r, row| {
                assert_eq!(r, passed.len() / cols.len(), "{name}: rows in order");
                passed.extend_from_slice(row);
            });
            assert_eq!(passed, per_row, "{name} {cols:?}: for_rows");
        }
        // Each row's document (`documents_of`): a node's, its cell's by its page in the batch (decision 0724 §9); any
        // other value's its high bits (itself below `1 << 32`), for every column.
        let cells = source.cells().expect("a view's cells");
        let names = source.columns();
        for (c, col_name) in names.iter().enumerate().take(width) {
            let node = ["n", "p", "c", "par"].contains(&col_name.as_str());
            let per_row: Vec<(usize, i64)> = (0..n)
                .map(|r| (r, source.value(r, c)))
                .map(|(r, v)| (r, if node && v >= 0 { cells.document(v).expect("a node's document") } else if v >= 1 << 32 { v >> 32 } else { v }))
                .collect();
            let mut docs = Vec::new();
            source.documents_of(c, &mut |r, d| docs.push((r, d)));
            assert_eq!(docs, per_row, "{name} column {c}: documents_of");
        }
        for (c, eqs) in (0..width).flat_map(|c| {
            let (a, b) = (source.value(n / 3, c), source.value(n - 1, c));
            let pair = if width > 1 { vec![(c, a), ((c + 1) % width, source.value(n / 3, (c + 1) % width))] } else { vec![(c, a)] };
            [(c, vec![(c, a)]), (c, vec![(c, b)]), (c, pair)]
        }).chain([(2, vec![(2, i64::from(call))])].into_iter().filter(|_| name == "node")) {
            let per_row: Vector<u32> = (0..n).filter(|&r| eqs.iter().all(|&(c, v)| source.value(r, c) == v)).map(|r| r as u32).collect();
            assert!(!per_row.is_empty(), "{name} column {c}: a value read from a row matches it");
            assert_eq!(source.filter_eq(&eqs), per_row, "{name} {eqs:?}");
            tried += 1;
        }
    }
    assert!(tried >= 4 * 3, "the four views were tried");
}

/// Q220: a lookup of `node` by kind (`lookup_read`, a join's `kind($c, #k)` read where the view lies) gives every row
/// of that kind, each with the values a per-row read gives, from the batch's index by kind (`Batch::by_kind`), for
/// every kind of four documents, common and rare; and `lookup` gives the same rows.
#[test]
fn a_kind_lookup_reads_the_rows_a_per_row_read_finds() {
    let store = ContentStore::open(&temp("kind-read")).unwrap();
    let (_, node) = sources(&store, documents().into_iter().take(4).collect()).unwrap().into_iter().find(|(name, _)| *name == "node").unwrap();
    let (n, width) = (node.len(), node.columns().len());
    let cols: Vector<usize> = (0..width).collect();
    let mut kinds: BTreeMap<i64, usize> = BTreeMap::new();
    for r in 0..n {
        *kinds.entry(node.value(r, 2)).or_default() += 1;
    }
    assert!(kinds.values().any(|&k| k * 16 >= n) && kinds.values().any(|&k| k == 1), "the documents have common kinds and single ones");
    for &kind in kinds.keys() {
        let per_row: BTreeSet<(usize, Vector<i64>)> = (0..n).filter(|&r| node.value(r, 2) == kind).map(|r| (r, cols.iter().map(|&c| node.value(r, c)).collect())).collect();
        let mut read = BTreeSet::new();
        let mut rows = 0;
        assert!(node.lookup_read(2, kind, &cols, &mut |r, vals| {
            rows += 1;
            read.insert((r, Vector::from(vals)));
        }), "kind {kind}: the view reads its lookup");
        assert_eq!(rows, per_row.len(), "kind {kind}: each row once");
        assert_eq!(read, per_row, "kind {kind}");
        let found: Vector<usize> = node.lookup(2, &[kind]).expect("the view looks up by kind");
        assert_eq!(found, per_row.iter().map(|(r, _)| *r).collect::<Vec<_>>(), "kind {kind}: lookup's rows, in order");
    }
}

/// A view's probes read as found through a step's cursor (`Source::lookup_read_at`: the plan of a match's reads made
/// on the first probe, the document and granule carried from probe to probe) give `lookup`'s rows, each with the
/// values a per-row read gives: for every view, by every column it reads as found, its keys in order (a cursor's
/// usual case) and back, the columns in two orders (a plan made again when they change).
#[test]
fn a_views_probes_read_through_a_cursor_are_its_lookups_and_rows() {
    use crate::code_rule_dsl::facts::vtab::ProbeCursor;
    let store = ContentStore::open(&temp("cursor-read")).unwrap();
    let mut tried = 0;
    for (name, source) in sources(&store, documents().into_iter().take(4).collect()).unwrap() {
        let (n, width) = (source.len(), source.columns().len());
        if n == 0 {
            continue;
        }
        let forward: Vec<usize> = (0..width).collect();
        let backward: Vec<usize> = (0..width).rev().collect();
        for column in 0..width {
            let mut keys: Vec<i64> = (0..n).map(|r| source.value(r, column)).collect();
            keys.sort_unstable();
            keys.dedup();
            let mut cursor = ProbeCursor::default();
            let mut read_any = false;
            for (k, &key) in keys.iter().chain(keys.iter().rev()).enumerate() {
                let cols = if k % 3 == 2 { &backward } else { &forward };
                let mut got = Vec::new();
                if !source.lookup_read_at(column, key, cols, &mut cursor, &mut |r, vals| got.push((r, vals.to_vec()))) {
                    assert!(!read_any, "{name} column {column}: a cursor's read refused after it read");
                    break;
                }
                read_any = true;
                let mut want: Vec<(usize, Vec<i64>)> = source.lookup(column, &[key]).expect("a view read as found looks up").into_iter().map(|r| (r, cols.iter().map(|&c| source.value(r, c)).collect())).collect();
                got.sort();
                want.sort();
                assert_eq!(got, want, "{name} column {column} key {key}");
            }
            tried += usize::from(read_any);
        }
    }
    assert!(tried >= 6, "views read as found: {tried}");
}

/// A view's membership test (`Source::test_at`, a membership step's `kind(n, k)`) is what its rows say: for every view
/// that has the test, by its key column with each other column, every row's own values are held and a value no row
/// of that key has is not, probed in key order, back and strided through one cursor; a node id no view has is not
/// held; and the test keeps no state but its cursor's.
#[test]
fn a_views_membership_test_is_its_rows() {
    use crate::code_rule_dsl::facts::vtab::ProbeCursor;
    let store = ContentStore::open(&temp("test-at")).unwrap();
    let mut tried = 0;
    for (name, source) in sources(&store, documents().into_iter().take(4).collect()).unwrap() {
        let (n, width) = (source.len(), source.columns().len());
        if n == 0 || width < 2 {
            continue;
        }
        let mut cursor = ProbeCursor::default();
        if source.test_at(0, source.value(0, 0), &[1], &[source.value(0, 1)], &mut cursor).is_none() {
            continue;
        }
        // One cursor through each order: its hints (the document, the slot entry, the select's group) found again,
        // kept, or left behind, the answers the same.
        let orders: [Vec<usize>; 3] = [(0..n).collect(), (0..n).rev().collect(), (0..n).map(|i| i * 7919 % n).collect()];
        for (other, order) in (1..width).flat_map(|c| orders.iter().map(move |o| (c, o))) {
            let mut cursor = ProbeCursor::default();
            for &r in order {
                let (key, v) = (source.value(r, 0), source.value(r, other));
                let rows = source.lookup(0, &[key]).expect("a tested view looks up");
                let held = |w: i64| rows.iter().any(|&q| source.value(q, other) == w);
                assert_eq!(source.test_at(0, key, &[other], &[v], &mut cursor), Some(true), "{name} row {r} column {other}");
                let absent = (v + 1..).find(|&w| !held(w)).unwrap();
                assert_eq!(source.test_at(0, key, &[other], &[absent], &mut cursor), Some(false), "{name} row {r} column {other}: {absent}");
            }
            let all: Vec<usize> = (1..width).collect();
            let want: Vec<i64> = all.iter().map(|&c| source.value(n / 2, c)).collect();
            assert_eq!(source.test_at(0, source.value(n / 2, 0), &all, &want, &mut cursor), Some(true), "{name}: every column at once");
        }
        let past = (0..n).map(|r| source.value(r, 0)).max().unwrap() + 1;
        assert_eq!(source.test_at(0, past, &[1], &[source.value(0, 1)], &mut cursor), Some(false), "{name}: an id past every node's");
        tried += 1;
    }
    assert!(tried >= 2, "views with a membership test: {tried}");
}

/// A view's rows of a chunk of values read by their own ids at once (`Source::read_own_batch`, decision A: a chunk's
/// reads of a node's row batched by the calling loop) are each value's row as `lookup` gives it: every view, every
/// column it reads so, chunks of 300 values in key order, reversed and strided, one id in ten absent. A value the
/// source sends back to be probed (`found` 2) is not checked.
#[test]
fn a_views_rows_of_a_chunk_read_at_once_are_its_one_rows() {
    let store = ContentStore::open(&temp("read-many")).unwrap();
    let mut tried = 0;
    for (name, source) in sources(&store, documents().into_iter().take(4).collect()).unwrap() {
        tried += chunk_reads_are_one_rows(name, source.as_ref());
    }
    assert!(tried >= 3, "views read a chunk at once: {tried}");
}

/// Checks `source`'s batched reads by their own ids (`read_own_batch`) by each column it reads so: three orders of
/// its rows a chunk at a time, every tenth value one no row has, against `lookup`'s rows. Returns the columns read a
/// chunk at once.
fn chunk_reads_are_one_rows(name: &str, source: &dyn Source) -> usize {
    use crate::code_rule_dsl::facts::vtab::ProbeCursor;
    let (n, width) = (source.len(), source.columns().len());
    if n == 0 {
        return 0;
    }
    let mut tried = 0;
    for column in 0..width {
        let others: Vec<usize> = (0..width).filter(|&c| c != column).collect();
        let past = (0..n).map(|r| source.value(r, column)).max().unwrap() + 1;
        let orders: [Vec<usize>; 3] = [(0..n).collect(), (0..n).rev().collect(), (0..n).map(|i| i * 7919 % n).collect()];
        let mut read = false;
        'orders: for order in &orders {
            let mut cursor = ProbeCursor::default();
            for chunk in order.chunks(300) {
                let values: Vec<i64> = chunk.iter().enumerate().map(|(i, &r)| if i % 10 == 9 { past + i as i64 } else { source.value(r, column) }).collect();
                let (k, w) = (values.len(), others.len());
                let (mut out, mut found) = (vec![i64::MIN; w * k], vec![9u8; k]);
                if !source.read_own_batch(column, &values, &others, &mut out, &mut found, &mut cursor) {
                    break 'orders;
                }
                read = true;
                for (r, &value) in values.iter().enumerate() {
                    if found[r] == 2 {
                        continue;
                    }
                    let rows: Vec<Vec<i64>> = source.lookup(column, &[value]).unwrap_or_else(|| (0..n).filter(|&q| source.value(q, column) == value).collect()).into_iter().map(|q| others.iter().map(|&c| source.value(q, c)).collect()).collect();
                    assert!(rows.len() <= 1, "{name} by {column}: value {value} has one row at most");
                    let got = (found[r] == 1).then(|| out[r * w..(r + 1) * w].to_vec());
                    assert!(found[r] <= 1, "{name} by {column}: value {value} found {}", found[r]);
                    assert_eq!(got, rows.into_iter().next(), "{name} by {column}: value {value} (chunk row {r})");
                }
            }
        }
        tried += usize::from(read);
    }
    tried
}

/// A chunk's source as it binds a relation (`Layered`: the batch's rows, then the values admitted past them), a
/// document admitted: its chunk reads are its one-row reads, the base's rows read at once and the admitted values'
/// from the parts (each layered source by its one-row columns).
#[test]
fn a_layered_sources_chunk_reads_with_values_admitted_are_its_one_rows() {
    use crate::code_rule_dsl::facts::nearest::Binding;
    let store = ContentStore::open(&temp("layered-read-many")).unwrap();
    let tests = Arc::new(crate::code_rule_dsl::logic::strings::Vocabulary::default());
    let projection = Projection::core();
    let file = |k: u32| document(k, &format!("m{k}.py"), "python", &format!("def f{k}(x, y=[1, 2]):\n    return g(x, *y)\n"));
    let (sources, mut grower) = Grower::start(&store, vec![file(20), file(23)], &[], &Matchers::default(), &tests, Binding::Cpu, &projection, &HashMap::new()).unwrap();
    let values = Arc::new(super::values::Values::default());
    values.add(&[5], &[], grower.admit(&store, vec![file(5)], &[], &tests, Binding::Cpu, &projection).unwrap());
    let mut tried = 0;
    for (name, s) in &sources {
        let source = super::values::Layered::new(name, Arc::clone(s), Arc::clone(&values));
        tried += chunk_reads_are_one_rows(&format!("{name} layered"), &source);
    }
    assert!(tried >= 3, "layered sources read a chunk at once: {tried}");
}

/// A layered axis with values admitted (a base made on lookup) answers its solve over the batch and the values'
/// batches (`in_block_made`) only where a whole read made it: asked first, it makes none (the CPU's classes asked it of
/// every view they read, a chunk at a time, and solved `within` over every value's batch: 1.7 s on `all`, never read);
/// made by a whole read (`in_block_whole`, 42e4d6c684: `in_block` makes none either), the same block is answered.
#[test]
fn a_layered_axis_answers_its_solve_only_where_a_read_made_it() {
    use crate::code_rule_dsl::facts::nearest::Binding;
    let store = ContentStore::open(&temp("layered-made")).unwrap();
    let tests = Arc::new(crate::code_rule_dsl::logic::strings::Vocabulary::default());
    let projection = Projection::core();
    let file = |k: u32| document(k, &format!("m{k}.py"), "python", &format!("class C{k}:\n    def f(self, x):\n        return [y for y in x if y]\n"));
    let (sources, mut grower) = Grower::start(&store, vec![file(20), file(23)], &[], &Matchers::default(), &tests, Binding::Cpu, &projection, &HashMap::new()).unwrap();
    let values = Arc::new(super::values::Values::default());
    values.add(&[5], &[], grower.admit(&store, vec![file(5)], &[], &tests, Binding::Cpu, &projection).unwrap());
    let mut made = 0;
    for (name, s) in &sources {
        if !s.made_on_lookup() {
            continue;
        }
        let layered = super::values::Layered::new(name, Arc::clone(s), Arc::clone(&values));
        assert!(layered.in_block_made().is_none(), "{name}: asked first, no solve");
        assert!(layered.in_block_made().is_none(), "{name}: asking made none");
        assert!(layered.in_block().is_none(), "{name}: `in_block` makes none");
        let Some(whole) = layered.in_block_whole() else { continue };
        let answered = layered.in_block_made().unwrap_or_else(|| panic!("{name}: the solve a whole read made"));
        assert_eq!((answered.rows, answered.at), (whole.rows, whole.at), "{name}: the block the whole read made");
        made += 1;
    }
    assert!(made >= 1, "a layered axis solved by a whole read: {made}");
}

/// The statistics of a relation held as a view of `node` (decision 0329) are its rows' counts, made without reading
/// them: per column, the distinct values, the squares of their counts and each value's count, as counting every row
/// gives (`n`, the key: each value once, no counts).
#[test]
fn a_node_columns_counts_are_its_rows_counts() {
    let store = ContentStore::open(&temp("node-counts")).unwrap();
    let (_, node) = sources(&store, documents().into_iter().take(4).collect()).unwrap().into_iter().find(|(name, _)| *name == "node").unwrap();
    let batch = node.python_batch().expect("a batch's view");
    assert!(node.len() > 50, "the documents have nodes");
    for column in 0..3 {
        let mut by: BTreeMap<i64, i64> = BTreeMap::new();
        for r in 0..node.len() {
            *by.entry(node.value(r, column)).or_default() += 1;
        }
        let counts: Vec<(i64, i64)> = by.into_iter().collect();
        let (ndv, sq, got) = node_column_counts(&batch, column).expect("node's column");
        assert_eq!(ndv, counts.len() as i64, "column {column}'s distinct values");
        assert_eq!(sq, counts.iter().map(|&(_, n)| n * n).sum::<i64>(), "column {column}'s squares");
        if column == 1 {
            assert!(counts.iter().all(|&(_, n)| n == 1) && got.is_none(), "n is node's key");
        } else {
            assert_eq!(got, Some(counts), "column {column}'s counts");
        }
    }
    assert!(node_column_counts(&batch, 3).is_none());
}

/// Every bound a syntax source gives a column (`col_bounds`), asked before its rows are made, holds each value its
/// rows hold: a stratum's head key packs a value less its least in the bits its bounds need, so a value past them
/// packs wrong. The columns the strata's keys read are bounded within what their kind needs: a node 32 bits and the
/// span of the documents' keys, a document's key that span, a text (an atom, a made relation's too: `text.s`), a
/// kind, a field, a position, a line, a column and a child's place 32 bits. In T's shape and in core.rerail's, the
/// core-shaped batch's keys far apart (5 and 1000: 42 bits a node, not 64).
#[test]
fn a_syntax_sources_column_bounds_hold_its_rows() {
    let check = |sources: &[(&'static str, Arc<dyn Source>)], keys: [i64; 2], want: &[&str]| {
        let bits = |span: i64| 64 - (span as u64).leading_zeros();
        let key_bits = bits(keys[1] - keys[0]);
        // Asked first, of every source: none of their rows made yet.
        let bounds: Vec<Vec<Option<[i64; 2]>>> = sources.iter().map(|(_, s)| (0..s.columns().len()).map(|c| s.col_bounds(c)).collect()).collect();
        let mut bounded = BTreeSet::new();
        for ((name, s), bounds) in sources.iter().zip(&bounds) {
            let columns = s.columns();
            for (c, b) in bounds.iter().enumerate() {
                let Some([lo, hi]) = *b else { continue };
                let at = format!("{name}.{}", columns[c]);
                assert!(lo <= hi, "{at}: no rows bounded [{lo}, {hi}]");
                assert!(bits(hi - lo) <= 32 + key_bits, "{at}: [{lo}, {hi}] wider than a node's {} bits", 32 + key_bits);
                bounded.insert(at);
            }
            let all: Vec<usize> = (0..columns.len()).collect();
            s.for_rows(&all, &mut |_, row| {
                for (c, b) in bounds.iter().enumerate() {
                    if let Some([lo, hi]) = *b {
                        assert!((lo..=hi).contains(&row[c]), "{name}.{}: {} past its bounds [{lo}, {hi}]", columns[c], row[c]);
                    }
                }
            });
        }
        for w in want {
            assert!(bounded.contains(*w), "{w} has no bounds: {bounded:?}");
        }
    };
    let store = ContentStore::open(&temp("bounds")).unwrap();
    let docs: Vec<Document> = documents().into_iter().take(4).collect();
    let keys = [docs.iter().map(|d| i64::from(d.key)).min().unwrap(), docs.iter().map(|d| i64::from(d.key)).max().unwrap()];
    let t = sources(&store, docs).unwrap();
    check(&t, keys, &["node.d", "node.n", "node.kind", "node.start", "node.end_", "child.p", "child.c", "child.idx", "field.p", "field.f", "field.c", "core_node.d", "core_node.n", "doc.d", "doc.path", "doc.module", "text.n"]);
    let src = "import os\ndef f(a, b):\n    x = a not in b\n    return g(x, [a, b])\n";
    let docs = vec![document(5, "m.py", "python", src), document(1000, "n.py", "python", "class C:\n    def m(self):\n        return self.v\n")];
    let projection = Projection { shape: Shape::Core, reads: Some(["node", "text", "str", "child", "line", "col", "name", "rr_report_location"].iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    // The views its projection reads: one it does not read is made without what its rows read (the `op` view's
    // names, `ViewDoc::names`).
    let read = |sources: Vec<(&'static str, Arc<dyn Source>)>| -> Vec<(&'static str, Arc<dyn Source>)> {
        sources.into_iter().filter(|(name, _)| projection.reads.as_ref().is_none_or(|r| r.contains(*name))).collect()
    };
    let core = read(shaped(&store, docs, &projection).unwrap());
    check(&core, [5, 1000], &["node.d", "node.n", "node.kind", "node.start", "node.end_", "child.p", "child.c", "child.idx", "text.n", "text.s", "str.n", "str.s", "line.n", "line.l", "col.n", "col.c", "name.n", "name.s", "rr_report_location.n", "rr_report_location.line", "rr_report_location.column", "rr_report_location.end_line", "rr_report_location.end_column"]);
    // A file's own tree alone (`Made::File`, decision 0512), under a hidden key: its document column is its file's
    // (decision 0431 §4), a key the batch does not hold.
    let mut tree = document(HIDDEN_KEYS + 5, "t.py", "python", src);
    let whole = Placement::Copied { delta: 0, within: [0, src.len() as u32] };
    tree.guest = Some(Arc::new(Guest { host: 7, file: 7, at: 7 << 32, grammar: "python".to_owned(), embedding: None, role: "file".to_owned(), root: 0, place: whole.clone(), in_file: whole, made: Made::File }));
    let alone = read(shaped(&store, vec![tree], &projection).unwrap());
    let node = &alone.iter().find(|(n, _)| *n == "node").unwrap().1;
    assert!((0..node.len()).any(|r| node.value(r, 0) == 7), "the tree's nodes are its file's");
    check(&alone, [7, i64::from(HIDDEN_KEYS) + 5], &["node.d", "node.n", "child.p", "child.c"]);
}

/// A field's children by parent and field (`lookup_eq`, a join's `field($a, #f, $t)` with `$a` bound) are the rows a
/// lookup by parent finds and a filter on the field keeps, in the same order: for every parent and each of its
/// fields, and for a field it lacks.
#[test]
fn a_fields_lookup_by_parent_and_field_holds_what_a_filter_keeps() {
    let store = ContentStore::open(&temp("lookup-eq")).unwrap();
    let (_, field) = sources(&store, documents().into_iter().take(4).collect()).unwrap().into_iter().find(|(name, _)| *name == "field").unwrap();
    let parents: BTreeSet<i64> = (0..field.len()).map(|r| field.value(r, 0)).collect();
    let fields: BTreeSet<i64> = (0..field.len()).map(|r| field.value(r, 1)).collect();
    assert!(parents.len() > 10 && fields.len() > 3, "the documents have fields");
    let mut found = 0;
    for &p in &parents {
        for f in fields.iter().copied().take(6).chain([-7]) {
            let filtered: Vector<usize> = field.lookup(0, &[p]).unwrap().into_iter().filter(|&r| field.value(r, 1) == f).collect();
            assert_eq!(field.lookup_eq(0, p, &[(1, f)]), Some(filtered.clone()), "parent {p}, field {f}");
            found += filtered.len();
        }
    }
    assert!(found > 0, "some parent holds one of the fields tried");
    // By child and field: the child's one row where its field is the one asked, for every child, each field and one
    // no row has, and for a node of no document.
    let children: BTreeSet<i64> = (0..field.len()).map(|r| field.value(r, 2)).collect();
    let mut kept = 0;
    for &c in &children {
        for f in fields.iter().copied().take(6).chain([-7]) {
            let filtered: Vector<usize> = field.lookup(2, &[c]).unwrap().into_iter().filter(|&r| field.value(r, 1) == f).collect();
            assert_eq!(field.lookup_eq(2, c, &[(1, f)]), Some(filtered.clone()), "child {c}, field {f}");
            kept += filtered.len();
        }
    }
    assert!(kept > 0, "some child is one of the fields tried");
    assert_eq!(field.lookup_eq(2, i64::MAX, &[(1, 1)]), Some(rerail_blocks::vector::Vector::new()));
    // Any other probe is the lookup and filter's.
    assert_eq!(field.lookup_eq(1, 1, &[(2, 1)]), None);
    assert_eq!(field.lookup_eq(0, 1, &[(2, 1)]), None);
}

/// Two cursors on one table, joined on a column the inner one does not index, pair children by position.
#[test]
fn self_joins_pair_children_by_position() {
    let store = ContentStore::open(&temp("self-join")).unwrap();
    let db = Connection::open_in_memory().unwrap();
    let modules = Modules::default();
    for (name, source) in sources(&store, documents().into_iter().take(1).collect()).unwrap() {
        modules.bind(&db, name, source).unwrap();
    }
    let count = |sql: &str| db.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
    let pairs = "FROM child a CROSS JOIN child b WHERE a.p < b.p AND b.p < a.p + 40 AND a.idx = b.idx";
    let joined = count(&format!("SELECT count(*) {pairs}"));
    assert!(joined > 0);
    assert_eq!(joined, count(&format!("SELECT count(*) {}", pairs.replace("a.idx = b.idx", "+a.idx = +b.idx"))));
}

/// A document whose `#core:` name now binds other facts is refused when the batch is bound.
#[test]
fn binding_refuses_stale_documents() {
    let store = ContentStore::open(&temp("stale")).unwrap();
    let db = Connection::open_in_memory().unwrap();
    let modules = Modules::default();
    let docs = || documents().into_iter().take(2).collect::<Vec<_>>();
    let bindings: Vec<Binding> = docs().iter().map(|d| Binding { name: d.core.clone(), digest: d.digest }).collect();
    store.bind_names(&bindings).unwrap();
    bind(&modules, &db, &store, docs()).unwrap();
    assert_eq!(db.query_row("SELECT count(*) FROM doc", [], |r| r.get::<_, i64>(0)).unwrap(), 2);
    store.bind_names(&[Binding { name: bindings[1].name.clone(), digest: [7; 32] }]).unwrap();
    let err = bind(&modules, &db, &store, docs()).unwrap_err();
    assert!(err.to_string().contains("stale core facts for /w#core:ftplib.py"), "{err}");
}

#[test]
fn modules_and_packages_follow_t() {
    assert_eq!((module("json/__init__.py"), package("json/__init__.py")), ("json".to_owned(), "json".to_owned()));
    assert_eq!((module("json/tool.py"), package("json/tool.py")), ("json.tool".to_owned(), "json".to_owned()));
    assert_eq!((module("shlex.py"), package("shlex.py")), ("shlex".to_owned(), String::new()));
    // Stubs are named as their modules.
    assert_eq!((module("os/__init__.pyi"), package("os/__init__.pyi")), ("os".to_owned(), "os".to_owned()));
    assert_eq!((module("os/path.pyi"), package("os/path.pyi")), ("os.path".to_owned(), "os".to_owned()));
    assert_eq!(module("x/src/a/mod.rs"), "crate.a");
    assert_eq!(module("src/lib.rs"), "crate");
}

/// Outside Python, `visit_index` is the tape's order (core.rerail's `earlier`: start offset): a node, then its
/// children. A TypeScript document had none, and `earlier` held of no node of it.
#[test]
fn visit_index_outside_python_is_the_tape_order() {
    let rows = core_rows(vec![document(1, "m.ts", "typescript", "const a = { x: 1, y: 2 }\n")]);
    let index = |node: &str| rows["visit_index"].iter().find_map(|r| r.strip_prefix(&format!("{node} "))).and_then(|i| i.parse::<i64>().ok()).unwrap_or_else(|| panic!("no {node}: {:?}", rows["visit_index"]));
    assert_eq!(index("program"), 0);
    let (x, y) = (index("pair'x: 1'"), index("pair'y: 2'"));
    assert!(index("object'{ x: 1, y: 2 }'") < x && x < index("property_identifier'x'") && x < y, "{:?}", rows["visit_index"]);
}

/// One document of `source` in `label`'s dialect, keyed `key`, with its tape (W's values read it).
fn document(key: u32, path: &str, label: &str, source: &str) -> Document {
    let file = FileInput::new(path.to_owned(), label.to_owned(), Arc::new(source.to_owned().into()), None, None, "core").unwrap();
    let (core::Built::Facts(facts), Some(tape)) = core::build_with_tape(&file, true).unwrap() else { panic!("{path} did not parse") };
    let facts = Arc::new(facts);
    Document { key, core: format!("/w#core:{path}"), digest: core::digest(&facts), path: path.to_owned(), facts, tape: Some((tape, Arc::new(file))), guest: None, module: None, unpackaged: false }
}

/// `op` is a view of the rank index (decision 0353): a row each anonymous child of a numbered node stores (a token,
/// or a zero-width child no token numbers), by its node. A Python two-word operator (`not in`, `is not`) is one such
/// child, the grammar's alias of the two words. `op_at`, which `core_rr` makes walking each node's children itself
/// (and joining two words, where a tape stores them apart), agrees: its rows' operators are each one of `op`'s, and
/// its two-word ones are `op`'s, exactly.
#[test]
fn op_is_every_anonymous_child_and_op_ats_two_word_operators() {
    let src = "x = a not in b\ny = a is not b\nz = not a\nif a in b and c is d:\n    pass\nw = [i for i in a if i not in b]\n";
    let store = ContentStore::open(&temp("op")).unwrap();
    let projection = Projection { shape: Shape::Core, reads: Some(["node", "op", "op_at"].iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let docs = vec![document(1, "m.py", "python", src), document(2, "bad.py", "python", "x = (a not\n")];
    let sources = shaped(&store, docs, &projection).unwrap();
    let source = |name: &str| Arc::clone(&sources.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("no {name}")).1);
    let sym = |v: i64| store.atom_value(v as u32).unwrap().unwrap();
    let (op, op_at) = (source("op"), source("op_at"));
    let ops: BTreeSet<(i64, String)> = (0..op.len()).map(|r| (op.value(r, 0), sym(op.value(r, 1)))).collect();
    assert_eq!(ops.len(), op.len(), "no row twice");
    let ats: BTreeSet<(i64, String)> = (0..op_at.len()).map(|r| (op_at.value(r, 0), sym(op_at.value(r, 2)))).collect();
    for at in &ats {
        assert!(ops.contains(at), "op_at's {at:?} is one of op's: {ops:?}");
    }
    let two = |s: &BTreeSet<(i64, String)>| s.iter().filter(|(_, t)| t.contains(' ')).cloned().collect::<BTreeSet<_>>();
    assert_eq!(two(&ops), two(&ats), "the two-word operators");
    assert_eq!(two(&ops).iter().map(|(_, t)| t.as_str()).collect::<BTreeSet<_>>(), ["is not", "not in"].into(), "both kinds");
    // Each probe by node is the node's rows, the scan's.
    for &(n, _) in &ops {
        let mut got = BTreeSet::new();
        assert!(op.lookup_read(0, n, &[0, 1], &mut |_, row| { got.insert((row[0], sym(row[1]))); }), "a probe of op by node reads as found");
        assert_eq!(got, ops.iter().filter(|(m, _)| *m == n).cloned().collect(), "node {n}'s rows");
        let rows = op.lookup(0, &[n]).unwrap();
        assert_eq!(rows.iter().map(|&r| (op.value(r, 0), sym(op.value(r, 1)))).collect::<BTreeSet<_>>(), got, "node {n}'s rows by lookup");
    }
}

/// A text test over `op`'s strings (`op(n, o), o = "=="`, decision 0037) passes the operators of the batch's
/// documents: `op` is a view whose strings are its tags' kind-name atoms (`Batch::op_atom`), which no document's walk
/// interns, so the batch's vocabulary gives them too. Before, `@equals("==")` scanned the walk's strings alone and
/// passed none (the rerail pack's NATIVE_MESSAGE_EQUALS).
#[test]
fn a_text_test_over_op_passes_the_batchs_operators() {
    let store = ContentStore::open(&temp("op-test")).unwrap();
    let projection = Projection { shape: Shape::Core, reads: Some(["node", "op"].iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let specs = vec![("equals".to_owned(), vec!["==".to_owned()]), ("equals".to_owned(), vec!["!=".to_owned()])];
    let tests = Arc::new(crate::code_rule_dsl::logic::strings::Vocabulary::from_specs(&["strtest_0".to_owned(), "strtest_1".to_owned()], specs).unwrap());
    let docs = vec![document(1, "m.py", "python", "x = a == b
")];
    let sources = with_nearest(&store, docs, &[], &tests, crate::code_rule_dsl::facts::nearest::Binding::Cpu, &projection).unwrap();
    let source = |name: &str| Arc::clone(&sources.iter().find(|(n, _)| n == name).unwrap_or_else(|| panic!("no {name}")).1);
    let sym = |v: i64| store.atom_value(v as u32).unwrap().unwrap();
    let rows = |name: &str| -> BTreeSet<String> {
        let s = source(name);
        (0..s.len()).map(|r| sym(s.value(r, 0))).collect()
    };
    assert_eq!(rows("strtest_0"), ["==".to_owned()].into(), "the operator passes");
    assert!(rows("strtest_1").is_empty(), "no `!=` in the document");
    // And the op rows join it: the comparison's operator is one of the test's strings.
    let op = source("op");
    let passing: BTreeSet<i64> = { let t = source("strtest_0"); (0..t.len()).map(|r| t.value(r, 0)).collect() };
    assert!((0..op.len()).any(|r| passing.contains(&op.value(r, 1))), "op's `==` is the test's symbol");
}


/// `core.rerail`'s relations of `docs` for a program that includes `core.rerail` and reads them (`text_demand::projection_of`'s shape
/// and reads), each row as text: a node as `kind'text'`, a span as `'text'`, a symbol as itself. The relations made
/// for what a program reads are the batch's (`Extra`'s W's values, source lines and places, `tree`'s `op_at` and
/// `visit_index`), the others `core_rr`'s.
fn core_rows(docs: Vec<Document>) -> HashMap<String, BTreeSet<String>> {
    let store = ContentStore::open(&temp("core")).unwrap();
    let reads = [
        "node", "text", "comment", "op", "op_at", "str", "strprefix", "value", "value_type", "name", "spread", "next_sibling", "syntax_error",
        "src_line", "line_count", "str_part", "first_token", "last_token", "token_before", "token_after", "child", "line", "end_line", "col",
        "visit_index", "ast_depth", "structural_before", "structural_after", "end_point", "line_text",
    ];
    let projection = Projection { shape: Shape::Core, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let sources = shaped(&store, docs, &projection).unwrap();
    let source = |name: &str| Arc::clone(&sources.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("no {name}")).1);
    let read = |name: &str| -> Vec<Vector<i64>> {
        let s = source(name);
        (0..s.len()).map(|r| (0..s.columns().len()).map(|c| s.value(r, c)).collect()).collect()
    };
    let sym = |v: i64| store.atom_value(v as u32).unwrap().unwrap();
    let texts: HashMap<i64, String> = read("text").into_iter().map(|r| (r[0], sym(r[1]))).collect();
    let kinds: HashMap<i64, String> = read("node")
        .into_iter()
        .map(|r| {
            let (tag, code) = (crate::code_rule_dsl::facts::core::kind_tag(r[2] as u32), crate::code_rule_dsl::facts::core::kind_code(r[2] as u32));
            (r[1], from_tape_tag(tag).unwrap().kinds().kind_name(code).unwrap_or("ERROR").to_owned())
        })
        .collect();
    // `end_point` is a view (`View::End`): a row a node, its point a position whose line is the node's end line.
    let lines: HashMap<i64, i64> = read("line").into_iter().map(|r| (r[0], r[1])).collect();
    let end_lines: HashMap<i64, i64> = read("end_line").into_iter().map(|r| (r[0], r[1])).collect();
    let ends = read("end_point");
    assert_eq!(ends.len(), kinds.len(), "an end point a node");
    assert_eq!(ends.iter().map(|r| r[1]).collect::<BTreeSet<_>>().len(), ends.len(), "distinct end points");
    for r in &ends {
        assert!(kinds.contains_key(&r[0]) && !kinds.contains_key(&r[1]), "{r:?}");
        assert_eq!(lines.get(&r[1]), end_lines.get(&r[0]), "{r:?}: the point's line is the node's end line");
    }
    // A line's text is its own relation's (`line_text`, decision 0724 step 3): a line's id is its number, in no node's
    // space.
    let line_texts: HashMap<i64, String> = read("line_text").into_iter().map(|r| (r[0], sym(r[1]))).collect();
    let loc = |v: i64| match (kinds.get(&v), texts.get(&v)) {
        (Some(k), Some(t)) if !t.contains('\n') => format!("{k}'{t}'"),
        (Some(k), _) => k.clone(),
        (None, Some(t)) => format!("'{t}'"),
        (None, None) => format!("#{v}"),
    };
    // Per relation, which columns are locations (`l`), lines (`n`, by their text), symbols (`s`) and numbers (`i`).
    let shapes = [
        ("comment", "ls"),
        ("op", "ls"),
        ("structural_before", "ls"),
        ("structural_after", "ls"),
        ("op_at", "lis"),
        ("str", "ls"),
        ("strprefix", "ls"),
        ("value", "ls"),
        ("value_type", "ss"),
        ("name", "ls"),
        ("spread", "l"),
        ("next_sibling", "ll"),
        ("syntax_error", "iis"),
        ("src_line", "iin"),
        ("line_count", "ii"),
        ("str_part", "lisli"),
        ("first_token", "ll"),
        ("last_token", "ll"),
        ("token_before", "ll"),
        ("token_after", "ll"),
        ("child", "lli"),
        ("line", "li"),
        ("end_line", "li"),
        ("col", "li"),
        ("visit_index", "li"),
        ("ast_depth", "li"),
    ];
    shapes
        .iter()
        .map(|(name, shape)| {
            let rows = read(name)
                .into_iter()
                .map(|r| {
                    r.iter()
                        .zip(shape.chars())
                        .map(|(&v, c)| match c {
                            'l' => loc(v),
                            'n' => format!("'{}'", line_texts.get(&v).map_or("?", |t| t.as_str())),
                            's' => sym(v),
                            _ => v.to_string(),
                        })
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .collect();
            ((*name).to_owned(), rows)
        })
        .collect()
}

/// `core.rerail`'s base relations over a Python file (decision 0046): comments are nodes and children, `text` is every
/// node's, `op` every token the tape stores (one the grammar implies is in no tape and no relation, decision 0161), literals decode, and
/// the source-text, token and place relations agree.
#[test]
fn core_rr_relations_hold_what_core_rr_says() {
    let src = "# top\nimport os.path as p\ndef f(a, b):  # tail\n    \"\"\"d\\x41\"\"\"\n    x = a not in b\n    g(*a, f\"v{a}w\", 0xff)\n    return x\n";
    let rows = core_rows(vec![document(1, "m.py", "python", src), document(2, "bad.py", "python", "x = (\n")]);
    let has = |rel: &str, row: &str| assert!(rows[rel].contains(row), "{rel} has no {row:?}: {:?}", rows[rel]);
    let lacks = |rel: &str, row: &str| assert!(!rows[rel].contains(row), "{rel} has {row:?}");
    has("comment", "comment'# top' top");
    has("comment", "comment'# tail' tail");
    has("child", "module comment'# top' 0");
    has("next_sibling", "comment'# top' import_statement'import os.path as p'");
    has("op", "comparison_operator'a not in b' not in");
    has("op_at", "comparison_operator'a not in b' 0 not in");
    // `op` is a view (`Item::Op`): each anonymous child its own row, `not in` one (the grammar's alias of the two
    // words: `op_is_every_anonymous_child_and_op_ats_two_word_operators`).
    lacks("op", "comparison_operator'a not in b' not");
    // `def` is kept (`async def` holds it beside a choice); the parentheses and the separators are
    // delimiters the grammar implies: no tape holds them, and no relation.
    has("op", "function_definition def");
    lacks("op", "argument_list'(*a, f\"v{a}w\", 0xff)' ,");
    // The source around a node, between it and its stored neighbours: the separators the tape
    // leaves out, and the parent's closing bracket after its last child.
    has("structural_before", "list_splat'*a' (");
    has("structural_before", "string'f\"v{a}w\"' , ");
    has("structural_before", "integer'0xff' , ");
    has("structural_after", "integer'0xff' )");
    has("str", "string'\"\"\"d\\x41\"\"\"' dA");
    has("value", "string'\"\"\"d\\x41\"\"\"' dA");
    has("strprefix", "string'f\"v{a}w\"' f");
    assert!(!rows["str"].iter().any(|r| r.starts_with("string'f")), "an interpolated literal has no str");
    has("value", "integer'0xff' 255");
    has("value_type", "255 int");
    has("name", "dotted_name'os.path' os.path");
    has("spread", "list_splat'*a'");
    has("str_part", "string'f\"v{a}w\"' 0 v string'f\"v{a}w\"' 0");
    has("str_part", "string'f\"v{a}w\"' 1 w string'f\"v{a}w\"' 0");
    assert!(rows["syntax_error"].iter().any(|r| r.starts_with("2 1 ")), "{:?}", rows["syntax_error"]);
    assert!(!rows["syntax_error"].iter().any(|r| r.starts_with("1 ")));
    has("line_count", "1 7");
    has("src_line", "1 3 'def f(a, b):  # tail'");
    has("line", "comparison_operator'a not in b' 5");
    has("col", "comparison_operator'a not in b' 8");
    has("end_line", "block 7");
    has("visit_index", "module 0");
    has("ast_depth", "module 0");
    // `def` is stored (kept); `return` and the parentheses are left out, so no token holds them.
    has("first_token", "function_definition 'def'");
    has("token_before", "identifier'f' 'def'");
    has("last_token", "return_statement'return x' identifier'x'");
    lacks("first_token", "return_statement'return x' 'return'");
    lacks("token_after", "identifier'f' '('");
}

/// Decision 0353 step 3: a node read of `core.rerail`'s per-node relations (`@rr_node_name`, `@rr_node_comment`, `@rr_node_strprefix`, through the batch's long-text binding) answers, for every
/// node, exactly the row the walk makes of it (`CoreRows::node`), and none where it makes none: a rule that binds the
/// node reads it instead of the relation's rows, and must read the same. `@rr_node_op_at(n, i)` answers `op_at`'s row
/// at each place, and `""` past the last.
#[test]
fn a_node_read_answers_the_row_the_walk_makes() {
    let src = "# top\nimport os.path as p\ndef f(a, b):  # tail\n    \"\"\"d\\x41\"\"\"\n    x = a not in b\n    y = 1 < x is not None <= -a\n    g(*a, f\"v{a}w\", 0xff, rb'z', obj.attr.c)\n    return x\n";
    let store = ContentStore::open(&temp("node-reads")).unwrap();
    let reads = ["node", "name", "comment", "strprefix", "op_at", crate::code_rule_dsl::facts::vtab::LONG_TEXT_NODES];
    let projection = Projection { shape: Shape::Core, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let docs = vec![document(1, "m.py", "python", src), document(2, "bad.py", "python", "x = (\n")];
    let sources = shaped(&store, docs, &projection).unwrap();
    let source = |name: &str| Arc::clone(&sources.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("no {name}")).1);
    let sym = |v: i64| store.atom_value(v as u32).unwrap().unwrap();
    let nodes = source("node");
    let long = source(crate::code_rule_dsl::facts::vtab::LONG_TEXT_NODES);
    let mut checked = 0;
    for (rel, read) in [("name", "rr_node_name"), ("comment", "rr_node_comment"), ("strprefix", "rr_node_strprefix")] {
        let s = source(rel);
        let made: HashMap<i64, String> = (0..s.len()).map(|r| (s.value(r, 0), sym(s.value(r, 1)))).collect();
        assert!(!made.is_empty(), "{rel}: the walk made rows");
        for r in 0..nodes.len() {
            let n = nodes.value(r, 1);
            assert_eq!(read_text(long.node_read(read, n, &[])), made.get(&n).cloned(), "{rel} of node {n}");
            checked += 1;
        }
    }
    let s = source("op_at");
    let mut ops: HashMap<i64, Vec<(i64, String)>> = HashMap::new();
    for r in 0..s.len() {
        ops.entry(s.value(r, 0)).or_default().push((s.value(r, 1), sym(s.value(r, 2))));
    }
    assert!(ops.values().any(|o| o.iter().any(|(_, t)| t == "not in")) && ops.values().any(|o| o.iter().any(|(_, t)| t == "is not")), "two-word operators: {ops:?}");
    for r in 0..nodes.len() {
        let n = nodes.value(r, 1);
        let mut made = ops.remove(&n).unwrap_or_default();
        made.sort();
        for i in 0..=made.len() {
            let want = made.get(i).map_or(String::new(), |(k, t)| {
                assert_eq!(*k, i as i64, "op_at of node {n}: places from 0");
                t.clone()
            });
            assert_eq!(read_text(long.node_read("rr_node_op_at", n, &[i as i64])), Some(want), "op_at of node {n} at {i}");
            checked += 1;
        }
    }
    assert!(checked > 100, "every node of both documents, {checked} reads");
}

/// `@rr_node_value` (`value`'s answer, decision 0174) reads its document's values in the one run its view entry points
/// at (`tape_rows::values`, `ViewDoc::values`, which the device reads too): for every node, W's plain reading of it
/// (`core::value_reader`, its last where it reads one twice), and none where it reads none.
#[test]
fn a_nodes_value_is_ws_plain_reading() {
    let src = "s = \"abc\"\nn = 42\nt = ('x', 1.5)\nu = s\nv = -7\nw = f\"q{n}\"\n";
    let store = ContentStore::open(&temp("node-values")).unwrap();
    let projection = Projection { derived: [VALUE_REQ.to_owned()].into_iter().collect(), ..Projection::core() };
    let docs = vec![document(1, "m.py", "python", src)];
    let sources = shaped(&store, docs, &projection).unwrap();
    let source = |name: &str| Arc::clone(&sources.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("no {name}")).1);
    let (nodes, long) = (source("node"), source(crate::code_rule_dsl::facts::vtab::LONG_TEXT_NODES));
    // W's reading, of a tape of its own: by tape node, its last plain value.
    let mut want: HashMap<u32, String> = HashMap::new();
    let Some((tape, file)) = document(1, "m.py", "python", src).tape else { panic!("a tape") };
    core::value_reader().expect("the boot's value reader").values(&tape, file.as_ref(), true, false, &mut |followed, ordinal, v, _| {
        if !followed && let Some(v) = v {
            want.insert(ordinal, v);
        }
    });
    assert!(want.values().any(|v| v.contains("abc")) && want.values().any(|v| v == "42"), "W reads the literals: {want:?}");
    let mut got: HashMap<u32, String> = HashMap::new();
    for r in 0..nodes.len() {
        let n = nodes.value(r, 1);
        if let Some(v) = read_text(long.node_read("rr_node_value", n, &[])) {
            got.insert(n as u32, v);
        }
    }
    let want: HashMap<u32, String> = want.into_iter().filter(|(x, _)| (0..nodes.len()).any(|r| nodes.value(r, 1) as u32 == *x)).collect();
    assert!(!want.is_empty(), "W's values are of numbered nodes");
    assert_eq!(got, want, "every node's value is W's reading");
}

/// The shape follows the program: one that includes `core.rerail` reads `core.rerail`'s, one that declares its base
/// relations itself (T's, the converter's) T's.
#[test]
fn programs_that_include_core_rr_read_its_shape() {
    let core = std::fs::read_to_string(crate::code_rule_dsl::logic::rr::library().join("core.rerail")).unwrap();
    let with = crate::code_rule_dsl::logic::rr::parse_version(&format!("{core}\n.decl q(n: node)\nq(n) :- comment(n, _).\n.output q\n")).unwrap();
    assert_eq!(crate::code_rule_dsl::logic::plan::text_demand::projection_of(&with, BTreeSet::new()).shape, Shape::Core);
    let without = crate::code_rule_dsl::logic::rr::parse_version(".decl text(n: number, s: symbol)\n.input text\n.decl q(n: number)\nq(n) :- text(n, _).\n.output q\n").unwrap();
    assert_eq!(crate::code_rule_dsl::logic::plan::text_demand::projection_of(&without, BTreeSet::new()).shape, Shape::T);
}

/// End to end through the corpus runner, a program that includes `core.rerail`: its options, `@dot` with an empty head,
/// `@lower` in Unicode, and comments as `core.rerail`'s nodes.
#[test]
fn core_rr_programs_read_options_and_functors() {
    use crate::code_rule_dsl::logic::plan::corpus;
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("core-rr");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.py"), "# hello\nx = 1\n").unwrap();
    let core = std::fs::read_to_string(crate::code_rule_dsl::logic::rr::library().join("core.rerail")).unwrap();
    let program = format!(
        r#"{core}
.decl part(a: symbol, b: symbol)
part("", "b"). part("a", "b").
.decl dotted(s: symbol)
dotted(s) :- part(a, b), s = @dot(a, b).
.decl low(s: symbol)
low(s) :- option("name", v), s = @lower(v).
.decl item(i: number, v: symbol)
item(i, v) :- option_item("list", i, v).
.decl said(s: symbol)
said(s) :- comment(_, s).
.output dotted, low, item, said
"#
    );
    let out = dir.join("out");
    let options = serde_json::json!({"name": "ÀB", "list": ["x", "y"]});
    corpus::run_with_options(&[program.as_str()], &dir, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18, &Default::default(), &options).unwrap();
    let read = |rel: &str| crate::code_rule_dsl::logic::plan::output::shown(&out, rel).unwrap();
    assert_eq!(read("dotted"), [["a.b"], ["b"]]);
    assert_eq!(read("low"), [["àb"]]);
    assert_eq!(read("item"), [["0", "x"], ["1", "y"]]);
    assert_eq!(read("said"), [["hello"]]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// `within(n, a)` with both given is a test (t50 step 4, `Source::holds`): it holds exactly where `a` is on `n`'s
/// chain of parents, and makes no row. `lookup_all` (the composite probe that reads the row) agrees.
#[test]
fn within_with_both_given_is_an_interval_test() {
    let store = ContentStore::open(&temp("within-holds")).unwrap();
    let docs: Vec<Document> = documents().into_iter().take(3).collect();
    let (batch, _, _, _) = Batch::build(&store, docs, &Projection::default(), &[], &[], false).unwrap();
    let nodes = batch.nodes().total();
    let place = |r: usize| {
        let doc = batch.nodes().doc_of(r, rerail_clif::view_reads::NO_DOC);
        (doc, r - batch.nodes().at(doc))
    };
    use crate::code_rule_dsl::facts::vtab::Source;
    // A sample of nodes against every node (8,398 nodes: every pair is 70 M tests).
    {
        let within = within::Within::new(Arc::clone(&batch), within::Mode::Tree);
        let format = "held";
        assert!(within.composite(), "both columns at once");
        let stride = 31;
        let (mut held, mut pairs) = (0usize, 0usize);
        for n in (0..nodes).step_by(stride) {
            for a in 0..nodes {
                let ((dn, ln), (da, la)) = (place(n), place(a));
                let p = &batch.docs[dn];
                let mut up = p.parent(ln);
                while up != NONE && up as usize != la {
                    up = p.parent(up as usize);
                }
                let want = dn == da && up != NONE;
                let eq = [(0, batch.id(n, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO })), (1, batch.id(a, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO }))];
                assert_eq!(within.holds(&eq), Some(want), "{format:?}: node rows {n} below {a}");
                held += usize::from(want);
                pairs += 1;
            }
        }
        assert!(held > nodes / stride && held < pairs, "{format:?}: some pairs hold, not all ({held} of {pairs})");
        assert!(!within.is_solved() && within.made_rows() == 0, "{format:?}: the test made no row");
        // The composite probe reads the pair's row: one where the test holds.
        for (n, a) in [(nodes - 1, 0), (1, 0), (0, 1)] {
            let eq = [(0, batch.id(n, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO })), (1, batch.id(a, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO }))];
            assert_eq!(within.lookup_all(&eq).unwrap().len(), usize::from(within.holds(&eq).unwrap()), "{format:?}: {n} below {a}");
        }
    }
    // As a chunk binds it (`values::Layered`, every source of a chunk's run): the same test, no row made.
    {
        let within = Arc::new(within::Within::new(Arc::clone(&batch), within::Mode::Tree));
        let layered = super::values::Layered::new("within", Arc::clone(&within) as Arc<dyn Source>, Default::default());
        for n in (0..nodes).step_by(97) {
            for a in (0..nodes).step_by(13) {
                let eq = [(0, batch.id(n, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO })), (1, batch.id(a, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO }))];
                assert_eq!(layered.holds(&eq), within.holds(&eq), "layered: node rows {n} below {a}");
            }
        }
        assert!(within.made_rows() == 0, "layered: the test made no row");
        // Probed by both columns at once, as the base is: the step's index is composite, which asks the test.
        assert!(layered.composite(), "layered: both columns at once");
        for (n, a) in [(nodes - 1, 0), (1, 0), (0, 1)] {
            let eq = [(0, batch.id(n, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO })), (1, batch.id(a, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO }))];
            assert_eq!(layered.lookup_all(&eq), within.lookup_all(&eq), "layered: {n} below {a}");
        }
    }
}

/// `within` and `span_within` (decision 0050) hold exactly the pairs that comparing every pair of one document's
/// nodes gives (preorder intervals for the tree, spans for the other): looked up by either column, and scanned.
/// The documents with errors and empty bodies bring nodes of zero width.
#[test]
fn within_holds_exactly_the_contained_pairs() {
    // The tree's containment reads the documents' tapes (decision 0293), in each format they are made in.
    use crate::code_rule_dsl::tape::formats::{Format, as_run};
    for format in Format::ALL {
        as_run(format, || contained_pairs_in(format));
    }
}

/// `within_holds_exactly_the_contained_pairs` over documents whose tapes are made in `format`: the tree's
/// containment read off them, and spans (which read the facts) once, in format 16.
fn contained_pairs_in(format: crate::code_rule_dsl::tape::formats::Format) {
    use crate::code_rule_dsl::tape::formats::Format;
    let store = ContentStore::open(&temp(&format!("within{}", format.name()))).unwrap();
    let mut docs: Vec<Document> = documents().into_iter().take(3).collect();
    for (at, source) in ["x = (1,\nif y:\n", "def f(a, b:\n    return [a for\n", "", "class C:\n"].into_iter().enumerate() {
        let path = format!("broken{at}.py");
        let facts = facts(&path, source);
        docs.push(Document { key: (10 + at) as u32, core: format!("/w#core:{path}"), digest: core::digest(&facts), path, facts, tape: None, guest: None, module: None, unpackaged: false });
    }
    let (batch, _, _, _) = Batch::build(&store, docs, &Projection::default(), &[], &[], false).unwrap();
    let nodes = batch.nodes().total();
    let id = |r: usize| batch.id(r, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO });
    // Borrow the demanded columns once, as a bulk consumer does. Keep lazy initialization
    // out of the exhaustive reference loop; that loop checks the relation, not setup cost.
    let axes: Vec<Vector<u32>> = batch.docs.iter().map(|p| p.places().map(|(_, _, d)| d).collect()).collect();
    // (document, local, size, depth, start, end) of node row r.
    // Read once: the reference loop below visits every pair.
    let rows: Vec<_> = (0..nodes)
        .map(|r| {
            let doc = batch.nodes().doc_of(r, rerail_clif::view_reads::NO_DOC);
            let (p, local) = (&batch.docs[doc], r - batch.nodes().at(doc));
            let (start, end) = p.f().span(p.node(local as u32));
            (p.key(), local, p.size(local) as usize, axes[doc][local] as usize, start, end)
        })
        .collect();
    let at = |r: usize| rows[r];
    let zero = (0..nodes).filter(|&r| at(r).4 == at(r).5).count();
    assert!(zero > 0, "the broken documents have nodes of zero width");
    let cpu = || { let (u, s) = crate::code_rule_dsl::prof::thread_usage(); u + s };
    let (mut reference_cpu, mut relation_cpu) = (0.0, 0.0);
    assert!(batch.docs.iter().all(|p| p.facts.tape.is_some()), "every document holds its tape");
    let modes: &[within::Mode] = if format == Format::F16 { &[within::Mode::Tree, within::Mode::Span] } else { &[within::Mode::Tree] };
    for &mode in modes {
        let before_reference = cpu();
        let mut expected = BTreeSet::new();
        for a in 0..nodes {
            for b in 0..nodes {
                let ((da, la, _, _, sa, ea), (db, lb, zb, _, sb, eb)) = (at(a), at(b));
                let holds = da == db
                    && match mode {
                        within::Mode::Tree => lb < la && la <= lb + zb,
                        within::Mode::Span => sb <= sa && ea <= eb,
                        within::Mode::Axis(_) => unreachable!("the axes have their own test"),
                    };
                if holds {
                    expected.insert((id(a), id(b)));
                }
            }
        }
        reference_cpu += cpu() - before_reference;
        {
            let within = within::Within::new(Arc::clone(&batch), mode);
            let before_relation = cpu();
            let rows = |rows: Vector<usize>| -> BTreeSet<(i64, i64)> { rows.into_iter().map(|r| (within.value(r, 0), within.value(r, 1))).collect() };
            let ids: Vector<i64> = (0..nodes).map(id).collect();
            // By outer first (half the nodes), then by inner, then the scan: rows made by one lookup serve the others.
            let half: BTreeSet<i64> = ids[..nodes / 2].iter().copied().collect();
            assert_eq!(rows(within.lookup(1, &ids[..nodes / 2]).unwrap()), expected.iter().filter(|(_, b)| half.contains(b)).copied().collect());
            assert_eq!(rows(within.lookup(0, &ids).unwrap()), expected);
            assert_eq!(rows(within.lookup(1, &ids).unwrap()), expected);
            assert_eq!(rows((0..within.len()).collect()), expected);
            // Each pair's documents (`documents_of`) are its ids' documents, as the batch names a cell's (decision 0724
            // §9; a span's its key).
            for c in 0..2 {
                use crate::code_rule_dsl::facts::vtab::Cells;
                let mut docs = Vec::new();
                within.documents_of(c, &mut |r, d| docs.push((r, d)));
                let read: Vec<(usize, i64)> = (0..within.len()).map(|r| (r, within.value(r, c))).map(|(r, v)| (r, batch.document(v).unwrap_or(v))).collect();
                assert_eq!(docs, read, "column {c}: documents_of");
            }
            // Each node's containers are made once: the inner side's rows are exactly the pairs.
            assert_eq!(within.lookup(0, &ids).unwrap().len(), expected.len());
            let own = usize::from(mode == within::Mode::Span);
            assert_eq!(within.estimated_len(), (0..nodes).map(|r| at(r).3 + own).sum::<usize>());
            if mode == within::Mode::Tree {
                assert_eq!(within.len(), expected.len(), "the tree's rows are its estimate");
            }
            // Read whole first (the device's keyed read, decision 0277): the tree by the batch's solve, every pair once,
            // and the lookups after it read the same rows; spans have no solve.
            let whole = within::Within::new(Arc::clone(&batch), mode);
            assert_eq!(whole.complete_rows(), mode == within::Mode::Tree, "containment is solved for the batch, spans are not");
            if mode == within::Mode::Tree {
                let rows = |rows: Vector<usize>| -> BTreeSet<(i64, i64)> { rows.into_iter().map(|r| (whole.value(r, 0), whole.value(r, 1))).collect() };
                assert_eq!(whole.len(), expected.len());
                assert_eq!(rows((0..whole.len()).collect()), expected);
                assert_eq!(rows(whole.lookup(0, &ids).unwrap()), expected);
                assert_eq!(rows(whole.lookup(1, &ids).unwrap()), expected);
            }
            relation_cpu += cpu() - before_relation;
        }
    }
    eprintln!("CONTAINMENT CHECK: {nodes} nodes, reference {reference_cpu:.6} CPU s, relation and comparisons {relation_cpu:.6} CPU s");
}

/// The kind-set axes (`within::Axis`: `nearest`, `inside`, `has`) hold exactly the pairs a brute-force walk of each
/// node's strict ancestors gives, looked up by either column and scanned, and their statistics count the rows.
#[test]
fn the_kind_set_axes_hold_exactly_their_pairs() {
    // Each read off the documents' tapes in each format they are made in (decision 0293).
    use crate::code_rule_dsl::tape::formats::{Format, as_run};
    for format in Format::ALL {
        as_run(format, || axes_pairs_in(format));
    }
}

/// `nearest(n, a, set, c)` looked up by `n` makes each node's row by climbing from it (`NearestChild::climbed`), as the
/// CPU join program read it, with no solve of the batch: every node's row is the solve's, in each tape format.
#[test]
fn a_nearest_child_looked_up_by_its_node_is_the_solves_row() {
    use crate::code_rule_dsl::tape::formats::{Format, as_run};
    for format in Format::ALL {
        as_run(format, || nearest_child_lookups_in(format));
    }
}

/// `a_nearest_child_looked_up_by_its_node_is_the_solves_row` over documents whose tapes are made in `format`.
fn nearest_child_lookups_in(format: crate::code_rule_dsl::tape::formats::Format) {
    use crate::code_rule_dsl::facts::vtab::Source;
    let store = ContentStore::open(&temp(&format!("near-child{}", format.name()))).unwrap();
    let docs: Vec<Document> = documents().into_iter().take(4).collect();
    let (batch, _, _, _) = Batch::build(&store, docs, &Projection::default(), &[], &[], false).unwrap();
    let nodes = batch.nodes().total();
    let id = |r: usize| batch.id(r, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO });
    let kind = |r: usize| {
        let (p, local) = batch.locate(View::Node, r, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO });
        let code = core::kind_code(p.f().kind(p.node(local as u32)));
        i64::from(core::kind_atom(p.tag(), batch.dialects[p.tag()].canonical.get(usize::from(code)).copied().unwrap_or(code)))
    };
    // Nested kinds: the root's and two from inside the documents.
    let mut set: Vec<i64> = [0, nodes / 3, nodes / 2].map(kind).to_vec();
    set.sort_unstable();
    set.dedup();
    let binding = crate::code_rule_dsl::facts::nearest::Binding::Cpu;
    let looked = within::NearestChild::new(Arc::clone(&batch), &set, binding);
    let solved = within::NearestChild::new(Arc::clone(&batch), &set, binding);
    assert!(solved.complete_rows(), "a reader of every row chooses the solve");
    let all = [0, 1, 2, 3];
    let row = |s: &within::NearestChild, n: usize| {
        s.lookup(0, &[id(n)]).unwrap().iter().map(|&r| {
            let mut out = [0i64; 4];
            s.row_at(r, &all, &mut out);
            assert_eq!(all.map(|c| s.value(r, c)), out, "{format:?}: node row {n}: a row read by column is read whole");
            out
        }).collect::<Vec<_>>()
    };
    let mut rows = 0;
    let mut all_rows: Vec<[i64; 4]> = Vec::new();
    for n in 0..nodes {
        let want = row(&solved, n);
        assert_eq!(row(&looked, n), want, "{format:?}: node row {n}");
        rows += want.len();
        all_rows.extend(want);
    }
    assert!(rows > nodes / 4 && rows < nodes, "{format:?}: most nodes have a row, not all ({rows} of {nodes})");
    // By `a`, the descent from it (`below_member`), and by `a` with the child's field given (`lookup_eq`): the
    // solve's rows of that `a`, each once, on a source that never solved and on one whose `n` side was looked up.
    let read = |s: &within::NearestChild, rs: Vector<usize>| {
        let mut out: Vec<[i64; 4]> = rs.iter().map(|&r| all.map(|c| s.value(r, c))).collect();
        out.sort_unstable();
        out
    };
    let by_a = within::NearestChild::new(Arc::clone(&batch), &set, binding);
    let mut members = 0;
    for a in 0..nodes {
        let mut want: Vec<[i64; 4]> = all_rows.iter().filter(|r| r[1] == id(a)).copied().collect();
        want.sort_unstable();
        members += usize::from(!want.is_empty());
        for s in [&by_a, &looked] {
            assert_eq!(read(s, s.lookup(1, &[id(a)]).unwrap()), want, "{format:?}: the rows below node row {a}");
        }
        for f in want.iter().map(|r| r[3]).collect::<BTreeSet<_>>() {
            let of_f: Vec<[i64; 4]> = want.iter().filter(|r| r[3] == f).copied().collect();
            assert_eq!(read(&by_a, by_a.lookup_eq(1, id(a), &[(3, f)]).unwrap()), of_f, "{format:?}: node row {a}'s rows by field {f}");
        }
    }
    assert!(members > 1, "{format:?}: several members have rows ({members})");
    assert!(!by_a.is_solved(), "{format:?}: looked up by a with no solve");
    assert!(!looked.is_solved(), "{format:?}: looked up with no solve");
    assert!(solved.is_solved(), "{format:?}: the other read the solve");
    assert_eq!(solved.len(), rows, "{format:?}: the solve holds the rows looked up");
}

/// `the_kind_set_axes_hold_exactly_their_pairs` over documents whose tapes are made in `format`.
fn axes_pairs_in(format: crate::code_rule_dsl::tape::formats::Format) {
    use crate::code_rule_dsl::facts::core::kind_atom;
    let store = ContentStore::open(&temp(&format!("axes{}", format.name()))).unwrap();
    let mut docs: Vec<Document> = documents().into_iter().take(4).collect();
    // A document with ERROR nodes: an ERROR node's kind is ERROR's atom (`Facts::kind`, slot 0), whatever kind its tape
    // entry holds: a member of a set that names ERROR, on the host, the device and the tape's code set alike (0289).
    let source = "def f(:\n    return [1, 2\nclass C:\n    x = (\ny = f(1) + g(2)\n";
    let broken = facts("broken.py", source);
    assert!(broken.alone(|b| b.errors().iter().any(|&id| b.flags(id) & 8 != 0)), "broken.py has ERROR nodes");
    docs.push(Document { key: 4, core: "/w#core:broken.py".into(), digest: core::digest(&broken), path: "broken.py".into(), facts: broken, tape: None, guest: None, module: None, unpackaged: false });
    let (batch, _, _, _) = Batch::build(&store, docs, &Projection::default(), &[], &[], false).unwrap();
    let nodes = batch.nodes().total();
    let id = |r: usize| batch.id(r, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO });
    // (document, local, size) and kind atom of node row r.
    let at = |r: usize| {
        let (p, local) = batch.locate(View::Node, r, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO });
        (p.key(), local, p.size(local) as usize)
    };
    let kind = |r: usize| {
        let (p, local) = batch.locate(View::Node, r, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO });
        let code = crate::code_rule_dsl::facts::core::kind_code(p.f().kind(p.node(local as u32)));
        i64::from(kind_atom(p.tag(), batch.dialects[p.tag()].canonical.get(usize::from(code)).copied().unwrap_or(code)))
    };
    // Nested kinds: the root's, and two from inside the documents; and every kind of broken.py's nodes, ERROR's
    // among them.
    let mut set: Vector<i64> = Vector::from([0, nodes / 3, nodes / 2].map(kind));
    set.extend((batch.nodes().at(4)..nodes).map(kind));
    set.sort_unstable();
    set.dedup();
    // Each row's place and membership read once: the brute force below is quadratic in the rows.
    let place: Vec<(u32, usize, usize)> = (0..nodes).map(at).collect();
    // An ERROR node (its atom's slot 0) is a member, since the set names ERROR (`Within::member`).
    let error = |k: i64| k % i64::from(crate::code_rule_dsl::facts::core::KIND_STRIDE) == 0;
    assert!(set.iter().any(|&k| error(k)), "the set names ERROR");
    let member: Vec<bool> = (0..nodes).map(&kind).map(|k| set.contains(&k)).collect();
    assert!((0..nodes).any(|r| error(kind(r)) && member[r]), "an ERROR node is a member");
    let below = |n: usize, a: usize| {
        let ((dn, ln, _), (da, la, za)) = (place[n], place[a]);
        dn == da && la < ln && ln <= la + za
    };
    // Each axis's pairs by brute force, once: a node's nearest member ancestor is its deepest (the latest in
    // preorder of the ancestors).
    let expected_of = |axis: within::Axis| -> BTreeSet<(i64, i64)> {
        let mut expected = BTreeSet::new();
        for n in 0..nodes {
            let mut nearest: Option<usize> = None;
            for a in 0..nodes {
                if !below(n, a) {
                    continue;
                }
                match axis {
                    within::Axis::Inside if member[a] => {
                        expected.insert((id(n), id(a)));
                    }
                    within::Axis::Has if member[n] => {
                        expected.insert((id(n), id(a)));
                    }
                    within::Axis::Nearest if member[a] && nearest.is_none_or(|b| place[b].1 < place[a].1) => nearest = Some(a),
                    _ => {}
                }
            }
            if let Some(a) = nearest {
                expected.insert((id(n), id(a)));
            }
        }
        expected
    };
    use crate::code_rule_dsl::typing::file_local::Binding;
    // Each axis made per looked-up node, and with the batch's solve chosen (decision 0143) on the CPU and on Metal.
    assert!(batch.docs.iter().all(|p| p.facts.tape.is_some()), "the axes read every document's tape");
    let ways = [(Binding::Cpu, false), (Binding::Cpu, true), (Binding::Metal, true)];
    let axes = [within::Axis::Nearest, within::Axis::Inside, within::Axis::Has];
    let expected_by: Vec<BTreeSet<(i64, i64)>> = axes.iter().map(|&a| expected_of(a)).collect();
    let cases = axes.into_iter().zip(&expected_by).flat_map(|a| ways.map(|w| (a, w)));
    for ((axis, expected), (binding, solve)) in cases {
        let expected = expected.clone();
        let source = within::Within::axis(Arc::clone(&batch), axis, &set, binding);
        if solve {
            source.expect_lookups(0, 1e12);
        }
        assert!(!expected.is_empty());
        let rows = |rows: Vector<usize>| -> BTreeSet<(i64, i64)> { rows.into_iter().map(|r| (source.value(r, 0), source.value(r, 1))).collect() };
        let ids: Vector<i64> = (0..nodes).map(id).collect();
        let half: BTreeSet<i64> = ids[..nodes / 2].iter().copied().collect();
        let case = format!("{axis:?} on {binding:?}, solved {solve}, format {format:?}");
        assert_eq!(rows(source.lookup(1, &ids[..nodes / 2]).unwrap()), expected.iter().filter(|(_, a)| half.contains(a)).copied().collect(), "{case}");
        assert_eq!(rows(source.lookup(0, &ids).unwrap()), expected, "{case}");
        assert_eq!(rows(source.lookup(1, &ids).unwrap()), expected, "{case}");
        assert_eq!(rows((0..source.len()).collect()), expected, "{case}");
        assert_eq!(source.len(), expected.len());
        assert_eq!(source.estimated_len(), expected.len(), "an axis's rows are counted from the tree");
        let stats = source.statistics().unwrap();
        assert!(stats.iter().all(|(_, rows, ndv, _, _)| *rows == expected.len() as i64 && *ndv <= *rows));
    }
}

/// A lookup by kind (or tape node) where the document is bound too stays in that document: over 128 copies of a
/// file, `node WHERE d = ? AND kind = ?` reads one copy's calls, not every copy's (rechecked against `d`).
#[test]
fn lookups_with_a_bound_document_read_that_document_only() {
    let store = ContentStore::open(&temp("doc-lookups")).unwrap();
    let db = Connection::open_in_memory().unwrap();
    let modules = Modules::default();
    let source = "f(1)\ng(2)\nh(f(3))\n";
    let docs: Vec<Document> = (1..=128).map(|k| document(k, &format!("m{k}.py"), "python", source)).collect();
    for (name, source) in sources(&store, docs).unwrap() {
        modules.bind(&db, name, source).unwrap();
    }
    let python: GrammarDialect = dialect_by_label("python").unwrap();
    let call = core::kind_atom(tape_tag(python).unwrap(), python.kinds().kind_id("call"));
    let count = |sql: &str| db.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
    let node = modules.get("node").unwrap();
    let before = node.counters().candidates.load(std::sync::atomic::Ordering::Relaxed);
    assert_eq!(count(&format!("SELECT count(*) FROM node WHERE d = 7 AND kind = {call}")), 4);
    let read = node.counters().candidates.load(std::sync::atomic::Ordering::Relaxed) - before;
    assert_eq!(read, 4, "one document's calls, not 128 documents'");
    // The same answer with the document only rechecked.
    assert_eq!(count(&format!("SELECT count(*) FROM node WHERE +d = 7 AND kind = {call}")), 4);
    assert_eq!(count(&format!("SELECT count(*) FROM node WHERE d = 999 AND kind = {call}")), 0);
    let core = modules.get("core_node").unwrap();
    let t: i64 = count("SELECT t FROM core_node WHERE d = 3 LIMIT 1 OFFSET 2");
    let before = core.counters().candidates.load(std::sync::atomic::Ordering::Relaxed);
    assert_eq!(count(&format!("SELECT count(*) FROM core_node WHERE d = 3 AND t = {t}")), 1);
    assert_eq!(core.counters().candidates.load(std::sync::atomic::Ordering::Relaxed) - before, 1);
}


#[test]
#[cfg(feature = "python-syntax-error")]
fn python_grammar_verdict_is_demanded_and_shared_across_projections() {
    let store = ContentStore::open(&temp("python-verdict")).unwrap();
    let doc = document(0, "a.py", "python", "print \"legacy\"\n");
    // A document is made on its batch's first read of it (decision 0494): each batch here reads one relation whole.
    let read = |projection: &Projection, rel: &str| {
        let sources = shaped(&store, vec![doc.clone()], projection).unwrap();
        sources.iter().find(|(n, _)| *n == rel).unwrap_or_else(|| panic!("no {rel}")).1.len()
    };
    let source_only = Projection { reads: Some(["source".into(), "text".into()].into()), ..Projection::core() };
    read(&source_only, "text");
    assert!(doc.facts.python_syntax.get().is_none(), "raw text must not request grammar validation");
    let ast = Projection { reads: Some(["syntax_error".into()].into()), ..Projection::core() };
    read(&ast, "syntax_error");
    let verdict = doc.facts.python_syntax.get().expect("demanded verdict");
    assert!(matches!(verdict, Ok(Some(_))));
    read(&ast, "syntax_error");
    assert!(std::ptr::eq(verdict, doc.facts.python_syntax.get().unwrap()), "the tape owns one shared verdict");
}

/// Where `ast.parse` raises no `SyntaxError` (a format spec's escape it cannot decode raises `UnicodeDecodeError`),
/// W's worker fails its batch: so does a batch reading CPython's verdict or facts of that document.
#[test]
#[cfg(feature = "python-syntax-error")]
fn a_raising_ast_parse_fails_the_batch() {
    let store = ContentStore::open(&temp("python-raises")).unwrap();
    for read in ["syntax_error", "cpython_syntax_error", "literal_json", "dump_sha256"] {
        let doc = document(0, "a.py", "python", "x = f\"{y:\\x}\"\n");
        let projection = Projection { reads: Some([read.into()].into()), ..Projection::core() };
        // The document is made on the first read (decision 0494): the source read reports why it failed.
        let sources = shaped(&store, vec![doc], &projection).unwrap();
        let source = &sources.iter().find(|(n, _)| *n == read).unwrap_or_else(|| panic!("no {read}")).1;
        let _ = source.len();
        let error = source.failure().unwrap_or_else(|| panic!("{read}: the batch fails"));
        assert!(error.contains("a.py: CPython's ast.parse raises UnicodeDecodeError: 'unicodeescape' codec"), "{read}: {error}");
    }
    let doc = document(0, "a.py", "python", "x = f\"{y:\\x}\"\n");
    let text = Projection { reads: Some(["source".into(), "text".into()].into()), ..Projection::core() };
    let sources = shaped(&store, vec![doc], &text).unwrap();
    let source = &sources.iter().find(|(n, _)| *n == "text").unwrap().1;
    let _ = source.len();
    assert!(source.failure().is_none(), "a text read needs no verdict");
}

/// Literal values and positions are one demanded producer; a names-only rule must not build either table.
#[test]
fn unread_python_literal_columns_are_not_materialized() {
    let store = ContentStore::open(&temp("literal-demand")).unwrap();
    let doc = document(0, "a.py", "python", "x = 'plain'\ny = f'left{x}right'\n");
    let names = Projection { reads: Some(["name".into()].into()), ..Projection::core() };
    let rows = shaped(&store, vec![doc.clone()], &names).unwrap();
    for rel in ["str_part", "str_part_start", "str_part_word"] {
        assert_eq!(rows.iter().find(|(name, _)| *name == rel).unwrap().1.len(), 0, "{rel}");
    }
    let literals = Projection { reads: Some(["str_part".into(), "str_part_start".into()].into()), ..Projection::core() };
    let rows = shaped(&store, vec![doc.clone()], &literals).unwrap();
    for rel in ["str_part", "str_part_start"] {
        assert_eq!(rows.iter().find(|(name, _)| *name == rel).unwrap().1.len(), 3, "{rel}");
    }
    assert_eq!(rows.iter().find(|(name, _)| *name == "str_part_word").unwrap().1.len(), 0);
    let words = Projection { reads: Some(["str_part_word".into()].into()), ..Projection::core() };
    let rows = shaped(&store, vec![doc], &words).unwrap();
    assert_eq!(rows.iter().find(|(name, _)| *name == "str_part_word").unwrap().1.len(), 3);
    for rel in ["str_part", "str_part_start"] {
        assert_eq!(rows.iter().find(|(name, _)| *name == rel).unwrap().1.len(), 0, "{rel}");
    }
}


#[test]
fn long_container_text_is_materialized_only_for_the_consumers_that_demand_it() {
    let store = ContentStore::open(&temp("container-text-demand")).unwrap();
    let source = format!("items = [{}]\n", "1,".repeat(1000));
    let doc = document(0, "a.py", "python", &source);
    let prelude = std::fs::read_to_string(crate::code_rule_dsl::logic::rr::library().join("core.rerail")).unwrap();
    for (body, source_needed, line_needed) in [
        ("out(t) :- document_source(_, sp), kind(n, \"identifier\"), text(n, t).", false, false),
        // A line's text, its document's source's too, is its own relation's (`line_text`, decision 0724 step 3).
        (".decl copied(sp: line)\ncopied(s) :- document_source(_, s).\nout(t) :- copied(s), alias = s, line_text(alias, t).", true, false),
        (".decl copied(sp: line)\ncopied(s) :- document_line(_, s).\nout(t) :- copied(s), line_text(s, t).", false, true),
        (".decl copied(sp: line)\ncopied(s) :- document_source(_, s).\ncopied(s) :- document_line(_, s).\nout(t) :- copied(s), line_text(s, t).", true, true),
        ("out(\"missing\") :- document_source(_, sp), !line_text(sp, _).", true, false),
        ("out(t) :- document_source(_, sp), match_all(\"(?<hit>items)\", sp), text(hit, t).", false, false),
    ] {
        let program = crate::code_rule_dsl::logic::rr::parse_version(&format!("{prelude}\n.decl out(t: symbol)\n{body}\n.output out\n")).unwrap();
        let projection = crate::code_rule_dsl::logic::plan::text_demand::projection_of(&program, ["source", "src_line", "text", "line_text", "rx_span"].into_iter().map(str::to_owned).collect());
        let rows = shaped(&store, vec![doc.clone()], &projection).unwrap();
        let relation = |name| &rows.iter().find(|(n, _)| *n == name).unwrap().1;
        // A line's text made is a `line_text` row of its id, none where no rule reads it.
        let line_text = rows.iter().find(|(n, _)| *n == "line_text").map(|(_, s)| Arc::clone(s));
        let has_text = |loc| line_text.as_ref().is_some_and(|t| (0..t.len()).any(|row| t.value(row, 0) == loc));
        assert_eq!(has_text(relation("source").value(0, 1)), source_needed, "source: {body}");
        assert_eq!(has_text(relation("src_line").value(0, 2)), line_needed, "line: {body}");
    }
}

/// A document whose values W reads none of (a format's: JSON) has its literal values from `core_rr`, each by its
/// node's document (`CoreRows::values_of`): a node's cell names its document by its page, not its high bits (decision
/// 0724 §9), so a document keyed past 0 had none.
#[test]
fn a_formats_literal_values_are_its_documents() {
    use crate::code_rule_dsl::facts::vtab::Cells;
    let store = ContentStore::open(&temp("format-values")).unwrap();
    let docs = vec![document(1, "a.py", "python", "x = 1\n"), document(2, "b.json", "json", "{\"a\": 1, \"b\": \"x\"}\n")];
    let projection = Projection { reads: Some(["value"].map(str::to_owned).into_iter().collect()), ..Projection::core() };
    let (batch, relations, _, _) = Batch::build(&store, docs, &projection, &[], &[], false).unwrap();
    let value = &relations.iter().find(|(n, _)| *n == "value").expect("the value relation").1;
    let json = (0..value.len()).filter(|&r| batch.document(value.value(r, 0)) == Some(2)).count();
    assert!(json >= 2, "the JSON document's literals: {json} of {} rows", value.len());
}

#[test]
fn candidate_demands_preserve_document_scope_and_receiver_independence() {
    let store=ContentStore::open(&temp("candidate-scope")).unwrap();
    let source="import requests\nrequests.get('top')\nasync def f():\n requests.get('url')\n factory().open()\n def nested():\n  requests.get('sync')\n";
    let docs=vec![document(1,"a.py","python",source),document(2,"b.py","python",source)];
    let projection=Projection{reads:Some(["doc","node","line"].into_iter().map(str::to_owned).collect()),..Projection::core()};
    let (batch,relations,_,(strings,_))=Batch::build(&store,docs.clone(),&projection,&[],&[],false).unwrap();
    assert!(!strings.iter().any(|s|s=="url" || s=="requests" || s==source),"unrequested AST strings must not be interned");
    // No rows: `text` is a view and `op_at` a read of the tape (0656 step 4, 0353 row 7), the others are empty.
    for name in ["text","name","str","value","op_at"] {
        assert_eq!(relations.iter().find(|(n,_)|*n==name).map_or(0,|r|r.1.len()),0,"{name}");
    }
    assert!(!relations.iter().any(|(n,_)|*n=="text"),"text is a view: no relation made");
    let targets=BTreeSet::from(["requests.get".to_owned()]);
    let rows=batch.python_candidates(&[2],&targets,"async_function","open").unwrap();
    let int=|v:&rusqlite::types::Value|if let rusqlite::types::Value::Integer(n)=v{*n}else{panic!("candidate must be typed")};
    assert_eq!(rows.len(),2);
    // Each in document 2, as its cell's batch names it (decision 0724 §9).
    use crate::code_rule_dsl::facts::vtab::Cells;
    assert!(rows.iter().all(|r|batch.document(int(&r[0]))==Some(2)));
    assert_eq!(rows.iter().filter(|r|int(&r[2])>=0).count(),1);
    assert_eq!(rows.iter().filter(|r|int(&r[3])>=0).count(),1);
    let receivers=batch.python_candidates(&[2],&BTreeSet::new(),"async_function","open").unwrap();
    assert_eq!(receivers.len(),1);assert_eq!(int(&receivers[0][2]),-1);
    assert!(batch.python_candidates(&[],&targets,"async_function","open").unwrap().is_empty());
    let all=batch.python_candidates(&[1,2],&targets,"async_function","open").unwrap();assert_eq!(all.len(),4);
    let (full,_,_,_)=Batch::build(&store,docs,&Projection::core(),&[],&[],false).unwrap();
    assert_eq!(all,full.python_candidates(&[1,2],&targets,"async_function","open").unwrap(),"projection must preserve node identity");
}

#[test]
fn projection_axes_and_token_spans_are_read_without_renumbering() {
    let f = facts("a.py", "f(a + 1)\ng(b)\n");
    let dialect = Dialect::new(tape_tag(GrammarDialect::Python).unwrap()).unwrap();
    let p = Projected::new(7, Arc::clone(&f), Some(&dialect), Shape::Core, false, None);
    // Independent eager reference: the named nodes' tokens in preorder (by start: they do not overlap), then source
    // and lines.
    let mut expected = Vec::new();
    for (_, id) in p.nodes() {
        for c in p.f().children(id) {
            if !p.f().named(c) && p.f().end(c) > p.f().start(c) { expected.push([p.f().start(c), p.f().end(c)]); }
        }
    }
    expected.sort_unstable();
    let tokens = expected.len();
    expected.push([0,f.source.len() as u32]);
    expected.extend((1..=f.lines.count()).map(|l|f.lines.text_of(l, f.source.as_bytes())));
    assert_eq!(p.extra.as_ref().unwrap().tokens as usize,tokens);
    assert_eq!(p.locs(),p.len()+expected.len() as u32);
    for (i,&span) in expected.iter().enumerate() { assert_eq!(p.span(p.len()+i as u32),span); }
    for l in 0..(p.len() as usize) {
        let parent=p.parent(l);
        if l==0 { assert_eq!(parent,NONE); }
        else {
            let siblings:Vec<_>=p.children(parent).collect();
            assert_eq!(p.idx(l),siblings.iter().position(|&c|c==l as u32).unwrap() as u32);
        }
        let mut depth=0;let mut up=parent;
        while up!=NONE { depth+=1;up=p.parent(up as usize); }
        assert_eq!(p.depth(l),depth);
        let subtree_end=p.f().subtree_end(p.node(l as u32));
        assert_eq!(p.size(l),p.nodes().skip(l+1).filter(|&(_,id)|id<subtree_end).count() as u32);
    }
    // The `field` view's rows: the nodes below the root under a field, in order, from the rank index.
    let fielded: Vector<u32> = p.nodes().skip(1).filter(|&(_, x)| p.f().field(x) != 0).map(|(l, _)| l).collect();
    assert!(!fielded.is_empty());
    assert_eq!((0..p.fielded()).map(|i| p.fielded_local(i)).collect::<Vec<_>>(), fielded);
}

/// What core.rerail's span ids come to over real files (the capacities `granules::ExtraSpan` and `granules::POSITIONS`
/// give): over `RERAIL_PARITY_ROOTS` (`fixtures`, the data-layer fixtures' sources, or directories), per Python
/// document, the most positions (tokens, text and lines), physical, `\n` and tape lines, comments, and matches and
/// groups of every regex the data-layer pack's `match_all`, `match_group` and `rx_span` name over the source and each
/// kind of line (an upper bound: one program with every pattern over every span kind).
#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md)"]
fn span_ids_census() {
    use granules::ExtraSpan;
    // The data-layer pack's converted programs: pack test data (`npm run fixtures:pull`), not in git.
    let pack = crate::source_tree::native().join("../packs/data-layer/upstream/lint/authored/packs/data-layer/candidates/datalog");
    assert!(pack.exists(), "{} is missing: pack test data is not in git: run `npm run fixtures:pull`", pack.display());
    let literal = regex::Regex::new(r#"(?:match_all|match_group|rx_span)\("((?:[^"\\]|\\.)*)""#).unwrap();
    let mut patterns: BTreeSet<String> = BTreeSet::new();
    for e in std::fs::read_dir(&pack).unwrap().flatten() {
        let text = std::fs::read_to_string(e.path()).unwrap_or_default();
        patterns.extend(literal.captures_iter(&text).map(|c| c[1].replace("\\\"", "\"").replace("\\\\", "\\")));
    }
    let regexes: Vec<regex::Regex> = patterns.iter().filter_map(|p| regex::Regex::new(p).ok()).collect();
    eprintln!("census: {} patterns, {} compile", patterns.len(), regexes.len());
    let count = |text: &str| -> usize {
        regexes.iter().map(|re| re.captures_iter(text).map(|c| c.iter().skip(1).flatten().count() + 1).sum::<usize>()).sum()
    };
    for corpus in crate::code_rule_dsl::cpython::parity::corpora() {
        // (value, file) maxima: positions, lines, comments, matches.
        let files = &corpus.files;
        let threads = 16;
        let maxima: Vec<[(usize, String); 4]> = std::thread::scope(|s| {
            (0..threads)
                .map(|t| {
                    let count = &count;
                    s.spawn(move || {
                        let mut most: [(usize, String); 4] = Default::default();
                        for (path, shown) in files.iter().skip(t).step_by(threads) {
                            let Ok(src) = std::fs::read_to_string(path) else { continue };
                            let Ok(file) = FileInput::new(shown.clone(), "python".to_owned(), Arc::new(src.clone().into()), None, None, "core") else { continue };
                            let Ok(Built::Facts(facts)) = core::build(&file) else { continue };
                            let facts = Arc::new(facts);
                            let dialect = Dialect::new(core::facts_tag(&facts)).unwrap();
                            let p = Projected::new(1, Arc::clone(&facts), Some(&dialect), Shape::Core, false, None);
                            let f_cache = facts.own_cache();
                            let f = facts.read_in(f_cache.as_ref());
                            let lines: Vec<std::ops::Range<usize>> = (1..=f.lines.count()).map(|l| f.lines.text_of(l, f.source.as_bytes())).map(|[a, b]| a as usize..b as usize).collect();
                            let comments = (0..f.len() as u32).filter(|&id| f.named(id) && crate::code_rule_dsl::language::adapter::is_comment_kind(dialect.name(f, id))).count();
                            let matches = count(&src) + lines.iter().map(|r| count(&src[r.clone()])).sum::<usize>();
                            let now = [(p.locs() - p.len()) as usize, lines.len() + 1, comments, matches];
                            for (m, v) in most.iter_mut().zip(now) {
                                if v > m.0 {
                                    *m = (v, shown.clone());
                                }
                            }
                        }
                        most
                    })
                })
                .collect::<Vec<_>>()
                .into_iter()
                .map(|h| h.join().unwrap())
                .collect()
        });
        let capacity = [granules::POSITIONS, u64::from(ExtraSpan::Line.capacity()), u64::from(ExtraSpan::Comment.capacity()), u64::from(ExtraSpan::Match.capacity())];
        for (k, name) in ["positions", "source and lines", "comments", "matches and groups"].into_iter().enumerate() {
            let (v, at) = maxima.iter().map(|m| m[k].clone()).max().unwrap_or_default();
            eprintln!("census {}: {} files: {name}: at most {v} per document ({at}), capacity {}", corpus.name, files.len(), capacity[k]);
        }
    }
}

/// Each node's text and its id, under `granules`' numbering (the default): `(text, id)` pairs.
fn leaf_ids(label: &str, path: &str, source: &str) -> (BTreeSet<(String, i64)>, Projected) {
    let d = document(7, path, label, source);
    let dialect = Dialect::new(core::facts_tag(&d.facts)).unwrap();
    let p = Projected::new(d.key, Arc::clone(&d.facts), Some(&dialect), Shape::Core, false, None);
    let f_cache = d.facts.own_cache();
    let f = d.facts.read_in(f_cache.as_ref());
    let leaves = (0..p.len()).map(|l| (f.text(p.node(l)).to_owned(), p.global(l))).collect();
    (leaves, p)
}

/// Overflow never falls back to preorder: more granules than slots fold statements into their parents, and a
/// granule past an index's reach goes on in further slots; ids stay unique and map back.
#[test]
fn definition_ids_fold_and_continue_past_their_fields() {
    // 17,000 module-level statements: more than the granules' slots.
    let many: String = (0..17_000).map(|i| format!("x{i} = {i}\n")).collect();
    // One function of 300,000 nodes: past one slot's indexes.
    let big = format!("def f():\n    return [{}]\n", (0..100_000).map(|i| format!("a{i}.b")).collect::<Vec<_>>().join(", "));
    for source in [many, big] {
        let (_, p) = leaf_ids("python", "big.py", &source);
        let ids: BTreeSet<i64> = (0..p.locs()).map(|l| p.global(l)).collect();
        assert_eq!(ids.len(), p.locs() as usize, "ids clash");
        assert!((0..p.locs()).all(|l| p.local_of((p.global(l) & 0xffff_ffff) as u32) == Some(l)), "an id does not map back");
    }
}

/// The bit widths from data (decision 0094 §2): over every source file under `DEFIDS_DIRS` (`:`-separated; files by
/// suffix, `node_modules` and virtualenvs left out), per language: files, the most granules in a document and its
/// 99th percentile, the most nodes and tokens in one granule, documents folded or continued, and the numbering's CPU.
#[test]
#[ignore]
fn definition_ids_census() {
    let dirs = std::env::var("DEFIDS_DIRS").expect("DEFIDS_DIRS");
    let label = |p: &Path| match p.extension()?.to_str()? {
        "py" => Some("python"),
        "ts" | "mts" | "cts" => Some("typescript"),
        "tsx" => Some("tsx"),
        "js" | "mjs" | "cjs" | "jsx" => Some("javascript"),
        "sql" => Some("sql"),
        "php" => Some("php"),
        "rs" => Some("rust"),
        "vue" => Some("vue"),
        _ => None,
    };
    let mut files: Vec<(PathBuf, &str)> = Vec::new();
    for dir in dirs.split(':') {
        let mut stack = vec![PathBuf::from(dir)];
        while let Some(d) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&d) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                let name = e.file_name().to_string_lossy().into_owned();
                if p.is_dir() {
                    if !matches!(name.as_str(), "node_modules" | ".venv" | "venv" | ".git" | "target" | "dist" | "build" | "site-packages" | "tmp") {
                        stack.push(p);
                    }
                } else if let Some(l) = label(&p) {
                    files.push((p, l));
                }
            }
        }
    }
    files.sort();
    #[derive(Default, Clone)]
    struct Row { parse: f64, files: usize, failed: usize, granules: Vector<usize>, biggest: u32, biggest_at: String, most_at: String, folded: usize, continued: usize, nodes: usize, cpu: f64 }
    let threads = 4;
    let rows: Vec<HashMap<&str, Row>> = std::thread::scope(|s| {
        (0..threads)
            .map(|t| {
                let files = &files;
                s.spawn(move || {
                    let mut by: HashMap<&str, Row> = HashMap::new();
                    for (path, l) in files.iter().skip(t).step_by(threads) {
                        let row = by.entry(*l).or_default();
                        row.files += 1;
                        let Ok(src) = std::fs::read_to_string(path) else { row.failed += 1; continue };
                        let Ok(file) = FileInput::new(path.display().to_string(), (*l).to_owned(), Arc::new(src.into()), None, None, "core") else { row.failed += 1; continue };
                        let t_parse = cpu_now();
                        let Ok(Built::Facts(facts)) = core::build(&file) else { row.failed += 1; continue };
                        let facts = Arc::new(facts);
                        let dialect = Dialect::new(core::facts_tag(&facts)).unwrap();
                        let p = Projected::new(1, Arc::clone(&facts), Some(&dialect), Shape::Core, false, None);
                        row.parse += cpu_now() - t_parse;
                        let f_cache = facts.own_cache();
                        let f = facts.read_in(f_cache.as_ref());
                        let tokens: Vector<u32> = p.nodes().flat_map(|(l, id)| f.children(id).into_iter().filter(|&c| !f.named(c) && f.end(c) > f.start(c)).map(move |_| l)).collect();
                        let t0 = cpu_now();
                        let _ = granules::number(&p, &dialect, &tokens, None);
                        row.cpu += cpu_now() - t0;
                        let (g, cont, biggest, fold) = granules::census(&p, &dialect, &tokens);
                        row.nodes += (p.len() as usize) + tokens.len();
                        if g > row.granules.iter().copied().max().unwrap_or(0) {
                            row.most_at = path.display().to_string();
                        }
                        row.granules.push(g);
                        if biggest > row.biggest {
                            row.biggest = biggest;
                            row.biggest_at = path.display().to_string();
                        }
                        row.folded += usize::from(fold > 0);
                        row.continued += usize::from(cont > 0);
                    }
                    by
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|h| h.join().unwrap())
            .collect()
    });
    let mut all: HashMap<&str, Row> = HashMap::new();
    for by in rows {
        for (l, r) in by {
            let a = all.entry(l).or_default();
            a.files += r.files;
            a.failed += r.failed;
            a.granules.extend(r.granules);
            if r.biggest > a.biggest {
                a.biggest = r.biggest;
                a.biggest_at = r.biggest_at;
            }
            a.most_at = if a.most_at.is_empty() { r.most_at } else { a.most_at.clone() };
            a.folded += r.folded;
            a.continued += r.continued;
            a.nodes += r.nodes;
            a.cpu += r.cpu;
            a.parse += r.parse;
        }
    }
    let mut langs: Vec<_> = all.into_iter().collect();
    langs.sort_by_key(|(l, _)| *l);
    for (l, mut r) in langs {
        r.granules.sort_unstable();
        let pct = |q: f64| r.granules.get(((r.granules.len() as f64 - 1.0) * q) as usize).copied().unwrap_or(0);
        eprintln!(
            "census {l}: {} files ({} failed), granules p50 {} p99 {} max {}, biggest granule {} nodes+tokens ({}), folded {}, continued {}, {} nodes+tokens, numbering {:.2} s CPU (parse and project, numbering included, {:.2} s)",
            r.files, r.failed, pct(0.5), pct(0.99), r.granules.last().copied().unwrap_or(0), r.biggest, r.biggest_at, r.folded, r.continued, r.nodes, r.cpu, r.parse
        );
    }
}

/// This thread's CPU seconds.
fn cpu_now() -> f64 {
    rerail_prof::thread_cpu().as_secs_f64()
}

/// A rule reading the text of a node whose kind no body fixes gets a twin reading `@rr_node_text` (decision 0109);
/// a fixed kind, a field of leaves only, a short constant, and the twin itself need none. With the twin, no rule
/// asks for every node's text at any length. A negation gets no twin: of a short constant it needs no longer text,
/// and otherwise every node's text is made at any length.
#[test]
fn long_text_twins_where_no_body_fixes_the_kind() {
    let prelude = std::fs::read_to_string(crate::code_rule_dsl::logic::rr::library().join("core.rerail")).unwrap();
    for (body, twins) in [
        ("out(t) :- node(_, n, _, _, _), text(n, t).", 1),
        ("out(t) :- node(_, n, _, _, _), text(n, t), field(n, \"object\", o), text(o, t).", 3),
        ("out(t) :- kind(n, \"call\"), text(n, t).", 0),
        ("out(t) :- field(_, \"attribute\", n), text(n, t).", 0),
        ("out(\"doc\") :- node(_, n, _, _, _), text(n, \"doc\").", 0),
    ] {
        let program = crate::code_rule_dsl::logic::rr::parse_version(&format!("{prelude}\n.decl out(t: symbol)\n{body}\n.output out\n")).unwrap();
        let (program, made) = crate::code_rule_dsl::logic::plan::corpus::preparation::text::long_text_twins(program, &Vec::new()).unwrap();
        assert_eq!(made, twins, "{body}");
        assert!(crate::code_rule_dsl::logic::plan::text_demand::text_kind_demand(&program, &[]).any.is_empty(), "{body}: every text is read");
        assert_eq!(crate::code_rule_dsl::logic::plan::corpus::preparation::text::long_text_twins(program, &Vec::new()).unwrap().1, 0, "{body}: twinned once");
    }
    for (body, negated_any) in [
        ("out(\"doc\") :- node(_, n, _, _, _), !text(n, \"doc\").", 0),
        ("out(t) :- node(_, n, _, _, _), field(n, \"attribute\", c), text(c, t), !text(n, t).", 1),
    ] {
        let program = crate::code_rule_dsl::logic::rr::parse_version(&format!("{prelude}\n.decl out(t: symbol)\n{body}\n.output out\n")).unwrap();
        let (program, made) = crate::code_rule_dsl::logic::plan::corpus::preparation::text::long_text_twins(program, &Vec::new()).unwrap();
        assert_eq!(made, 0, "{body}: no twin");
        let demand = crate::code_rule_dsl::logic::plan::text_demand::text_kind_demand(&program, &[]);
        assert_eq!((demand.any.len(), demand.negated_any), (0, negated_any), "{body}");
    }
}

/// Decision 0353 step 3: a `text` atom of a node a base or file-local relation binds reads the node's text
/// (`@rr_node_text_any`), so no rule asks for `text`'s rows of it. Kept as rows: a node only a cross-file relation
/// binds (read in the cross part, where a warm edit's retraction would read the edited file's document), a lookup by
/// text (`text(n, "x")` binding `n`), a match's span's text, and any `text` outside `core.rerail`'s shape. A
/// document's `source` and `src_line` spans are read too (`LongTexts::text_any`, 0353 row 7).
#[test]
fn text_of_a_bound_node_is_read_in_place() {
    let prelude = std::fs::read_to_string(crate::code_rule_dsl::logic::rr::library().join("core.rerail")).unwrap();
    for (rules, read) in [
        ("out(t) :- kind(n, \"call\"), text(n, t).", 1),
        ("out(t) :- field(_, \"attribute\", n), text(n, t), text(n, \"x\").", 2),
        (".decl t_call(n: node)\nt_call(n) :- kind(n, \"call\").\nout(t) :- t_call(n), text(n, t).", 1),
        // `t_used` joins one file's names (decision 0729 rule 2): each of the three reads is of a bound node.
        (".decl t_name(x: symbol)\nt_name(x) :- kind(n, \"identifier\"), text(n, x).\n.decl t_used(n: node)\nt_used(n) :- kind(n, \"call\"), field(n, \"function\", f), text(f, x), t_name(x).\nout(t) :- t_used(n), text(n, t).", 3),
        ("out(\"x\") :- text(n, \"x\"), kind(n, \"identifier\").", 1),
        // A column a rule fills with the empty value (FAST002's `fast_param` of an unannotated parameter).
        (".decl t_ann(p: node, a: loc)\nt_ann(p, a) :- kind(p, \"typed_parameter\"), field(p, \"type\", a).\nt_ann(p, a) :- kind(p, \"identifier\"), unset(a).\nout(t) :- t_ann(_, a), text(a, t).", 1),
        ("out(t) :- text(n, t).", 0),
        // A document's source and its lines are read off the source too (row 7); a match's span is not. Written as a
        // program writes them (decision 0724 §4): `line_text` is read as `text`'s counterpart, and `document_line` is
        // lowered to `src_line` in its rule. A line is a type of its own (0724 §3, 7622dea3e2), its id its number with
        // the line slot's kind, so the read reads it by its id.
        ("out(t) :- document_line(_, s), line_text(s, t).", 1),
        ("out(t) :- document_source(_, s), line_text(s, t).", 1),
        (".decl t_line(s: line)\nt_line(s) :- document_line(_, s), line_number(s, l), l > 1.\nout(t) :- t_line(s), line_text(s, t).", 1),
        ("out(t) :- document_line(_, s), line_regex_match(\"x+\", s, m), match_text(m, t).", 0),
    ] {
        let program = crate::code_rule_dsl::logic::rr::parse_version(&format!("{prelude}\n.decl out(t: symbol)\n{rules}\n.output out\n")).unwrap();
        let (program, made) = crate::code_rule_dsl::logic::plan::corpus::preparation::text::text_by_node(program, Default::default()).unwrap();
        assert_eq!(made, read, "{rules}");
        let printed = crate::code_rule_dsl::logic::rr::print_version(&program).unwrap();
        assert_eq!(printed.matches("@rr_node_text_any(").count(), read, "{rules}: {printed}");
    }
    // In T's shape (whose `text` holds some nodes' alone) the read is T's (`syntax::t_value`), as are `intval`'s and
    // `op`'s; a relation the program derives itself is no input, and stays.
    for (rules, read, call) in [
        ("out(t) :- kind(n, \"call\"), text(n, t).", 1, "@rr_node_t_text("),
        ("out(\"x\") :- kind(n, \"integer\"), intval(n, 3).", 1, "@rr_node_intval("),
        ("out(o) :- kind(n, \"binary_operator\"), op(n, o).", 1, "@rr_node_op_t("),
        ("out(t) :- text(n, t).", 0, "@rr_node_"),
    ] {
        let t_shape = crate::code_rule_dsl::logic::rr::parse_version(&format!(".decl kind(n: node, k: symbol)\n.input kind\n.decl text(n: node, t: symbol)\n.input text\n.decl intval(n: node, v: number)\n.input intval\n.decl op(n: node, s: symbol)\n.input op\n.decl out(t: symbol)\n{rules}\n.output out\n")).unwrap();
        let (program, made) = crate::code_rule_dsl::logic::plan::corpus::preparation::text::text_by_node(t_shape, Default::default()).unwrap();
        assert_eq!(made, read, "T's shape: {rules}");
        let printed = crate::code_rule_dsl::logic::rr::print_version(&program).unwrap();
        assert_eq!(printed.matches(call).count(), read, "T's shape: {rules}: {printed}");
    }
    let derived = crate::code_rule_dsl::logic::rr::parse_version(".decl kind(n: node, k: symbol)\n.input kind\n.decl text(n: node, t: symbol)\ntext(n, \"x\") :- kind(n, \"call\").\n.decl out(t: symbol)\nout(t) :- kind(n, \"call\"), text(n, t).\n.output out\n").unwrap();
    assert_eq!(crate::code_rule_dsl::logic::plan::corpus::preparation::text::text_by_node(derived, Default::default()).unwrap().1, 0, "a derived text");
}

/// Decision 0353 step 3, row 7: T's per-node relations (`syntax::TRel`), read of a node (`@rr_node_*` in T's shape;
/// `intval` and `op_t` in core.rerail's too), answer the rows `NodeRows` makes, node by node: one definition
/// (`syntax::t_value`).
#[test]
fn t_shape_node_reads_answer_the_rows_node_rows_makes() {
    use crate::code_rule_dsl::facts::vtab::syntax::TRel;
    let src = "import os.path as p\nasync def f(a, b=0x1_0):\n    x = a + b * 2\n    y = obj.attr.c\n    s = rb'z' + \"q\" + f\"v{a}\"\n    async with a:\n        pass\n    return -x if not y else ~a\n";
    let store = ContentStore::open(&temp("t-node-reads")).unwrap();
    for core in [false, true] {
        let rels: Vec<TRel> = TRel::ALL.into_iter().filter(|r| !core || matches!(r, TRel::Intval | TRel::Op)).collect();
        let mut reads: Vec<String> = rels.iter().map(|r| r.relation(core).to_owned()).collect();
        reads.extend(["node".to_owned(), "op_at".to_owned(), crate::code_rule_dsl::facts::vtab::LONG_TEXT_NODES.to_owned()]);
        let shape = if core { Shape::Core } else { Shape::T };
        let projection = Projection { shape, reads: Some(reads.into_iter().collect()), ..Projection::core() };
        let docs = vec![document(1, "m.py", "python", src), document(2, "bad.py", "python", "x = (\n")];
        let sources = shaped(&store, docs, &projection).unwrap();
        let source = |name: &str| Arc::clone(&sources.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("no {name}")).1);
        let (nodes, long) = (source("node"), source(crate::code_rule_dsl::facts::vtab::LONG_TEXT_NODES));
        let mut checked = 0;
        for rel in rels {
            let s = source(rel.relation(core));
            let value = |v: i64| if rel == TRel::Intval { v.to_string() } else { store.atom_value(v as u32).unwrap().unwrap() };
            let mut made: HashMap<i64, String> = HashMap::new();
            for r in 0..s.len() {
                assert!(made.insert(s.value(r, 0), value(s.value(r, 1))).is_none(), "{rel:?}: one row a node");
            }
            assert!(!made.is_empty(), "{rel:?} ({core}): the walk made rows");
            for r in 0..nodes.len() {
                let n = nodes.value(r, 1);
                assert_eq!(read_text(long.node_read(rel.read(), n, &[])), made.get(&n).cloned(), "{rel:?} ({core}) of node {n}");
                checked += 1;
            }
        }
        // `op_at`, in either shape (`Tree`'s rows).
        let s = source("op_at");
        let mut ops: HashMap<(i64, i64), String> = HashMap::new();
        for r in 0..s.len() {
            ops.insert((s.value(r, 0), s.value(r, 1)), store.atom_value(s.value(r, 2) as u32).unwrap().unwrap());
        }
        assert!(!ops.is_empty(), "op_at ({core}): the walk made rows");
        for r in 0..nodes.len() {
            let n = nodes.value(r, 1);
            for i in 0..3 {
                assert_eq!(read_text(long.node_read("rr_node_op_at", n, &[i])), Some(ops.get(&(n, i)).cloned().unwrap_or_default()), "op_at ({core}) of node {n} at {i}");
            }
        }
        assert!(checked > 100, "{checked} reads");
    }
}

/// Decision 0353 row 7: a document's `source` span's and its `src_line` spans' text, read off the source
/// (`LongTexts::text_any`, as `@rr_node_text_any` reads it), is the text `Extra` makes their rows with: every line, an
/// empty one, a CRLF one and a last one with no terminator among them. A line is a type of its own (decision 0724 §3):
/// its rows are its own reads' (`line_text`), and its id, its number with the line slot's kind, is what the read
/// reads, a line's id its number in its document (`Located::of(key, l)`, 0 the whole source). (With the line's bare number as its id the read took it for a node and answered none, as no `text` row
/// gave, so the comparison held of nothing.)
#[test]
fn a_line_spans_text_is_read_off_the_source_as_its_rows_give_it() {
    let store = ContentStore::open(&temp("line-span-text")).unwrap();
    let reads: BTreeSet<String> = ["source", "src_line", "line_text", crate::code_rule_dsl::facts::vtab::LONG_TEXT_NODES].map(str::to_owned).into_iter().collect();
    use crate::code_rule_dsl::logic::front::ast::SpanIn;
    let projection = Projection { reads: Some(reads), text_spans: Some([SpanIn::Source, SpanIn::Line].into_iter().collect()), ..Projection::core() };
    let texts = [(1u32, "m.py", "import os\n\nx = 1\r\ny = 'z'"), (2, "e.py", ""), (3, "n.py", "a\n")];
    let docs = texts.iter().map(|&(k, path, s)| document(k, path, "python", s)).collect();
    let sources = shaped(&store, docs, &projection).unwrap();
    let source = |name: &str| Arc::clone(&sources.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("no {name}")).1);
    let (text, long) = (source("line_text"), source(crate::code_rule_dsl::facts::vtab::LONG_TEXT_NODES));
    let rows: HashMap<i64, String> = (0..text.len()).map(|r| (text.value(r, 0), store.atom_value(text.value(r, 1) as u32).unwrap().unwrap())).collect();
    let mut spans: Vec<i64> = Vec::new();
    let (src, lines) = (source("source"), source("src_line"));
    spans.extend((0..src.len()).map(|r| src.value(r, 1)));
    spans.extend((0..lines.len()).map(|r| lines.value(r, 2)));
    assert!(spans.len() >= 9, "{} spans", spans.len());
    // Each document's source, then its lines from 1, each without its terminator (`\n`, or `\r\n`), each in the line
    // slot (decision 0724 §3: `ExtraSpan::Line`), so no reader takes it for a node.
    let want: HashMap<i64, String> = texts
        .iter()
        .flat_map(|&(k, _, s)| {
            std::iter::once(s.to_owned()).chain(s.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_owned())).enumerate().map(move |(l, t)| (rerail_blocks::located::Located::of(i64::from(k), granules::extra_low(granules::ExtraSpan::Line, l as u32).unwrap()).0, t))
        })
        .collect();
    assert_eq!(rows, want, "every line's text, the whole source's among them");
    let mut sorted = spans.clone();
    sorted.sort_unstable();
    let mut ids: Vec<i64> = want.keys().copied().collect();
    ids.sort_unstable();
    assert_eq!(sorted, ids, "a span for every line and source");
    // Each span's text read as `@rr_node_text_any` reads it is its row's.
    for sp in spans {
        assert_eq!(read_text(long.node_read("rr_node_text_any", sp, &[])), rows.get(&sp).cloned(), "span {sp}");
    }
}

/// Decision 0353 step 3: an atom of another per-node relation of `core.rerail` (`name`, `comment`, `strprefix`) of a
/// node the rest of the body binds reads the node's value (`@rr_node_name`, ...), as `text`'s does. (`structural_*` is
/// a view of the tape, looked up by its node in place: no read.) Its own atom binds no node: `name(n, "x")` alone is a lookup by value,
/// kept as rows, as is one whose node only another such atom binds.
#[test]
fn per_node_values_of_a_bound_node_are_read_in_place() {
    let prelude = std::fs::read_to_string(crate::code_rule_dsl::logic::rr::library().join("core.rerail")).unwrap();
    for (rules, read, call) in [
        ("out(s) :- kind(n, \"call\"), structural_after(n, s).", 0, "@rr_node_"),
        ("out(s) :- child(m, n, 0), comment(n, s), strprefix(n, \"r\").", 2, "@rr_node_"),
        ("out(\"x\") :- kind(n, \"identifier\"), name(n, \"x\").", 1, "@rr_node_name("),
        ("out(s) :- kind(n, \"comment\"), comment(n, s).", 1, "@rr_node_comment("),
        ("out(p) :- kind(n, \"string\"), strprefix(n, p).", 1, "@rr_node_strprefix("),
        ("out(\"x\") :- name(n, \"x\").", 0, "@rr_node_"),
        ("out(s) :- name(n, \"x\"), comment(n, s).", 0, "@rr_node_"),
        // `op_at` at a known place: a constant, or a place another atom binds; negated with a wildcard.
        ("out(o) :- kind(n, \"comparison_operator\"), op_at(n, 0, o).", 1, "@rr_node_op_at("),
        ("out(\"x\") :- kind(n, \"comparison_operator\"), op_at(n, 0, \"<\"), !op_at(n, 1, _).", 2, "@rr_node_op_at("),
        ("out(o) :- child(c, l, i), op_at(c, i, o).", 1, "@rr_node_op_at("),
        // A place nothing binds is read as rows.
        ("out(o) :- kind(n, \"comparison_operator\"), op_at(n, i, o).", 0, "@rr_node_"),
    ] {
        let program = crate::code_rule_dsl::logic::rr::parse_version(&format!("{prelude}\n.decl out(t: symbol)\n{rules}\n.output out\n")).unwrap();
        let (program, made) = crate::code_rule_dsl::logic::plan::corpus::preparation::text::text_by_node(program, Default::default()).unwrap();
        assert_eq!(made, read, "{rules}");
        let printed = crate::code_rule_dsl::logic::rr::print_version(&program).unwrap();
        assert_eq!(printed.matches(call).count(), read, "{rules}: {printed}");
    }
}

/// A `text` atom left as rows says why its node is not known to be one (`text_rows_kept`, the decision's line): the
/// atoms that bind it, each with the reason its column holds no node alone. No cross-file relation holds a node
/// (decision 0729, RR321): a program with one is refused at load.
#[test]
fn a_text_read_left_as_rows_says_why_its_node_is_not_known() {
    let prelude = std::fs::read_to_string(crate::code_rule_dsl::logic::rr::library().join("core.rerail")).unwrap();
    for (rules, want) in [
        ("out(s) :- text(n, s).", "no positive atom binds $n"),
        ("out(s) :- name(n, \"x\"), text(n, s).", "name[0]: a per-node value"),
        ("out(s) :- kind(n, k), text(k, s).", "kind[1]: not every rule of it fills column 1 with a node"),
        // A union of one file's rows is per-file (decision 0680): its second rule fills the column with a kind.
        (".decl d(x: node)\nd(x) :- kind(x, \"call\").\nd(x) :- kind(_, x).\nout(s) :- d(n), text(n, s).", "d[0]: not every rule of it fills column 0 with a node"),
    ] {
        let program = crate::code_rule_dsl::logic::rr::parse_version(&format!("{prelude}\n.decl out(t: symbol)\n{rules}\n.output out\n")).unwrap();
        let kept = crate::code_rule_dsl::logic::plan::corpus::preparation::text::text_rows_kept(program, Default::default()).unwrap();
        let why = kept.get("text").and_then(|heads| heads.get("out")).unwrap_or_else(|| panic!("{rules}: text kept by out: {kept:?}"));
        assert!(why.contains(want), "{rules}: {why}");
    }
}

/// A relation that only tests a per-node relation of its node (`c(e) :- text(e, _), e < 100`, an aggregate's cover)
/// is read in its readers' place, its guards with it: where they bind the node, a read of its tape, not every node's
/// `text` rows. A node bound through `n = a` is bound. A negated test stays a relation; a reader that binds no node
/// reads the per-node atom as rows.
#[test]
fn a_node_test_and_an_alias_are_read_in_place() {
    let prelude = std::fs::read_to_string(crate::code_rule_dsl::logic::rr::library().join("core.rerail")).unwrap();
    let test = ".decl c(e: node)\nc(e) :- text(e, _), e < 100.\n";
    // A kept engine read prints by its typed name (`place_type::printed_name`: `text` as `place_text`).
    for (rules, read, has, lacks) in [
        (format!("{test}out(\"x\") :- kind(n, \"call\"), c(n)."), 1, vec!["@rr_node_text_any(", "< 100"], vec!["c(n)", "text(n"]),
        ("out(t) :- kind(a, \"call\"), n = a, text(n, t).".to_owned(), 1, vec!["@rr_node_text_any("], vec!["text(n", "text(a"]),
        // A node's text is `place_text` once read as rows (decision 0724 step 2).
        (format!("{test}out(\"x\") :- kind(n, \"call\"), !c(n)."), 0, vec!["c(e) :- place_text(e, _)", "!c(n)"], vec!["@rr_node_"]),
        (format!("{test}out(\"x\") :- name(n, \"y\"), c(n)."), 0, vec!["text(n, _)", "n < 100"], vec!["c(n)", "@rr_node_"]),
    ] {
        let program = crate::code_rule_dsl::logic::rr::parse_version(&format!("{prelude}\n.decl out(t: symbol)\n{rules}\n.output out\n")).unwrap();
        let (program, made) = crate::code_rule_dsl::logic::plan::corpus::preparation::text::text_by_node(program, Default::default()).unwrap();
        assert_eq!(made, read, "{rules}");
        let printed = crate::code_rule_dsl::logic::rr::print_version(&program).unwrap();
        let out: String = printed.lines().filter(|l| l.starts_with("out(") || l.starts_with("c(")).collect::<Vec<_>>().join("\n");
        for h in has {
            assert!(out.contains(h), "{rules}: {h} in {out}");
        }
        for l in lacks {
            assert!(!out.contains(l), "{rules}: no {l} in {out}");
        }
    }
}

/// The nodes given `text` are the ones the rules read (decision 0110): a fixed kind, a node's field, or a matcher
/// capture's kind or field; a node nothing narrows widens it to every node. An `inside`'s `field` is the inner
/// node's place, not the capture's.
#[test]
fn text_only_for_the_nodes_read() {
    let prelude = std::fs::read_to_string(crate::code_rule_dsl::logic::rr::library().join("core.rerail")).unwrap();
    let fun = |rule: &str| format!(r#"{{"language": "python", "syntax": "valid", "rule": {rule}}}"#);
    let some = |kinds: &[&str], fields: &[&str]| Some(TextNodes { kinds: kinds.iter().map(|k| k.to_string()).collect(), fields: fields.iter().map(|k| k.to_string()).collect(), ..TextNodes::default() });
    let valued = |values: &[&str]| Some(TextNodes { values: values.iter().map(|k| k.to_string()).collect(), ..TextNodes::default() });
    for (body, read) in [
        ("out(t) :- kind(n, \"call\"), text(n, t).".to_owned(), some(&["call"], &[])),
        ("out(t) :- field(_, \"name\", n), text(n, t).".to_owned(), some(&[], &["name"])),
        ("out(t) :- node(_, n, _, _, _), text(n, t).".to_owned(), None),
        // Only compared with a constant: the nodes whose text it is (names.rerail's `literal_str`).
        ("out(l) :- kind(l, \"generic_type\"), child(l, v, 0), text(v, \"Literal\").".to_owned(), valued(&["Literal"])),
        // A child of a node of a fixed kind: those children (imports.rerail's `ribind`).
        ("out(t) :- kind(n, \"dotted_name\"), child(n, c, 0), text(c, t).".to_owned(), Some(TextNodes { parents: BTreeSet::from(["dotted_name".to_owned()]), ..TextNodes::default() })),
        // A child of a node in a field: the children of the nodes in it (imports.rerail's `impmod`).
        ("out(m) :- field(_, \"module_name\", mn), child(mn, dn, 1), text(dn, m).".to_owned(), Some(TextNodes { parent_fields: BTreeSet::from(["module_name".to_owned()]), ..TextNodes::default() })),
        // A child of a node nothing narrows: every node.
        ("out(t) :- child(n, c, 0), text(c, t).".to_owned(), None),
        // A node a derived column holds, each of its rules narrowing it by a field or a parent's kind (python/ast's
        // `param_parts` names, read as `sig_param`'s by data-layer's `ca_param`): those fields' nodes and children.
        (".decl pn(n: node)\npn(n) :- field(_, \"name\", n).\npn(n) :- kind(p, \"list_splat_pattern\"), child(p, n, 0).\n.decl pm(n: node)\npm(n) :- pn(n).\nout(t) :- pm(n), text(n, t).".to_owned(),
            Some(TextNodes { fields: BTreeSet::from(["name".to_owned()]), parents: BTreeSet::from(["list_splat_pattern".to_owned()]), ..TextNodes::default() })),
        // A span's text (a document's source): no node's.
        ("out(t) :- document_source(_, sp), place_text(sp, t), contains(\"x\", t).".to_owned(), Some(TextNodes::default())),
        // A comment's node (ERA001's `era_line`): the comment nodes, by kind.
        ("out(t) :- comment(c, _), text(c, t).".to_owned(), Some(TextNodes { relations: BTreeSet::from(["comment".to_owned()]), ..TextNodes::default() })),
        // A regex capture's text (UP009's `coding`): the capture's match, no node's.
        ("out(x) :- document_line(_, sp), match(\"#.*coding[:=](?<xs>[-\\\\w.]+)[\\\\s\\\\S]*\", sp), match_text(xs, x).".to_owned(), Some(TextNodes::default())),
        // One of its rules narrowing nothing: every node.
        (".decl pn(n: node)\npn(n) :- field(_, \"name\", n).\npn(n) :- child(_, n, 0).\nout(t) :- pn(n), text(n, t).".to_owned(), None),
        (format!("out(t) :- ast(d, f, {}, NAME: n), text(n, t).", fun(r#"{"all": [{"kind": "function_definition"}, {"has": {"pattern": "$NAME", "field": "name"}}]}"#)), some(&[], &["name"])),
        (format!("out(t) :- ast(d, f, {}, N: n), text(n, t).", fun(r#"{"all": [{"kind": "call"}, {"has": {"all": [{"kind": "identifier"}, {"pattern": "$N"}]}}]}"#)), some(&["identifier"], &[])),
        (format!("out(t) :- ast(d, f, {}, N: n), text(n, t).", fun(r#"{"all": [{"kind": "call"}, {"inside": {"pattern": "$N", "field": "body"}}]}"#)), None),
    ] {
        let program = crate::code_rule_dsl::logic::rr::parse_version(&format!("{prelude}\n.decl out(t: symbol)\n{body}\n.output out\n")).unwrap();
        let (program, matchers) = crate::code_rule_dsl::logic::plan::corpus::preparation::text::matcher_relations(program).unwrap();
        assert_eq!(crate::code_rule_dsl::logic::plan::text_demand::text_kind_demand(&program, &matchers).read, read, "{body}");
    }
}

/// `TextNodes` read as a dialect's codes (`NodesOf`, what the node walk tests) is `TextNodes::reads`, by names, over
/// every node of documents in several languages, for sets of kinds, fields, parents' kinds and fields, ERROR among
/// the kinds, constants, and the comment nodes (`relations`).
#[test]
fn nodes_read_as_codes_are_the_nodes_read_by_name() {
    use crate::code_rule_dsl::lines::LineTable;
    use crate::code_rule_dsl::tape::{Grammar, TapeImage};
    let set = |names: &[&str]| names.iter().map(|k| k.to_string()).collect::<BTreeSet<_>>();
    let sets = [
        TextNodes { kinds: set(&["identifier", "ERROR", "call_expression"]), ..TextNodes::default() },
        TextNodes { fields: set(&["name", "function", "alias"]), ..TextNodes::default() },
        TextNodes { parents: set(&["binary_operator", "binary_expression", "list_splat_pattern"]), parent_fields: set(&["module_name", "body"]), ..TextNodes::default() },
        TextNodes { kinds: set(&["string"]), fields: set(&["value"]), parents: set(&["call"]), values: set(&["self", "x"]), ..TextNodes::default() },
        TextNodes { relations: set(&["comment"]), ..TextNodes::default() },
        TextNodes::default(),
    ];
    let cases: &[(&str, &str)] = &[
        ("python", "# c\nimport os as o  # o\ndef f(self, *a, b=2):\n    return o.g(a | b, self.x) + (1 +\n"),
        ("python", "class C(B):\n    @d(x)\n    def m(self): return [y for y in self.x if y]\n"),
        ("typescript", "import { a } from 'b';\nfunction g(n: number) { return a(n) + 1; }\n"),
        ("rust", "// c\nfn main() { /* b */ let x = S { a: 1 }; println!(\"{x}\"); }\n"),
    ];
    for &(label, source) in cases {
        let lang = dialect_by_label(label).unwrap_or_else(|| panic!("no dialect {label}"));
        let grammar = Grammar::new(lang).unwrap();
        let source = Arc::new(crate::code_rule_dsl::tape::Text::from(source));
        let image = TapeImage::parse(&grammar, &source, &|| false).unwrap().unwrap().primary;
        let lines = Arc::new(LineTable::new(&source, crate::code_rule_dsl::lines::terminators(lang)));
        let facts = Arc::new(core::from_image(Arc::clone(&source), &grammar, image, lines).unwrap());
        let dialect = Dialect::new(core::facts_tag(&facts)).unwrap();
        let p = Projected::new(1, Arc::clone(&facts), Some(&dialect), Shape::Core, false, None);
        let mut read = 0;
        for nodes in &sets {
            let codes = nodes.of_dialect(&dialect);
            for (_, id, _) in p.node_ids() {
                let by_name = nodes.reads(p.f(), id, &dialect);
                assert_eq!(codes.reads(nodes, p.f(), id, &dialect), by_name, "{label}: node {id} ({}) in {nodes:?}", facts.alone(|f| dialect.name(f, id)));
                read += usize::from(by_name);
            }
        }
        assert!(read > 0, "{label}: the sets read no node");
    }
}

/// A negated `text` read narrows the nodes given `text` as a positive one does: by the field the node is in
/// (PYI025's `field(a, "alias", al), !text(al, "AbstractSet")`), the constant it is compared with, or its fixed kind.
/// Of a constant within the bound it needs no text past the bound, even of a fixed kind; compared with a variable, its
/// fixed kind's text is made at any length.
#[test]
fn a_negated_text_read_narrows_the_nodes_it_tests() {
    let prelude = std::fs::read_to_string(crate::code_rule_dsl::logic::rr::library().join("core.rerail")).unwrap();
    let set = |names: &[&str]| names.iter().map(|k| k.to_string()).collect::<BTreeSet<_>>();
    for (body, read, long) in [
        ("out(\"AbstractSet\") :- field(_, \"alias\", n), !text(n, \"AbstractSet\").", TextNodes { fields: set(&["alias"]), ..TextNodes::default() }, set(&[])),
        ("out(\"self\") :- node(_, n, _, _, _), !text(n, \"self\").", TextNodes { values: set(&["self"]), ..TextNodes::default() }, set(&[])),
        ("out(\"self\") :- kind(n, \"identifier\"), !text(n, \"self\").", TextNodes { kinds: set(&["identifier"]), ..TextNodes::default() }, set(&[])),
        ("out(t) :- kind(n, \"identifier\"), kind(s, \"string\"), text(s, t), !text(n, t).", TextNodes { kinds: set(&["identifier", "string"]), ..TextNodes::default() }, set(&["identifier", "string"])),
    ] {
        let program = crate::code_rule_dsl::logic::rr::parse_version(&format!("{prelude}\n.decl out(t: symbol)\n{body}\n.output out\n")).unwrap();
        let demand = crate::code_rule_dsl::logic::plan::text_demand::text_kind_demand(&program, &[]);
        assert_eq!(demand.read, Some(read), "{body}: the nodes given text");
        assert_eq!(demand.long, long, "{body}: the kinds whose text is made at any length");
        assert_eq!((demand.any.len(), demand.negated_any), (0, 0), "{body}: no node of any kind");
    }
}

/// A base relation's name (`kind`, `field`, `child`) the program gives rules of its own is a relation like any
/// other: it narrows the nodes whose text is read only by what its rules give. Here they give nothing narrower than
/// `edge`, so every node's text is read. `node`'s projection `kind(n, k) :- node(_, n, k, _, _)` is `kind` itself.
#[test]
fn a_derived_base_name_narrows_no_text() {
    let decls = ".decl edge(a: node, b: node)\n.decl text(n: node, t: symbol)\n.decl node(d: node, n: node, k: symbol, s: number, e: number)\n.input edge, text, node\n\
                 .decl kind(n: node, k: symbol)\n.decl field(p: node, f: symbol, c: node)\n.decl child(p: node, c: node, i: number)\n\
                 .decl out(t: symbol)\n.output out\n";
    for (derives, body) in [
        ("kind(n, \"call\") :- edge(n, _).", "out(t) :- kind(n, \"call\"), text(n, t)."),
        ("field(p, \"name\", c) :- edge(p, c).", "out(t) :- field(_, \"name\", n), text(n, t)."),
        ("field(p, \"attribute\", c) :- edge(p, c).", "out(t) :- field(_, \"attribute\", n), text(n, t)."),
        ("child(p, c, 0) :- edge(p, c).\nkind(n, \"dotted_name\") :- edge(n, _).", "out(t) :- kind(n, \"dotted_name\"), child(n, c, 0), text(c, t)."),
        // `child` alone derived, `kind` the base relation: only the `child` guard keeps `parents_of` from narrowing
        // the child's text to the children of `dotted_name` nodes.
        ("child(p, c, 0) :- edge(p, c).", "out(t) :- kind(n, \"dotted_name\"), child(n, c, 0), text(c, t)."),
        // `node`'s projection and a rule of the program's own: `kind` is the program's.
        ("kind(n, k) :- node(_, n, k, _, _).\nkind(n, \"call\") :- edge(n, _).", "out(t) :- kind(n, \"call\"), text(n, t)."),
    ] {
        let program = crate::code_rule_dsl::logic::rr::parse_version(&format!("{decls}{derives}\n{body}\n")).unwrap();
        let demand = crate::code_rule_dsl::logic::plan::text_demand::text_kind_demand(&program, &[]);
        assert_eq!(demand.read, None, "{derives} / {body}: every node's text");
        assert!(!demand.any.is_empty(), "{derives} / {body}: a text of a node of any kind");
    }
    // `node`'s projection alone (the lowering's, `rr::lower` `projections`) is `kind` itself: it narrows.
    let program = crate::code_rule_dsl::logic::rr::parse_version(&format!("{decls}kind(n, k) :- node(_, n, k, _, _).\nout(t) :- kind(n, \"call\"), text(n, t).\n")).unwrap();
    assert_eq!(crate::code_rule_dsl::logic::plan::text_demand::text_kind_demand(&program, &[]).read, Some(TextNodes { kinds: BTreeSet::from(["call".to_owned()]), ..TextNodes::default() }));
}

/// A negated `text` read demands the rows it tests, as a positive one does: a policy whose only read of a node's text
/// is `!text(v, "self")` finds the same alone as beside a policy that reads those nodes' text. Alone, no identifier's
/// text was made, and the negation held of `self` too.
#[test]
fn a_negated_text_read_finds_the_same_alone_and_beside_a_reader() {
    let dir = tempfile::tempdir().unwrap();
    let at = |name: &str| dir.path().join(name);
    std::fs::create_dir_all(at("root")).unwrap();
    std::fs::write(at("root/a.py"), "self.x: int\nother.y: int\n").unwrap();
    let policy = |id: &str, rule: &str| format!(".policy \"t:{id}\" revision 1\n.language python\n.mode steer\n.scope include \"**/*\"\n{rule}\n");
    std::fs::write(at("negated.rerail"), policy("negated", ".violation Odd(at: node) code \"odd\" \"an attribute of a name other than self\"\nOdd(t) :- kind(t, \"attribute\"), field(t, \"object\", v), kind(v, \"identifier\"), !text(v, \"self\").")).unwrap();
    std::fs::write(at("reader.rerail"), policy("reader", ".violation Named(at: node) code \"named\" \"a name\"\nNamed(v) :- kind(v, \"identifier\"), text(v, \"nothing\").")).unwrap();
    let lines = |policies: &[&str], out: &str| -> Vec<i64> {
        let paths: Vec<PathBuf> = policies.iter().map(|p| at(p)).collect();
        let report = crate::code_rule_dsl::tools::run_policies(&paths, &at("root"), &at(out), &serde_json::Value::Null).unwrap();
        report["diagnostics"].as_array().unwrap().iter().filter(|d| d["code"] == "odd").map(|d| d["line"].as_i64().unwrap()).collect()
    };
    assert_eq!(lines(&["negated.rerail"], "alone"), [2], "alone");
    assert_eq!(lines(&["negated.rerail", "reader.rerail"], "beside"), [2], "beside a reader");
}

/// `node_text` (a node's exact text, at any length) is answered on request (decision 0174): each reader asks for the
/// nodes its other literals bind, less those that read the text; a relation that reads `node_text` is read through
/// its widened copy; a negation asks for the nodes it tests. A reader that binds its node by nothing else keeps it an
/// input, for every node.
/// Made for every node, a module's text, each class's in it and each function's in those were all interned (390 MB of
/// atoms from 69 MB of source).
#[test]
fn node_text_answered_on_request() {
    let decls = ".decl node(d: number, n: node, k: symbol, a: number, b: number)\n.decl child(p: node, c: node, i: number)\n.decl field(p: node, f: symbol, c: node)\n.decl node_text(n: node, s: symbol)\n.input node, child, field, node_text\n.decl out(s: symbol)\n.output out\n.decl named(n: node, s: symbol)\n";
    let requests = |body: &str| -> Option<Vec<String>> {
        let program = crate::code_rule_dsl::logic::rr::parse_version(&format!("{decls}{body}\n")).unwrap();
        if program.input_names().iter().any(|i| i == "node_text") {
            return None;
        }
        let head = |r: crate::code_rule_dsl::logic::program_image::RuleRef<'_>| program.rel_name(r.head().rel());
        let mut out: Vec<String> = program.rules().filter(|&r| head(r).starts_with("rr_node_text_req") || head(r).starts_with("rr_wide_")).map(|r| format!("{}.", program.show_rule(r).replace('$', ""))).collect();
        out.sort();
        Some(out)
    };
    let one = |body: &str, want: &[&str]| assert_eq!(requests(body), Some(want.iter().map(|s| s.to_string()).collect()), "{body}");
    one("out(s) :- node(_, m, \"module\", _, _), node_text(m, s).", &["rr_node_text_req(m) :- node(_, m, \"module\", _, _)."]);
    one("out(s) :- field(_, \"type\", y), node_text(y, s).", &["rr_node_text_req(y) :- field(_, \"type\", y)."]);
    // A literal that reads the text is left out; the rest that binds the node is the request, a variable read once a
    // wildcard (decision 0291).
    one("out(s) :- field(p, \"name\", y), node_text(y, s), node(_, q, \"call\", _, _), field(q, \"function\", f), node_text(f, s), child(p, x, 0).", &[
        "rr_node_text_req(f) :- node(_, q, \"call\", _, _), field(q, \"function\", f).",
        "rr_node_text_req(y) :- field(p, \"name\", y), child(p, _, 0).",
    ]);
    // Decision 0291. A reader that pairs nodes by kind, read only with its first node bound: the request for that node
    // also joins what its reader binds it by (`rr_node_text_req_by_pair_0`). The request for the other loses the
    // witness `v` and the atoms the rest already holds (`node(_, _, k, _, _)` beside `node(_, e, k, _, _)`): it was
    // every same-kind pair. Its nodes are one document's (decision 0729 rule 2, RR303).
    one(".decl pair(v: node, e: node)\npair(v, e) :- node(d, e, \"string\", _, _), node(d, v, k, _, _), node(d, e, k, _, _), node_text(v, s), node_text(e, s).\nout(t) :- field(_, \"right\", v), pair(v, _), t = \"x\".", &[
        "rr_node_text_req(e) :- node(_, e, \"string\", _, _).",
        "rr_node_text_req(v) :- node(d, e, \"string\", _, _), node(d, v, k, _, _), node(d, e, k, _, _), rr_node_text_req_by_pair_0(v).",
        "rr_node_text_req_by_pair_0(rr_dn) :- field(_, \"right\", rr_dn).",
    ]);
    // A node bound by a relation that reads node_text: through its widened copy, on the columns it binds without it.
    // `named`'s own request is narrowed by its one reader's ask (decision 0291).
    one("named(n, s) :- node(_, n, \"identifier\", _, _), node_text(n, s).\nout(t) :- named(n, \"x\"), field(n, \"name\", m), node_text(m, t).", &[
        "rr_node_text_req(m) :- rr_wide_node_text_named(n), field(n, \"name\", m).",
        "rr_node_text_req(n) :- node(_, n, \"identifier\", _, _), rr_node_text_req_by_named_0(n).",
        "rr_node_text_req_by_named_0(rr_dn) :- field(rr_dn, \"name\", _).",
        "rr_wide_node_text_named(n) :- node(_, n, \"identifier\", _, _).",
    ]);
    // A negation asks for the nodes it tests.
    one("out(s) :- node(_, n, \"call\", _, _), !node_text(n, \"x\"), s = \"y\".", &["rr_node_text_req(n) :- node(_, n, \"call\", _, _)."]);
    // Every node: eager, as before.
    assert_eq!(requests("out(s) :- node_text(_, s)."), None);
}

/// What an edit changes of `node_order` (measured for the stable order keys): over `ORDER_PAIRS` (lines `step\told
/// file\tnew file`, Python), the rows deleted plus inserted under each key: the preorder index (today's), a granule
/// run's rank and the index inside the granule (no state: the same for a full run), and the floor, the nodes whose
/// ids change (their rows change under any key).
#[test]
#[ignore]
fn node_order_keys_census() {
    let pairs = std::fs::read_to_string(std::env::var("ORDER_PAIRS").expect("ORDER_PAIRS")).unwrap();
    // Each scheme's rows (id, key) of a document.
    let rows = |path: &str| -> [BTreeSet<(i64, i64)>; 3] {
        let src = std::fs::read_to_string(path).unwrap();
        let (_, p) = leaf_ids("python", "a.py", &src);
        let dialect = Dialect::new(core::facts_tag(&p.facts)).unwrap();
        let of = granules::granule_of(&p, &dialect);
        let n = p.len() as usize;
        let mut pre = BTreeSet::new();
        let mut runs = BTreeSet::new();
        let mut ids = BTreeSet::new();
        let mut keys = BTreeSet::new();
        let (mut rank, mut idx) = (0i64, vec![0i64; of.iter().max().map_or(1, |&m| m as usize + 1)]);
        for l in 0..n {
            let id = p.global(l as u32);
            if l > 0 && of[l] != of[l - 1] {
                rank += 1;
            }
            let g = of[l] as usize;
            pre.insert((id, l as i64));
            runs.insert((id, rank << 32 | idx[g]));
            assert_eq!(runs.len(), pre.len());
            keys.insert((id, i64::from(p.order(l as u32))));
            idx[g] += 1;
            ids.insert((id, 0));
        }
        assert_eq!(runs.len(), keys.len());
        [pre, keys, ids]
    };
    let mut total = [[0usize; 3]; 3];
    for line in pairs.lines() {
        let mut f = line.split('\t');
        let (step, old, new) = (f.next().unwrap(), f.next().unwrap(), f.next().unwrap());
        let (a, b) = (rows(old), rows(new));
        let d: Vector<usize> = (0..3).map(|i| a[i].symmetric_difference(&b[i]).count()).collect();
        let s = ["06", "07", "08"].iter().position(|x| *x == step).unwrap();
        for i in 0..3 {
            total[s][i] += d[i];
        }
        println!("{step} {:>6} nodes  preorder {:>6}  runs {:>6}  floor {:>6}  {}", b[0].len(), d[0], d[1], d[2], new.rsplit('/').take(2).collect::<Vec<_>>().join(" < "));
    }
    for (s, t) in total.iter().enumerate() {
        println!("step {}: preorder {}  runs {}  floor {}", ["06", "07", "08"][s], t[0], t[1], t[2]);
    }
}

/// A phase whose exports hold no node projects only the subtrees of the kinds its rules start from (`node_anchors`):
/// a kind reached below another is no anchor of its own; a parent, an ancestor, a child's place among unnamed
/// siblings, a node no kind or descent proves, or an export holding a node, keeps every node.
#[test]
fn a_phase_projects_the_subtrees_its_rules_start_from() {
    let prelude = std::fs::read_to_string(crate::code_rule_dsl::logic::rr::library().join("core.rerail")).unwrap();
    let kinds = |ks: &[&str]| Ok(ks.iter().map(|k| k.to_string()).collect::<BTreeSet<String>>());
    let phase = |body: &str, out: &str| format!("{prelude}\n.phase p\n.export out\n.decl out({out})\n{body}\n.output out\n");
    for (src, want) in [
        (phase("out(t) :- kind(i, \"import_statement\"), field(i, \"name\", n), kind(n, \"dotted_name\"), text(n, t).", "t: symbol"), kinds(&["import_statement"])),
        (phase(".decl imp(i: node, q: symbol)\nimp(i, q) :- kind(i, \"import_statement\"), child(i, n, 0), text(n, q).\nout(q) :- imp(i, q), kind(i, \"import_statement\"), docof(i, _).", "q: symbol"), kinds(&["import_statement"])),
        (phase("out(t) :- kind(i, \"import_statement\"), !child(i, _, 1), text(i, t).", "t: symbol"), kinds(&["import_statement"])),
        (phase("out(t) :- kind(i, \"import_statement\"), child(p, i, _), text(p, t).", "t: symbol"), Err(String::new())),
        (phase("out(t) :- kind(i, \"import_statement\"), within(i, f), text(f, t).", "t: symbol"), Err(String::new())),
        (phase("out(t) :- kind(i, \"import_statement\"), child(_, i, k), k = 0, text(i, t).", "t: symbol"), Err(String::new())),
        (phase("out(t) :- node(_, n, _, _, _), text(n, t).", "t: symbol"), Err(String::new())),
        (phase("out(i) :- kind(i, \"import_statement\").", "i: node"), Err(String::new())),
        (format!("{prelude}\n.decl out(t: symbol)\nout(t) :- kind(i, \"import_statement\"), text(i, t).\n.output out\n"), Err(String::new())),
    ] {
        let (program, matchers) = crate::code_rule_dsl::logic::plan::corpus::preparation::text::matcher_relations(crate::code_rule_dsl::logic::rr::parse_version(&src).unwrap()).unwrap();
        let got = crate::code_rule_dsl::logic::plan::text_demand::node_anchors(&program, &program.settings().unwrap(), &matchers);
        let body = src.rsplit(".decl out").next().unwrap_or("");
        match &want {
            Ok(k) => assert_eq!(got.as_ref().ok(), Some(k), "{body}: {got:?}"),
            Err(_) => assert!(got.is_err(), "{body}: {got:?}"),
        }
    }
}

/// A rule reading the text of a node no kind fixes gets twins reading `rr_long_text_node(n)` (`long_text_twins`): a
/// node's own fact, as `text` is, so the phase still projects only the subtrees its rules start from. Read as a
/// relation of nodes from anywhere, it kept every node: PostHog's `py_from_name` visited all 41 M nodes.
#[test]
fn a_long_text_twin_keeps_its_phases_anchors() {
    let prelude = std::fs::read_to_string(crate::code_rule_dsl::logic::rr::library().join("core.rerail")).unwrap();
    let src = format!("{prelude}\n.phase p\n.export out\n.decl out(t: symbol)\nout(t) :- kind(i, \"import_from_statement\"), field(i, \"name\", n), text(n, t).\n.output out\n");
    let (program, matchers) = crate::code_rule_dsl::logic::plan::corpus::preparation::text::matcher_relations(crate::code_rule_dsl::logic::rr::parse_version(&src).unwrap()).unwrap();
    let (program, made) = crate::code_rule_dsl::logic::plan::corpus::preparation::text::long_text_twins(program, &matchers).unwrap();
    assert!(made > 0, "the rule reads the text of a node no kind fixes");
    let got = crate::code_rule_dsl::logic::plan::text_demand::node_anchors(&program, &program.settings().unwrap(), &matchers);
    assert_eq!(got, Ok(["import_from_statement".to_owned()].into_iter().collect::<BTreeSet<String>>()));
}

/// What a kind is to the granules (a definition, a wrapper, a body, a container's owner) is a table by kind code,
/// made once per grammar from the kind names (`Dialect::granule_kind`), not names matched for each node: in every
/// grammar the table says what the names say.
#[test]
fn granule_kinds_are_a_table_by_kind_code() {
    for (label, path, source) in [("python", "a.py", "x = 1\n"), ("javascript", "a.js", "x;\n"), ("typescript", "a.ts", "x;\n"), ("tsx", "a.tsx", "x;\n"),
        ("php", "a.php", "<?php\nx();\n"), ("rust", "a.rs", "fn f() {}\n"), ("sql", "a.sql", "SELECT 1;\n")] {
        let d = document(7, path, label, source);
        let dialect = Dialect::new(core::facts_tag(&d.facts)).unwrap();
        let mut seen = 0;
        for code in 0..dialect.catalog.kind_count() {
            let name = dialect.catalog.kind_name(code as u16).unwrap_or("");
            // A kind's flags to the granules, and to `name` (`core_rr::name_flags`, by its language's family).
            let want = granules::kind_flags(name);
            seen += usize::from(want != 0);
            assert_eq!(dialect.granule_kind(code as u16), want | core_rr::name_flags(dialect.family(), name), "{label}: {name}");
        }
        assert!(seen > 0, "{label}: no kind starts or holds a granule");
    }
}

/// A node's definition unit (`def_unit`, `units`) walked in order (`units::UnitWalk`) is the one climbed on the tree,
/// for every node, in each format and shape, whole and narrowed to anchors; a unit's nodes (`each_of_unit`) are
/// exactly those whose unit it is, and so are those its walk's steps (`units::unit_next`, the kernels') find. The cases
/// hold decorated functions and classes at module level, in a class body and in a function's body (where a wrapper
/// claims its definition too), a decorator's lambda, classes between defs, and a long document.
#[test]
fn units_walked_are_the_climb() {
    use crate::code_rule_dsl::lines::LineTable;
    use crate::code_rule_dsl::tape::{Grammar, TapeImage, formats::Format};
    let many: String = (0..17_000).map(|i| format!("@d{i}\ndef f{i}():\n    return {i}\n")).collect();
    let cases: &[(&str, &str)] = &[
        ("python", "@top(lambda q: q)\ndef f(a=lambda: 1):\n    class B:\n        x = 1\n        @staticmethod\n        def m(self):\n            def g():\n                return h(1)\n            return g\n        @deco(arg(2))\n        class Inner:\n            y = 2\n    return B\n@cls_deco(z)\nclass C:\n    def n(self):\n        @wrap(w)\n        class D:\n            @d2(v)\n            class E:\n                pass\n        return D\nu = 3\ndef outer():\n    @wrap2(p)\n    def inner():\n        return p2\n    if p:\n        @a\n        @b(c)\n        def k(): pass\n    return inner\n"),
        ("python", &many),
        ("typescript", "export function A() { class K { m() { return 1; } } return K; }\nexport class Z { @dec() f() {} }\n"),
        ("rust", "impl S { fn a(&self) { fn b() {} } }\nmod m { pub fn g() -> u32 { 1 } }\n"),
    ];
    let mut walked = 0;
    for &(label, source) in cases {
        let lang = dialect_by_label(label).unwrap_or_else(|| panic!("no dialect {label}"));
        let grammar = Grammar::new(lang).unwrap();
        let source = Arc::new(crate::code_rule_dsl::tape::Text::from(source));
        for format in Format::ALL {
            let image = crate::code_rule_dsl::tape::formats::as_run(format, || TapeImage::parse(&grammar, &source, &|| false).unwrap().unwrap().primary);
            let lines = Arc::new(LineTable::new(&source, crate::code_rule_dsl::lines::terminators(lang)));
            let facts = Arc::new(core::from_image(Arc::clone(&source), &grammar, image, lines).unwrap());
            let dialect = Dialect::new(core::facts_tag(&facts)).unwrap();
            let anchors: BTreeSet<String> = ["call", "function_definition", "class_definition", "decorator", "function_item"].iter().map(|s| (*s).to_owned()).collect();
            for (shape, narrowed) in [(Shape::Core, false), (Shape::T, false), (Shape::Core, true)] {
                let p = if narrowed {
                    Projected::anchored(1, Arc::clone(&facts), Some(&dialect), shape, &anchors)
                } else {
                    Projected::new(1, Arc::clone(&facts), Some(&dialect), shape, false, None)
                };
                let mut of: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
                for l in 1..p.len() {
                    let u = p.unit_of(&dialect, l).expect("a unit below the root");
                    of.entry(u).or_default().push(l);
                }
                assert_eq!(p.unit_of(&dialect, 0), None, "the root has no unit");
                // The walk (`units::UnitWalk`, the views' read in order) gives each node the climb's unit: every
                // node in order, from each node on in order (a first read past the walk's open nodes), and a
                // stride's jumps forward and back.
                let n = p.len() as u32;
                let climbed: Vec<u32> = (0..n).map(|l| if l == 0 { 0 } else { p.unit_on_tree(&dialect, l) }).collect();
                let mut walk = p.unit_walk(&dialect);
                let starts: Vec<u32> = if n < 400 { (1..n).collect() } else { (1..n).step_by(997).collect() };
                for &s in &starts {
                    let end = if n < 400 { n } else { n.min(s + 300) };
                    for l in s..end {
                        assert_eq!(walk(l), climbed[l as usize], "{label} {format:?} {shape:?} narrowed {narrowed}: walked from {s}, local {l}'s unit");
                    }
                }
                for k in 0..n.min(2000) {
                    let l = 1 + (k * 7919 + 13) % (n - 1).max(1);
                    if l < n {
                        assert_eq!(walk(l), climbed[l as usize], "{label} {format:?} {shape:?} narrowed {narrowed}: jumped to local {l}'s unit");
                    }
                }
                for l in 1..n {
                    assert_eq!(walk(l), climbed[l as usize], "{label} {format:?} {shape:?} narrowed {narrowed}: walked whole, local {l}'s unit");
                }
                walked += n as usize;
                for (&u, want) in &of {
                    let mut got = Vec::new();
                    p.each_of_unit(&dialect, u, |l| got.push(l));
                    assert_eq!(&got, want, "{label} {format:?} {shape:?} narrowed {narrowed}: unit {u}'s nodes");
                    // The kernels' walk of it, a step from each node alone (`units::unit_next`): the same nodes.
                    assert_eq!(&p.unit_steps(&dialect, u), want, "{label} {format:?} {shape:?} narrowed {narrowed}: unit {u}'s nodes by its steps");
                }
            }
        }
    }
    assert!(walked > 100_000, "too few nodes walked: {walked}");
}

/// An axis's row count is counted from the tree, without its batch's solve: a guest round digests each input by its
/// length, and the solve, every node's chain of member ancestors as pairs, was made for that count alone (780 MB of
/// a PostHog run's 2.5 GB peak). A scan over `0..len` still reads every pair, solved then.
#[test]
fn an_axis_counts_its_rows_without_its_solve() {
    use crate::code_rule_dsl::facts::core::kind_atom;
    use crate::code_rule_dsl::typing::file_local::Binding;
    let store = ContentStore::open(&temp("axes-len")).unwrap();
    let docs: Vec<Document> = documents().into_iter().take(4).collect();
    let (batch, _, _, _) = Batch::build(&store, docs, &Projection::default(), &[], &[], false).unwrap();
    let nodes = batch.nodes().total();
    let kind = |r: usize| {
        let (p, local) = batch.locate(View::Node, r, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO });
        let code = crate::code_rule_dsl::facts::core::kind_code(p.f().kind(p.node(local as u32)));
        i64::from(kind_atom(p.tag(), batch.dialects[p.tag()].canonical.get(usize::from(code)).copied().unwrap_or(code)))
    };
    let set: Vector<i64> = Vector::from([0, nodes / 3, nodes / 2].map(kind));
    let sources = [
        ("containment", within::Within::new(Arc::clone(&batch), within::Mode::Tree)),
        ("nearest", within::Within::axis(Arc::clone(&batch), within::Axis::Nearest, &set, Binding::Cpu)),
        ("inside", within::Within::axis(Arc::clone(&batch), within::Axis::Inside, &set, Binding::Cpu)),
    ];
    // The last two documents' nodes, as a guest round's new documents (`retain::owners_delta`).
    let new_from = batch.nodes().at(2);
    let new_ids: BTreeSet<i64> = (new_from..nodes).map(|r| batch.id(r, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO })).collect();
    for (name, source) in sources {
        let len = source.len();
        assert!(len > 0, "{name}");
        assert!(!source.is_solved(), "{name}: counted without its solve");
        let owned: BTreeSet<(i64, i64)> = source.rows_owned(0, &|n| new_ids.contains(&n)).expect("a batch's view finds a document's rows").into_iter().map(|r| (source.value(r, 0), source.value(r, 1))).collect();
        assert!(!source.is_solved(), "{name}: the new documents' rows found without its solve");
        let scanned: BTreeSet<(i64, i64)> = (0..len).map(|r| (source.value(r, 0), source.value(r, 1))).collect();
        assert!(!owned.is_empty(), "{name}");
        assert_eq!(owned, scanned.iter().filter(|(n, _)| new_ids.contains(n)).copied().collect(), "{name}: exactly the new documents' rows");
        assert_eq!(scanned.len(), len, "{name}: a scan reads every pair once");
        assert!(source.is_solved(), "{name}: solved by the scan");
        assert_eq!(source.len(), len, "{name}");
    }
}

/// A solved axis probed by `n` reads each row's values off its solve as it finds them (`lookup_read`): the rows and
/// values `lookup` and `value` give, for every node, with no list of rows made. Unsolved, it gives nothing, and the
/// probe takes `lookup`'s rows made per lookup.
#[test]
fn a_solved_axis_reads_a_nodes_rows_as_it_finds_them() {
    use crate::code_rule_dsl::facts::core::kind_atom;
    use crate::code_rule_dsl::typing::file_local::Binding;
    let store = ContentStore::open(&temp("axes-read")).unwrap();
    let docs: Vec<Document> = documents().into_iter().take(4).collect();
    let (batch, _, _, _) = Batch::build(&store, docs, &Projection::default(), &[], &[], false).unwrap();
    let nodes = batch.nodes().total();
    let kind = |r: usize| {
        let (p, local) = batch.locate(View::Node, r, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO });
        let code = crate::code_rule_dsl::facts::core::kind_code(p.f().kind(p.node(local as u32)));
        i64::from(kind_atom(p.tag(), batch.dialects[p.tag()].canonical.get(usize::from(code)).copied().unwrap_or(code)))
    };
    let set: Vec<i64> = [0, nodes / 3, nodes / 2].map(kind).to_vec();
    for (name, axis) in [("nearest", within::Axis::Nearest), ("inside", within::Axis::Inside)] {
        let source = within::Within::axis(Arc::clone(&batch), axis, &set, Binding::Cpu);
        let id = batch.id(nodes / 2, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO });
        assert!(!source.lookup_read(0, id, &[0, 1], &mut |_, _| panic!("{name}: read before its solve")), "{name}: unsolved, nothing read");
        let _ = (0..source.len()).count();
        let _ = source.value(0, 0);
        assert!(source.is_solved(), "{name}");
        let mut read_rows = 0;
        for r in 0..nodes {
            let n = batch.id(r, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO });
            let want: Vec<(usize, i64, i64)> = source.lookup(0, &[n]).unwrap().into_iter().map(|row| (row, source.value(row, 0), source.value(row, 1))).collect();
            let mut got = Vec::new();
            assert!(source.lookup_read(0, n, &[1, 0], &mut |row, v| got.push((row, v[1], v[0]))), "{name}");
            assert_eq!(got, want, "{name}: node row {r}");
            read_rows += got.len();
        }
        assert!(read_rows > 0, "{name}: some node has a member ancestor");
        // The nearest axis's rows by `n` read a chunk at once (`read_own_batch`): each node's row as `lookup` gives
        // it, or none, every node in chunks of 200. Another axis has a row an ancestor: no such read.
        let ids: Vec<i64> = (0..nodes).map(|r| batch.id(r, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO })).collect();
        for values in ids.chunks(200) {
            let k = values.len();
            let (mut out, mut found) = (vec![0i64; 2 * k], vec![9u8; k]);
            let read = source.read_own_batch(0, values, &[1, 0], &mut out, &mut found, &mut crate::code_rule_dsl::facts::vtab::ProbeCursor::default());
            if axis != within::Axis::Nearest {
                assert!(!read, "{name}: a row an ancestor, no read by `n`");
                break;
            }
            assert!(read, "{name}");
            for (r, &n) in values.iter().enumerate() {
                let want: Vec<[i64; 2]> = source.lookup(0, &[n]).unwrap().into_iter().map(|row| [source.value(row, 1), source.value(row, 0)]).collect();
                assert!(want.len() <= 1, "{name}: at most one nearest ancestor");
                assert_eq!(found[r], u8::from(!want.is_empty()), "{name}: node {n}");
                if let Some(&one) = want.first() {
                    assert_eq!([out[2 * r], out[2 * r + 1]], one, "{name}: node {n}");
                }
            }
        }
        // By `a`, the rows `lookup` gives, read as found (91edf65158): each with its `n`.
        let want: Vec<(usize, i64)> = source.lookup(1, &[id]).unwrap().into_iter().map(|row| (row, source.value(row, 0))).collect();
        let mut got = Vec::new();
        assert!(source.lookup_read(1, id, &[0], &mut |row, v| got.push((row, v[0]))), "{name}: by `a`, read as found");
        assert_eq!(got, want, "{name}: by `a`, `lookup`'s rows");
    }
}

/// A solved axis probed by `a` gives exactly the rows whose outer node is `a`, ascending, for every node: what its
/// scan holds (`by_outer`, made once from the solve, where a probe walked `a`'s subtree and searched each run).
#[test]
fn a_solved_axis_by_its_outer_node_is_the_scans_rows_of_it() {
    use crate::code_rule_dsl::facts::core::kind_atom;
    use crate::code_rule_dsl::typing::file_local::Binding;
    let store = ContentStore::open(&temp("axes-by-outer")).unwrap();
    let docs: Vec<Document> = documents().into_iter().take(4).collect();
    let (batch, _, _, _) = Batch::build(&store, docs, &Projection::default(), &[], &[], false).unwrap();
    let nodes = batch.nodes().total();
    let kind = |r: usize| {
        let (p, local) = batch.locate(View::Node, r, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO });
        let code = crate::code_rule_dsl::facts::core::kind_code(p.f().kind(p.node(local as u32)));
        i64::from(kind_atom(p.tag(), batch.dialects[p.tag()].canonical.get(usize::from(code)).copied().unwrap_or(code)))
    };
    let set: Vec<i64> = [0, nodes / 3, nodes / 2].map(kind).to_vec();
    for (name, axis) in [("nearest", within::Axis::Nearest), ("inside", within::Axis::Inside)] {
        let source = within::Within::axis(Arc::clone(&batch), axis, &set, Binding::Cpu);
        let _ = source.value(0, 0);
        assert!(source.is_solved(), "{name}: solved by a scan's read");
        let len = source.len();
        let mut by_outer: std::collections::BTreeMap<i64, Vec<usize>> = std::collections::BTreeMap::new();
        for row in 0..len {
            by_outer.entry(source.value(row, 1)).or_default().push(row);
        }
        assert!(by_outer.values().any(|rows| rows.len() > 1), "{name}: some member holds several nodes");
        for r in 0..nodes {
            let a = batch.id(r, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO });
            let got: Vec<usize> = source.lookup(1, &[a]).unwrap().into_iter().collect();
            assert_eq!(got, by_outer.get(&a).cloned().unwrap_or_default(), "{name}: node row {r}");
        }
    }
}

/// Join-class planning over a kind-set axis or containment probed by a few keys makes no batch solve: neither the
/// class's plan (which asks how the device would read each atom: `device_readable`, `device_viewed`) nor its run makes
/// the solve or chooses it (`complete_rows`). A view made on lookup whose rows lie in no block is read by no CPU class
/// since d56d445326 (`class_code_calls_nothing_of_setfix`), so the rule walks, counted unfit, and its rows are the
/// axis's lookups, by the node, by the outer node, and by both.
#[test]
fn a_class_over_an_axis_probed_by_few_keys_makes_no_solve() {
    use crate::code_rule_dsl::facts::core::kind_atom;
    use crate::code_rule_dsl::logic::native::setfix;
    use crate::code_rule_dsl::typing::file_local::Binding;
    let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    let store = ContentStore::open(&temp("axes-class")).unwrap();
    let docs: Vec<Document> = documents().into_iter().take(4).collect();
    let (batch, _, _, _) = Batch::build(&store, docs, &Projection::default(), &[], &[], false).unwrap();
    let nodes = batch.nodes().total();
    let kind = |r: usize| {
        let (p, local) = batch.locate(View::Node, r, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO });
        let code = crate::code_rule_dsl::facts::core::kind_code(p.f().kind(p.node(local as u32)));
        i64::from(kind_atom(p.tag(), batch.dialects[p.tag()].canonical.get(usize::from(code)).copied().unwrap_or(code)))
    };
    let set: Vec<i64> = [0, nodes / 3, nodes / 2].map(kind).to_vec();
    let id = |r: usize| batch.id(r, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO });
    let db_path = temp("axes-class-db");
    drop(ContentStore::open(&db_path).unwrap());
    let db = Connection::open(db_path).unwrap();
    crate::code_rule_dsl::logic::native::register(&db).unwrap();
    crate::code_rule_dsl::logic::native::register_symbols(&db).unwrap();
    let axes: [(&str, fn(&Arc<Batch>, &[i64]) -> within::Within); 3] = [
        ("containment", |b, _| within::Within::new(Arc::clone(b), within::Mode::Tree)),
        ("nearest", |b, s| within::Within::axis(Arc::clone(b), within::Axis::Nearest, s, Binding::Cpu)),
        ("inside", |b, s| within::Within::axis(Arc::clone(b), within::Axis::Inside, s, Binding::Cpu)),
    ];
    for (name, make) in axes {
        let axis = Arc::new(make(&batch, &set));
        let src: Arc<dyn crate::code_rule_dsl::facts::vtab::Source> = Arc::clone(&axis) as _;
        // A few nodes deep in their documents, and the outer nodes their lookups find: a lookup each, not the solve.
        let ns: Vec<i64> = (1..=6).map(|i| id(nodes * i / 7 + 2)).collect();
        let pairs = |col: usize, keys: &[i64]| -> Vec<(i64, i64)> {
            let mut rows: Vec<(i64, i64)> = keys.iter().flat_map(|&k| src.lookup(col, &[k]).unwrap_or_default()).map(|r| (src.value(r, 0), src.value(r, 1))).collect();
            rows.sort_unstable();
            rows.dedup();
            rows
        };
        let by_n = pairs(0, &ns);
        let mut outer: Vec<i64> = by_n.iter().map(|&(_, a)| a).collect();
        outer.sort_unstable();
        outer.dedup();
        outer.truncate(4);
        let by_a = pairs(1, &outer);
        assert!(!by_n.is_empty() && !by_a.is_empty(), "{name}: the keys find rows");
        assert!(!axis.is_solved(), "{name}: the lookups made no solve");
        setfix::hold_source(&db, "axis_t", Arc::clone(&src), b"ii".to_vec());
        let h = format!("r:{}", hex("axis_t"));
        // Each case's keys in a table of its own: setfix holds an external table's rows as it first read them.
        let cases = [
            ("n", ns.iter().map(|&n| vec![n]).collect::<Vec<_>>(), "pos {q} v0", by_n.clone()),
            ("a", outer.iter().map(|&a| vec![a]).collect(), "pos {q} v1", by_a.clone()),
            ("n, a", by_n.iter().map(|&(n, a)| vec![n, a]).collect(), "pos {q} v0 v1", by_n.clone()),
        ];
        for (i, (by, keys, read, want)) in cases.into_iter().enumerate() {
            let (t, k) = (format!("q_{name}_{i}"), keys[0].len());
            let cols: Vec<String> = (0..k).map(|c| format!("c{c}")).collect();
            db.execute_batch(&format!("CREATE TEMP TABLE {t} ({}); DROP TABLE IF EXISTS temp.h0; CREATE TEMP TABLE h0 (c0, c1);", cols.join(", "))).unwrap();
            for key in &keys {
                db.execute(&format!("INSERT INTO {t} VALUES ({})", vec!["?"; k].join(", ")), rusqlite::params_from_iter(key)).unwrap();
            }
            let q = format!("t:x:{}:{}:{}", hex(&format!("temp.{t}")), hex(&cols.join(", ")), "i".repeat(k));
            let rule = format!("{}\npos {h} v0 v1\nhead v0 v1", read.replace("{q}", &q));
            setfix::open(&db, &format!("name axis_class\nrel h0 ii empty\nseed 0 {}", hex(&rule))).unwrap();
            setfix::run(&db, "axis_class", 0).unwrap();
            // Its class is planned at its first run (asking `device_readable`/`device_viewed` without solving the
            // axis); a view made on lookup whose rows lie in no block is read by no CPU class since d56d445326
            // (`class_code_calls_nothing_of_setfix`), so it walks, counted unfit, and still makes no solve.
            let by_class = setfix::class_runs(&db, "axis_class").unwrap().iter().sum::<u64>();
            assert_eq!(by_class, 0, "{name} by {by}: a view made on lookup is read by no class");
            setfix::close(&db, "axis_class").unwrap();
            let mut rows: Vec<(i64, i64)> = db.prepare("SELECT c0, c1 FROM temp.h0").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
            rows.sort_unstable();
            assert_eq!(rows, want, "{name} by {by}: the class's rows are the axis's lookups");
            assert!(!axis.is_solved(), "{name} by {by}: its class planned (and run: {by_class} runs) on lookups, no solve made");
        }
        // Asked whether it could be read whole, it can; asking chooses nothing, and its lookups still make no solve.
        assert!(src.can_complete_rows(), "{name}: a solvable axis can be read whole");
        let _ = pairs(0, &ns);
        assert!(!axis.is_solved(), "{name}: asked, not chosen");
    }
}

/// A measurement (the reads, after t50): ns per call of `text`'s probe by node over a chunk's documents, bare (its
/// batch's relation) and layered with a value admitted (a chunk with a parsed string's parts), against `node`'s.
#[test]
#[ignore]
fn a_text_reads_cost() {
    use crate::code_rule_dsl::facts::nearest::Binding;
    let store = ContentStore::open(&temp("text-cost")).unwrap();
    let tests = Arc::new(crate::code_rule_dsl::logic::strings::Vocabulary::default());
    let projection = Projection::core();
    let docs: Vec<Document> = documents().into_iter().take(8).collect();
    let (sources, mut grower) = Grower::start(&store, docs, &[], &Matchers::default(), &tests, Binding::Cpu, &projection, &HashMap::new()).unwrap();
    let values = Arc::new(super::values::Values::default());
    let value = document(900_001, "v.py", "python", "x = 1\n");
    values.add(&[900_001], &[], grower.admit(&store, vec![value], &[], &tests, Binding::Cpu, &projection).unwrap());
    let find = |name: &str| Arc::clone(&sources.iter().find(|(n, _)| *n == name).unwrap().1);
    let (text, node) = (find("text"), find("node"));
    let layered = |name: &str, s: &Arc<dyn Source>| super::values::Layered::new(name, Arc::clone(s), Arc::clone(&values));
    let (text_l, node_l) = (layered("text", &text), layered("node", &node));
    let ids: Vec<i64> = (0..node.len()).map(|r| node.value(r, 1)).collect();
    // Every document made (as a chunk's run reads them): `text`'s reads go to its batch's relation.
    let _ = (text.len(), text.value(0, 0));
    eprintln!("text: {} rows, its node column pushed in order: {}", text.len(), text.sorted_range(0, ids[0]).is_some());
    let reps = (2_000_000 / ids.len().max(1)).max(1);
    let time = |what: &str, src: &dyn Source, column: usize, read: usize| {
        let t = std::time::Instant::now();
        let mut sum = 0i64;
        for _ in 0..reps {
            for &n in &ids {
                src.lookup_read(column, n, &[read], &mut |_, v| sum = sum.wrapping_add(v[0]));
            }
        }
        let ns = t.elapsed().as_nanos() as f64 / (reps * ids.len()) as f64;
        eprintln!("{what:<32} {ns:7.1} ns a probe ({} probes, sum {sum})", reps * ids.len());
    };
    let split = |what: &str, f: &mut dyn FnMut(i64) -> i64| {
        let t = std::time::Instant::now();
        let mut sum = 0i64;
        for _ in 0..reps {
            for &n in &ids {
                sum = sum.wrapping_add(f(n));
            }
        }
        eprintln!("{what:<32} {:7.1} ns a probe (sum {sum})", t.elapsed().as_nanos() as f64 / (reps * ids.len()) as f64);
    };
    // The search through `sorted_rows`, which every relation answers (its order's rows), in order or not.
    split("text, its search alone", &mut |n| text.sorted_rows(0, n).map_or(0, |r| r.len() as i64));
    split("text, its search and value", &mut |n| text.sorted_rows(0, n).and_then(|r| r.first()).map_or(0, |&r| text.value(r as usize, 1)));
    split("text, a value read", &mut |n| text.value((n & 0x3fff) as usize % text.len(), 1));
    time("text, bare", &*text, 0, 1);
    time("text, layered with a value", &text_l, 0, 1);
    time("node, bare", &*node, 1, 2);
    time("node, layered with a value", &node_l, 1, 2);
}

/// A measurement (t50, `wstart`'s nearest step at ~375 ns a probe): ns per call of a solved axis's probe by `n`, by
/// its parts, over every node of a few documents.
#[test]
#[ignore]
fn an_axis_probes_cost() {
    use crate::code_rule_dsl::facts::core::kind_atom;
    use crate::code_rule_dsl::typing::file_local::Binding;
    let store = ContentStore::open(&temp("axes-cost")).unwrap();
    let docs: Vec<Document> = documents().into_iter().take(8).collect();
    let (batch, _, _, _) = Batch::build(&store, docs, &Projection::default(), &[], &[], false).unwrap();
    let nodes = batch.nodes().total();
    let kind = |r: usize| {
        let (p, local) = batch.locate(View::Node, r, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO });
        let code = crate::code_rule_dsl::facts::core::kind_code(p.f().kind(p.node(local as u32)));
        i64::from(kind_atom(p.tag(), batch.dialects[p.tag()].canonical.get(usize::from(code)).copied().unwrap_or(code)))
    };
    let set: Vec<i64> = [0, nodes / 3, nodes / 2].map(kind).to_vec();
    let source = within::Within::axis(Arc::clone(&batch), within::Axis::Nearest, &set, Binding::Cpu);
    let _ = source.value(0, 0);
    let ids: Vec<i64> = (0..nodes).map(|r| batch.id(r, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO })).collect();
    let reps = (2_000_000 / nodes.max(1)).max(1);
    let time = |what: &str, f: &mut dyn FnMut(i64) -> i64| {
        let t = std::time::Instant::now();
        let mut sum = 0i64;
        for _ in 0..reps {
            for &n in &ids {
                sum = sum.wrapping_add(f(n));
            }
        }
        let ns = t.elapsed().as_nanos() as f64 / (reps * ids.len()) as f64;
        eprintln!("{what:<40} {ns:7.1} ns a probe ({} probes, sum {sum})", reps * ids.len());
    };
    time("Batch::node", &mut |n| batch.node(n, &mut 0).map_or(0, |(d, l)| d as i64 + i64::from(l)));
    time("Within::lookup, then value", &mut |n| source.lookup(0, &[n]).unwrap().into_iter().map(|r| source.value(r, 1)).sum());
    time("Within::lookup_read", &mut |n| {
        let mut s = 0;
        source.lookup_read(0, n, &[1], &mut |_, v| s += v[0]);
        s
    });
    // The same probes through the set engine's join: a table of (node, repetition) probing the axis held as an input,
    // against the same join without the axis.
    use crate::code_rule_dsl::logic::native::{self as native, component as c};
    let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
    let path = crate::code_rule_dsl::fixtures::temp();
    drop(crate::content_store::ContentStore::open(&path).unwrap());
    let db = rusqlite::Connection::open(path).unwrap();
    native::register(&db).unwrap();
    c::hold_source(&db, "ax", Arc::new(source), b"ii".to_vec());
    db.execute_batch("CREATE TABLE probes(c0, c1); BEGIN").unwrap();
    {
        let mut ins = db.prepare("INSERT INTO probes VALUES (?1, ?2)").unwrap();
        for k in 0..reps as i64 {
            for &n in &ids {
                ins.execute([n, k]).unwrap();
            }
        }
    }
    db.execute_batch("COMMIT").unwrap();
    let probes = format!("t:b:{}:{}:ii", hex("probes"), hex("c0, c1"));
    let joined = |name: &str, body: &str| {
        c::open_spec(&db, &c::spec::ComponentSpec::parse(&format!("name {name}\nrel {name}_out i empty\nnowrite\nseed 0 {}", hex(body))).unwrap().encode()).unwrap();
        let _ = c::run(&db, name, 0).unwrap();
        c::close(&db, name).unwrap();
        c::open_spec(&db, &c::spec::ComponentSpec::parse(&format!("name {name}\nrel {name}_out i empty\nnowrite\nseed 0 {}", hex(body))).unwrap().encode()).unwrap();
        let t = std::time::Instant::now();
        let report = c::run(&db, name, 0).unwrap();
        let s = t.elapsed().as_secs_f64();
        c::close(&db, name).unwrap();
        (s, report)
    };
    let (plain, _) = joined("plain", &format!("pos {probes} v0 v2\nhead v0"));
    let (axis, report) = joined("axis", &format!("pos {probes} v0 v2\npos r:{} v0 v1\nhead v1", hex("ax")));
    let n = (reps * ids.len()) as f64;
    eprintln!("join: scan alone {:.1} ns a row, with the axis's probe {:.1} ns a row: the probe {:.1} ns ({report})", plain * 1e9 / n, axis * 1e9 / n, (axis - plain) * 1e9 / n);
}

/// Decision 0353 step 5: a solvable axis's answer is one relation of ids in a block, written once: each row's two
/// ids, as `value` reads them, in its order, every column at its place, which the device reads where it lies
/// (`Source::in_block`), with room for an index on each column. Asked again, it is the same relation. Span
/// containment has no solve, and no such relation.
#[test]
fn a_solved_axis_is_one_relation_of_ids_in_a_block() {
    use crate::code_rule_dsl::facts::core::kind_atom;
    use crate::code_rule_dsl::typing::file_local::Binding;
    let store = ContentStore::open(&temp("axes-ids")).unwrap();
    let docs: Vec<Document> = documents().into_iter().take(4).collect();
    let (batch, _, _, _) = Batch::build(&store, docs, &Projection::default(), &[], &[], false).unwrap();
    let nodes = batch.nodes().total();
    let kind = |r: usize| {
        let (p, local) = batch.locate(View::Node, r, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO });
        let code = crate::code_rule_dsl::facts::core::kind_code(p.f().kind(p.node(local as u32)));
        i64::from(kind_atom(p.tag(), batch.dialects[p.tag()].canonical.get(usize::from(code)).copied().unwrap_or(code)))
    };
    let set: Vec<i64> = [0, nodes / 3, nodes / 2].map(kind).to_vec();
    for (name, source) in [
        ("containment", within::Within::new(Arc::clone(&batch), within::Mode::Tree)),
        ("nearest", within::Within::axis(Arc::clone(&batch), within::Axis::Nearest, &set, Binding::Cpu)),
        ("inside", within::Within::axis(Arc::clone(&batch), within::Axis::Inside, &set, Binding::Cpu)),
    ] {
        let ib = source.in_block_whole().unwrap_or_else(|| panic!("{name}: its answer in a block"));
        assert_eq!(ib.rows as usize, source.len(), "{name}: every row");
        assert!(ib.rows > 0, "{name}");
        let rel = ib.relation();
        for r in 0..ib.rows {
            assert_eq!((rel.rows.get(r, 0), rel.rows.get(r, 1)), (source.value(r as usize, 0), source.value(r as usize, 1)), "{name}: row {r}");
        }
        let again = source.in_block().expect("again");
        assert!(Arc::ptr_eq(&again.facts, &ib.facts) && again.at == ib.at, "{name}: written once");
        // An index on each column is built in its block: a reader's probe does not copy it (`DevIndex::moved`).
        assert!(ib.own_index(&[0]).is_some() && ib.own_index(&[1]).is_some(), "{name}: room for an index on each column");
    }
    assert!(within::Within::new(Arc::clone(&batch), within::Mode::Span).in_block().is_none(), "span containment has no solve");
}

/// The numbering reads' cases: a projection of each source, in each format, whole, as T and narrowed, with the tape
/// nodes to read (every one, and 64 past the last).
fn id_read_cases() -> Vec<(String, Projected, u32)> {
    use crate::code_rule_dsl::lines::LineTable;
    use crate::code_rule_dsl::tape::{Grammar, TapeImage, formats::Format};
    let mut out = Vec::new();
    let many: String = (0..17_000).map(|i| format!("def f{i}():\n    return {i}\n")).collect();
    let cases: &[(&str, &str)] = &[
        ("python", "import os\nX = 1\n@dec\ndef f(a, b=2):\n    '''doc'''\n    return [x for x in a if x]\n\nclass C(B):\n    def m(self):\n        def inner():\n            pass\n        return inner\n"),
        ("python", &many),
        ("typescript", "import { a } from 'b';\nexport const App = () => 1;\nclass K { x = 1; m(): number { return this.x; } }\nfunction g(n: number) { if (n) { return n; } }\n"),
        // Comments (no lexeme), a spread, a node with no token.
        ("python", "# c\nx = f(1, *a)  # t\nif x:\n    pass\n\n# end\n"),
    ];
    let anchors: BTreeSet<String> = ["call", "call_expression", "function_definition", "method_definition", "class_declaration"].iter().map(|s| (*s).to_owned()).collect();
    for &(label, source) in cases {
        let lang = dialect_by_label(label).unwrap();
        let grammar = Grammar::new(lang).unwrap();
        let source = Arc::new(crate::code_rule_dsl::tape::Text::from(source));
        for format in Format::ALL {
            let image = crate::code_rule_dsl::tape::formats::as_run(format, || TapeImage::parse(&grammar, &source, &|| false).unwrap().unwrap().primary);
            let lines = Arc::new(LineTable::new(&source, crate::code_rule_dsl::lines::terminators(lang)));
            let facts = Arc::new(core::from_image(Arc::clone(&source), &grammar, image, lines).unwrap());
            let dialect = Dialect::new(core::facts_tag(&facts)).unwrap();
            for (shape, narrowed) in [(Shape::Core, false), (Shape::T, false), (Shape::Core, true)] {
                let p = if narrowed { Projected::anchored(1, Arc::clone(&facts), Some(&dialect), shape, &anchors) } else { Projected::new(1, Arc::clone(&facts), Some(&dialect), shape, false, None) };
                let at = format!("{label} {} {shape:?}{}", format.name(), if narrowed { " narrowed" } else { "" });
                out.push((at, p, facts.len() as u32 + 64));
            }
        }
    }
    out
}

/// The token order (`tokens`: `first_token`, `last_token`, `token_before`, `token_after`) read off the rank index is
/// what core_rr made before: the lexemes sorted by span, and per place a search among their starts and ends.
#[test]
fn the_token_order_is_the_sorted_tokens() {
    use super::tokens::TokRel;
    let mut tried = 0;
    // The small cases: the one past a granule's slot is the id reads' (`the_jits_id_reads_are_the_hosts`).
    for (at, p, _) in id_read_cases() {
        if p.len() == 0 || p.facts.len() > 10_000 {
            continue;
        }
        let f_cache = p.facts.own_cache();
        let f = p.facts.read_in(f_cache.as_ref());
        let dialect = Dialect::new(core::facts_tag(&p.facts)).unwrap();
        let places = p.len() + p.ranks().count(Item::Token);
        let span = |l: u32| {
            let x = p.place_node(l);
            [f.start(x), f.end(x)]
        };
        // core_rr's construction: the lexemes, sorted, and the searches.
        let mut toks: Vec<(u32, u32, i64)> = (0..places)
            .filter(|&l| {
                let x = p.place_node(l);
                l >= p.len() || f.children(x).is_empty() && f.end(x) > f.start(x) && !core_rr::is_comment(dialect.name(f, x))
            })
            .map(|l| {
                let [a, b] = span(l);
                (a, b, p.global(l))
            })
            .collect();
        toks.sort_unstable();
        let starts: Vec<u32> = toks.iter().map(|t| t.0).collect();
        let ends: Vec<u32> = toks.iter().map(|t| t.1).collect();
        let mut want: [BTreeMap<i64, i64>; 4] = Default::default();
        for l in 0..places {
            let ([a, b], id) = (span(l), p.global(l));
            let first = starts.partition_point(|&s| s < a);
            if first < toks.len() && toks[first].1 <= b {
                let last = ends.partition_point(|&e| e <= b) - 1;
                want[0].insert(id, toks[first].2);
                want[1].insert(id, toks[last].2);
            }
            let k = ends.partition_point(|&e| e <= a);
            if k > 0 && toks[k - 1].2 != id {
                want[2].insert(id, toks[k - 1].2);
            }
            let j = starts.partition_point(|&s| s < b);
            if j < toks.len() && toks[j].2 != id {
                want[3].insert(id, toks[j].2);
            }
        }
        // T's shape marks no token order: only core.rerail's reads it.
        let marked = p.ranks().count(Item::Lexeme) > 0;
        for (i, rel) in [TokRel::First, TokRel::Last, TokRel::Before, TokRel::After].into_iter().enumerate() {
            // The view's rows, and each place's point read.
            let rows: BTreeMap<i64, i64> = (0..p.token_rows(rel))
                .map(|r| {
                    let (l, _) = p.token_row(rel, r);
                    assert_eq!(p.token_row_of(rel, l), Some(r), "{at}: {rel:?}'s row of place {l}");
                    (p.global(l), p.token_of(rel, l))
                })
                .collect();
            if !marked {
                assert!(rows.is_empty(), "{at}");
                continue;
            }
            assert_eq!(rows, want[i], "{at}: {rel:?}");
            for l in 0..places {
                assert_eq!(p.token_of(rel, l), want[i].get(&p.global(l)).copied().unwrap_or(-1), "{at}: {rel:?} at place {l}");
            }
            tried += want[i].len();
        }
    }
    assert!(tried > 200, "{tried}");
}

/// Tape node `x`'s answers by the host's numbering reads (`Numbering::is`, …), as the probes lay them out: its bits,
/// ranks and selects (a node's id is its tape position, decision 0724 §1: no other numbering).
fn host_id_reads(h: &rerail_clif::ids::Numbering, x: u32) -> [u32; 6] {
    // SAFETY: the projection's live descriptor.
    unsafe { [u32::from(h.is(0, x)), h.rank(0, x), h.rank(1, x), h.select(0, x), h.select(1, x), u32::from(h.is(2, x))] }
}

/// A walk of a numbering's items from a tape node (`Numbering::nodes_at`) gives the selects of their ranks on: for
/// every tape node of every case and past them, every item, its first few steps; and from number `r`
/// (`nodes_from`), every number after it in order to the last, then `NONE`.
#[test]
fn a_numberings_walk_is_the_selects_of_its_ranks() {
    let mut tried = 0;
    for (at, p, n) in id_read_cases() {
        let r = p.ranks();
        let h = r.numbering();
        for item in 0..rerail_clif::ids::ITEMS {
            // SAFETY: the projection's live descriptor.
            unsafe {
                for x in 0..n + 70 {
                    let mut w = h.nodes_at(item, x);
                    let first = h.rank(item, x);
                    for step in 0..3 {
                        assert_eq!(w.next(), h.select(item, first + step), "{at}: item {item}, tape node {x}, step {step}");
                        tried += 1;
                    }
                }
                let count = (0..).take_while(|&l| h.select(item, l) != rerail_clif::ids::NONE).count() as u32;
                for from in [0, count / 2, count.saturating_sub(1), count] {
                    let mut w = h.nodes_from(item, from);
                    for l in from..count {
                        assert_eq!(w.next(), h.select(item, l), "{at}: item {item}, number {l}, walked from {from}");
                    }
                    assert_eq!(w.next(), rerail_clif::ids::NONE, "{at}: item {item}, past the last, walked from {from}");
                }
            }
        }
    }
    assert!(tried > 1000, "{tried}");
}

/// Decision 0536: the numbering's reads written directly in Rust (`Numbering::is`, …) answer what its reads in CLIF
/// answer, by the JIT: for every tape node, the kernels' probes (`the_kernels_id_reads_are_the_hosts`) and every
/// item's bit, rank and select. In every format, whole and narrowed.
#[test]
fn the_jits_id_reads_are_the_hosts() {
    let jit = rerail_clif::jit::Reads::new();
    type Two = extern "C" fn(*const u8, u32, u32) -> u32;
    // SAFETY: each read's signature: the descriptor, then its arguments.
    let two = |name: &str| -> Two { unsafe { std::mem::transmute(jit.function(name)) } };
    let (is, rank, select) = (two("num_is"), two("num_rank"), two("num_select"));
    let mut tried = 0;
    for (at, p, n) in id_read_cases() {
        let r = p.ranks();
        let (h, d) = (r.desc(), r.numbering());
        for x in 0..n {
            let jits = [is(h, 0, x), rank(h, 0, x), rank(h, 1, x), select(h, 0, x), select(h, 1, x), is(h, 2, x)];
            assert_eq!(host_id_reads(d, x), jits, "{at}: tape node {x}");
            // SAFETY: the projection's live descriptor.
            unsafe {
                for item in 0..4 {
                    assert_eq!((u32::from(d.is(item, x)), d.rank(item, x), d.select(item, x)), (is(h, item, x), rank(h, item, x), select(h, item, x)), "{at}: item {item}, tape node {x}");
                }
            }
        }
        tried += 1;
    }
    assert_eq!(tried, 4 * crate::code_rule_dsl::tape::formats::Format::ALL.len() * 3, "every case, format and shape");
}

/// Decision 0353 step 2: the numbering's reads as UKL (`<ukl/reads/ids.h>`, written once in CLIF), run on the device
/// over a projection's descriptor where it lies in its block, answer what the host's reads (written directly) answer: for
/// every tape node, its bit and ranks and the selects. In every format, whole and narrowed, a document of more nodes than a granule's slot holds. The
/// kernel is UKL, on the process's device (decision 0440 step C).
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[test]
fn the_kernels_id_reads_are_the_hosts() {
    use rerail_gpu::device::ComputeQueue;
    use rerail_gpu::kernels::{alloc, launch, read};
    let Some(shared) = rerail_gpu::shared::get() else { return };
    const WIDE: usize = 6;
    /// The probe's parameters: the descriptor's offset in its block, the nodes.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct IdsP {
        d: u64,
        n: u32,
        pad: u32,
    }
    rerail_gpu::pod_struct!(IdsP { d, n, pad });
    const KERNEL: &str = r#"
typedef struct IdsP { uint64_t d; uint32_t n; uint32_t pad; } IdsP;
UKL_REFLECT_STRUCT(IdsP, d, n, pad)
UKL_DEFINE_KERNEL(syntax_tests, ids_probe, ROBUFFER, uint8_t, b, "[block]", ARGS, IdsP, p, , RWBUFFER, uint32_t, out, "[n * 6]",
                  GID0, uint32_t, x, )
{
    if (x >= p.n) return;
    uint64_t d = p.d;
    UKL_GLOBAL uint32_t* o = out + x * 6u;
    o[0] = clif_num_is(b, d, 0u, x);
    o[1] = clif_num_rank(b, d, 0u, x);
    o[2] = clif_num_rank(b, d, 1u, x);
    o[3] = clif_num_select(b, d, 0u, x);
    o[4] = clif_num_select(b, d, 1u, x);
    o[5] = clif_num_is(b, d, 2u, x);
}
"#;
    let source = format!("#include <ukl/backend.h>\n#include <ukl/reads/ids.h>\n{KERNEL}");
    let program = rerail_gpu::kernels::program("ids_probe.uglykl", Box::leak(source.into_boxed_str())).unwrap_or_else(|e| panic!("the id reads compile: {e}"));
    let probe = program.function("ids_probe").unwrap();
    let mut tried = 0;
    for (at, p, n) in id_read_cases() {
        let r = p.ranks();
        let block = r.block();
        let d = block.offset_of(r.desc()) as u64;
        let out = alloc::<u32>(n as usize * WIDE).unwrap();
        let mut q = ComputeQueue::new(&shared.queue);
        launch(&q, probe)
            // The projection's block, read where it lies.
            .buffer("b", &block.device_buffer(&shared.device).unwrap())
            .value("p", &IdsP { d, n, pad: 0 })
            .buffer("out", &out)
            .run(&[(u64::from(n) * 16).div_ceil(64)], &[64])
            .unwrap_or_else(|e| panic!("{e}"));
        q.flush().await_().unwrap();
        let got: Vec<u32> = read(&out, n as usize * WIDE);
        for x in 0..n {
            let want = host_id_reads(r.numbering(), x);
            assert_eq!(&got[x as usize * WIDE..][..WIDE], &want, "{at}: tape node {x}");
        }
        tried += 1;
    }
    assert_eq!(tried, 4 * crate::code_rule_dsl::tape::formats::Format::ALL.len() * 3, "every case, format and shape");
}

/// An embedder's guest is placed by its segments (`PLACED_SEGMENTS`, `ViewDoc::segments`) in the Rust reads as
/// `Placement::host` places it: `SegmentMap::file_ranges(s..e).primary()`, for every span of the program. The views'
/// parity test reads files alone, so a placement it never reads went unread: the Rust reads clamped an embedder's
/// spans as a copied stretch's, into an empty `within`, and a warm edit's guest read its file's first line.
#[test]
fn the_rust_reads_place_an_embedders_spans_as_its_segments_do() {
    use crate::code_rule_dsl::embed::segments::SegmentMap;
    use rerail_tape_format::view_reads::{Doc, Tape};
    let mut map = SegmentMap::new();
    // Copied, written over another anchor, an empty one, copied again, and a written one inside the first's anchor.
    map.push(0, 10, 100..110, true, false);
    map.push(10, 13, 200..205, false, false);
    map.push(13, 13, 300..300, false, false);
    map.push(13, 30, 120..137, true, false);
    map.push(30, 34, 104..106, false, false);
    map.index();
    let words: Vec<[u32; 5]> = map.words().collect();
    let mut entry = Box::new(rerail_clif::view_reads::ViewDoc { placement: rerail_clif::view_reads::PLACED_SEGMENTS, ..Default::default() });
    // SAFETY: the run points at `words`, which outlive every read of the entry below.
    unsafe { rerail_clif::ids::Run::set(&raw mut entry.segments, words.as_ptr(), words.len()) };
    // No tape: the entry's spans are its segments'. A view of format 16 (a view's format is always stated).
    let view = rerail_clif::view::TapeView { format: rerail_clif::view::F16_FORMAT, ..Default::default() };
    let doc = Doc::new(&entry, Tape::new(&[], &view, std::ptr::null()), &[], &[], (rerail_tape_format::codes_dir::kinds(entry.tag as u8), rerail_tape_format::codes_dir::fields(entry.tag as u8)));
    for s in 0..=36u32 {
        for e in s..=36u32 {
            let want = map.file_ranges(s as usize..e as usize).primary();
            assert_eq!(doc.placed((s, e)), (want.start as u32, want.end as u32), "program bytes {s}..{e}");
        }
    }
}

/// Decision 0353 step 4c: the `node`, `child`, `field`, `core_node` and `line` views' rows read through the views' reads (written once in CLIF), by the JIT on
/// the host and as MSL on the device, over the document's entry, its numbering where it lies in its block and its
/// tape where it is read in place, are the host's rows (`Viewed::value_of`): every numbered node's document, id, kind,
/// start and end; each child's parent, id and place; each fielded node's parent, field and id; each node's tape node;
/// each node's line, by its lines where they lie (step 4d). In every format, whole and narrowed.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[test]
fn the_view_reads_are_the_hosts_rows() {
    use crate::code_rule_dsl::lines::LineTable;
    use crate::code_rule_dsl::tape::{Grammar, TapeImage, formats::Format};
    use ranks::Item;
    use rerail_clif::view::TapeView;
    use rerail_gpu::device::ComputeQueue;
    use rerail_gpu::kernels::{alloc, buffer_of, launch, read};
    const WIDE: usize = 16;
    /// The probe's parameters: the entry's offset in its block, the tape's, the 16z cache's, the lines' and the codes'
    /// directory's device addresses, the projection's nodes and fields.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct ViewP {
        d: u64,
        n: u32,
        nf: u32,
    }
    rerail_gpu::pod_struct!(ViewP { d, n, nf });
    const KERNEL: &str = r#"
// The tape, its 16z cache, the lines and the codes' directory are buffers it binds (decision 0749: no address in
// its parameters).
typedef struct ViewP { uint64_t d; uint32_t n; uint32_t nf; } ViewP;
UKL_REFLECT_STRUCT(ViewP, d, n, nf)
UKL_DEFINE_KERNEL(syntax_tests, view_probe, ROBUFFER, uint8_t, b, "[block]", ARGS, ViewP, p, , ROBUFFER, uint32_t, tv, "[35]",
                  ROBUFFER, uint8_t, tt, "[tape]", RWBUFFER, uint8_t, zc, "[cache]", ROBUFFER, uint8_t, ll, "[lines]",
                  ROBUFFER, uint8_t, cd, "[codes]", RWBUFFER, int64_t, out, "[n * 16]", GID0, uint32_t, g, )
{
    // A thread a (local, slot): each read is called once with its column a value, so the compiler makes one copy of
    // each (a column a constant, unrolled, had it make sixteen, each with 16z's decoder: minutes of compile on an M3).
    uint32_t l = g / 16u, k = g % 16u;
    if (l >= p.n) return;
    uint64_t d = p.d;
    uint32_t n = p.n, nf = p.nf;
    // The whole view, its 34 words (`TapeView`, `cells` its last): a shorter copy read `cells` past its end.
    uint32_t v[35];
    for (uint32_t q = 0u; q < 34u; q++) v[q] = tv[q];
    int64_t r = 0;
    // The lines by their buffer's base and their offset in it (none: a buffer of their own).
    if (k < 5u) r = (int64_t)clif_view_node(b, d, tt, v, zc, ll, 0u, cd, l, k);
    else if (k < 8u) r = l + 1u < n ? (int64_t)clif_view_child(b, d, tt, v, zc, ll, 0u, cd, l, k - 5u) : 0;
    else if (k < 11u) r = l < nf ? (int64_t)clif_view_field(b, d, tt, v, zc, ll, 0u, cd, l, k - 8u) : 0;
    else if (k < 14u) r = (int64_t)clif_view_core(b, d, tt, v, zc, ll, 0u, cd, l, k - 11u);
    else r = (int64_t)clif_view_line(b, d, tt, v, zc, ll, 0u, cd, l, k - 14u);
    out[l * 16u + k] = r;
}
"#;
    // The kernel copies the view's words whole: as many as `TapeView` has.
    assert_eq!(std::mem::size_of::<TapeView>(), 34 * 4, "the probe kernel's copy of the view is its words");
    let jit = rerail_clif::jit::Reads::new();
    // SAFETY: `view_node`'s signature: the entry, the tape's base, its view, its 16z cache, the lines' base, the codes'
    // directory, a local, a column.
    let read_of = |name: &str| -> extern "C" fn(*const u8, *const u8, *const TapeView, *const u8, *const u8, *const u8, u32, u32) -> i64 { unsafe { std::mem::transmute(jit.function(name)) } };
    // The codes' directory, the binary's (decision 0697).
    let cd = rerail_tape_format::codes_dir::bytes().as_ptr();
    let (node, child, field, core_node, line) = (read_of("view_node"), read_of("view_child"), read_of("view_field"), read_of("view_core"), read_of("view_line"));
    let view_op = read_of("view_op");
    // The atoms the entries' names are interned in (`ViewDoc::names`, the `op` view's), as a batch reading `op` has.
    let store = ContentStore::open(&temp("view-reads-op")).unwrap();
    let atoms = store.atoms_handle();
    // The process's device.
    let probe = rerail_gpu::shared::get().map(|shared| {
        let source = format!("#include <ukl/backend.h>\n#include <ukl/reads/view.h>\n{KERNEL}");
        let program = rerail_gpu::kernels::program("view_probe.uglykl", Box::leak(source.into_boxed_str())).unwrap_or_else(|e| panic!("the view reads compile: {e}"));
        (shared, program.function("view_probe").unwrap())
    });
    // The codes' directory where it lies in the binary, wrapped in place once and held as long as the device (decision
    // 0697, `Shared::wrap_static`): a wrap released after a shape's probe left its pages unreadable to the next
    // shape's reads on Metal.
    let cb = probe.as_ref().map(|(shared, _)| shared.wrap_static(rerail_tape_format::codes_dir::bytes()).unwrap());
    let cases: &[(&str, &str)] = &[
        ("python", "import os\nX = 1\n@dec\ndef f(a, b=2):\n    '''doc'''\n    return [x for x in a if x]\n\nclass C(B):\n    def m(self):\n        def inner():\n            pass\n        return inner\n"),
        ("typescript", "import { a } from 'b';\nexport const App = () => 1;\nclass K { x = 1; m(): number { return this.x; } }\nfunction g(n: number) { if (n) { return n; } }\n"),
        // Lines a CRLF, a lone CR and none end, and one U+2028 ends (ESLint's terminators): each line's text read.
        ("python", "x = f(1) + 2\r\n\r\ny = 'é'\rz = [y]"),
        ("typescript", "let a = g(1); // c\u{2028}let b = a + 2;\r\nimport { a } from 'b';\nexport const App = () => 1;\nclass K { x = 1; m(): number { return this.x; } }\nfunction g(n: number) { if (n) { return n; } }\n"),
    ];
    let anchors: BTreeSet<String> = ["call", "call_expression", "function_definition", "method_definition", "class_declaration"].iter().map(|s| (*s).to_owned()).collect();
    let mut tried = 0;
    for &(label, source) in cases {
        let lang = dialect_by_label(label).unwrap();
        let grammar = Grammar::new(lang).unwrap();
        let source = Arc::new(crate::code_rule_dsl::tape::Text::from(source));
        for format in Format::ALL {
            let image = crate::code_rule_dsl::tape::formats::as_run(format, || TapeImage::parse(&grammar, &source, &|| false).unwrap().unwrap().primary);
            let lines = Arc::new(LineTable::new(&source, crate::code_rule_dsl::lines::terminators(lang)));
            // The lines' index and a word of room past it, as the device reads them: the test's buffer of them.
            let words: Vector<u8> = lines.index().iter().copied().chain([0u8; 8]).collect();
            let facts = Arc::new(core::from_image(Arc::clone(&source), &grammar, image, lines).unwrap());
            let dialect = Dialect::new(core::facts_tag(&facts)).unwrap();
            let (tape, view) = facts.tape.as_ref().unwrap().in_place().unwrap();
            // A 16z tape's reads decode its blocks into a cache made for it (0353 step 4b).
            let cache = facts.own_cache();
            let view = cache.as_ref().map_or(view, |c| c.view_for(&view));
            let v = &raw const view;
            // The 16z cache where it lies (`ZCache::at`), which every read takes apart from the view, as the batch's
            // reads take theirs (`made::reads`); none for format 16.
            let zc = cache.as_ref().map_or(std::ptr::null(), |c| c.at().cast_const());
            for (shape, narrowed) in [(Shape::Core, false), (Shape::T, false), (Shape::Core, true)] {
                let p = if narrowed { Projected::anchored(7, Arc::clone(&facts), Some(&dialect), shape, &anchors) } else { Projected::new(7, Arc::clone(&facts), Some(&dialect), shape, false, None) };
                let at = format!("{label} {} {shape:?}{}", format.name(), if narrowed { " narrowed" } else { "" });
                let block = p.ranks().block();
                let entry = view_docs::ViewEntry::new(block, &p, Some(&dialect), Some(&*atoms));
                let n = p.len();
                let nf = p.ranks().count(Item::Field);
                let parent = |l: u32| match p.parent(l as usize) {
                    NONE => -1,
                    q => p.global(q),
                };
                // Each local's rows: its `node` row, then `child` row `l` (of local `l + 1`), `field` row `l`, `core_node` row.
                let want: Vector<i64> = (0..n)
                    .flat_map(|l| {
                        let x = p.ranks().select(Item::Node, l).unwrap();
                        let c = l + 1;
                        let child = if c < n { [parent(c), p.global(c), i64::from(p.idx(c as usize))] } else { [0; 3] };
                        let field = if l < nf {
                            let fx = p.ranks().select(Item::Field, l).unwrap();
                            let fl = p.ranks().rank(Item::Node, fx);
                            [parent(fl), i64::from(field_atom(p.tag(), p.f().field(fx))), p.global(fl)]
                        } else {
                            [0; 3]
                        };
                        let mut row = vec![i64::from(p.key()), p.global(l), i64::from(dialect.kind_of_atom(p.f().kind(x))), i64::from(p.f().start(x)), i64::from(p.f().end(x))];
                        row.extend(child);
                        row.extend(field);
                        row.extend([i64::from(p.key()), i64::from(x), p.global(l)]);
                        row.extend([p.global(l), i64::from(p.f().start_line(x))]);
                        row
                    })
                    .collect();
                let e = entry.desc();
                let t = tape.as_ptr();
                let ll = words.as_ptr();
                let jitted: Vector<i64> = (0..n)
                    .flat_map(|l| {
                        let mut row: Vector<i64> = (0..5).map(|c| node(e, t, v, zc, ll, cd, l, c)).collect();
                        row.extend((0..3).map(|c| if l + 1 < n { child(e, t, v, zc, ll, cd, l, c) } else { 0 }));
                        row.extend((0..3).map(|c| if l < nf { field(e, t, v, zc, ll, cd, l, c) } else { 0 }));
                        row.extend((0..3).map(|c| core_node(e, t, v, zc, ll, cd, l, c)));
                        row.extend((0..2).map(|c| line(e, t, v, zc, ll, cd, l, c)));
                        row
                    })
                    .collect();
                assert_eq!(jitted, want, "{at}: the JIT's rows");
                // The Rust reads (`rerail_tape_format::view_reads`, written directly), over the same entry, tape and
                // lines; a 16z tape's blocks through the reader's cache, the one the JIT's reads above share.
                {
                    use rerail_tape_format::view_reads::{Doc, Tape};
                    // SAFETY: the reader's view, the tape's bytes, the entry in its block, which the projection holds.
                    let rv = unsafe { &*v };
                    let entry = unsafe { &*e.cast::<rerail_clif::view_reads::ViewDoc>() };
                    let doc = Doc::new(entry, Tape::new(tape, rv, zc), &words, source.as_bytes(), (rerail_tape_format::codes_dir::kinds(entry.tag as u8), rerail_tape_format::codes_dir::fields(entry.tag as u8)));
                    let rust: Vec<i64> = (0..n)
                        .flat_map(|l| {
                            let mut row: Vec<i64> = (0..5).map(|c| doc.node(l, c)).collect();
                            row.extend((0..3).map(|c| if l + 1 < n { doc.child(l, c) } else { 0 }));
                            row.extend((0..3).map(|c| if l < nf { doc.field(l, c) } else { 0 }));
                            row.extend((0..3).map(|c| doc.core(l, c)));
                            row.extend((0..2).map(|c| doc.line(l, c)));
                            row
                        })
                        .collect();
                    assert_eq!(rust, want, "{at}: the Rust reads' rows");
                    // Where the batch's cells are based (decision 0724 §9, `TapeView::cells`): a node's id is its
                    // document's base and its low bits (its tape position), the JIT's and the Rust reads' alike.
                    {
                        let mut based = *rv;
                        based.cells = 1001;
                        let bv = &raw const based;
                        let bdoc = Doc::new(entry, Tape::new(tape, &based, zc), &words, source.as_bytes(), (rerail_tape_format::codes_dir::kinds(entry.tag as u8), rerail_tape_format::codes_dir::fields(entry.tag as u8)));
                        for l in 0..n {
                            let cell = 1000 + (p.global(l) & 0xffff_ffff);
                            assert_eq!((node(e, t, bv, zc, ll, cd, l, 1), bdoc.node(l, 1)), (cell, cell), "{at}: node {l}'s based cell");
                            assert_eq!(bdoc.loc_id(l), cell, "{at}: node {l}'s based Loc cell");
                        }
                    }
                    // A parent's first child, a child's next, a node by its id's low bits: the JIT's.
                    // SAFETY: each read's signature: the entry, the tape's base, its view, its 16z cache, the lines'
                    // base, the codes' directory, its argument.
                    let probe_of = |name: &str| -> extern "C" fn(*const u8, *const u8, *const TapeView, *const u8, *const u8, *const u8, u32) -> u32 { unsafe { std::mem::transmute(jit.function(name)) } };
                    let (first, next, number) = (probe_of("view_child_first"), probe_of("view_child_next"), probe_of("view_number"));
                    // SAFETY: `view_text_span`'s signature, as the probes' but an i64.
                    let text_span: extern "C" fn(*const u8, *const u8, *const TapeView, *const u8, *const u8, *const u8, u32) -> i64 = unsafe { std::mem::transmute(jit.function("view_text_span")) };
                    for l in 0..n {
                        // A node's text read where its source lies (decision 0287 §2): the JIT's range and the Rust
                        // read's text, the projection's.
                        let x = p.ranks().select(Item::Node, l).unwrap();
                        assert_eq!(text_span(e, t, v, zc, ll, cd, l) as u64, doc.text_span(l), "{at}: node {l}'s text span, the JIT's");
                        assert_eq!(doc.text(l), Some(p.f().text(x)), "{at}: node {l}'s text");
                        assert_eq!(doc.child_first(l), first(e, t, v, zc, ll, cd, l), "{at}: node {l}'s first child");
                        if l + 1 < n {
                            assert_eq!(doc.child_next(l), next(e, t, v, zc, ll, cd, l), "{at}: child row {l}'s next");
                        }
                        let low = (p.global(l) & 0xffff_ffff) as u32;
                        assert_eq!(doc.number(low), number(e, t, v, zc, ll, cd, low), "{at}: node {l} by its id");
                        assert_eq!(doc.number(low), l, "{at}: node {l} by its id");
                        // The views no CLIF reads: the host's rows.
                        assert_eq!(doc.size(l), p.size(l as usize), "{at}: node {l}'s size");
                        assert_eq!(doc.depth(l), p.depth(l as usize), "{at}: node {l}'s depth");
                        assert_eq!(doc.order_row(l, 1), i64::from(p.key()) << 32 | i64::from(p.order(l)), "{at}: node {l}'s order");
                    }
                    // A line's text read where its source lies (decision 0353 row 7): the JIT's range and terminator
                    // length, the Rust read's, and its text `LineTable::text_of`'s (the whole source at 0); a guest's
                    // lines are its host's, read on the host.
                    let line_span: extern "C" fn(*const u8, *const u8, *const TapeView, *const u8, *const u8, *const u8, u32) -> i64 = unsafe { std::mem::transmute(jit.function("view_line_span")) };
                    // SAFETY: `lines_terminator_length`'s signature: the source's base, the terminator's last byte.
                    let terminator: extern "C" fn(*const u8, u32) -> u32 = unsafe { std::mem::transmute(jit.function("lines_terminator_length")) };
                    // SAFETY: `view_line_terminated`'s signature, as the probes'.
                    let terminated = probe_of("view_line_terminated");
                    let facts = p.f();
                    let lines = &facts.lines;
                    let own = facts.source.as_str();
                    let line_low = |l: u32| rerail_clif::ids::LINE_SLOT << rerail_clif::ids::INDEX_BITS | l;
                    // Another id is no line's: a node's.
                    assert_eq!(doc.line_span(p.global(0) as u32), rerail_clif::view_reads::NO_SPAN, "{at}: a node is no line");
                    for l in 0..=lines.count() as u32 + 1 {
                        let low = line_low(l);
                        assert_eq!(line_span(e, t, v, zc, ll, cd, low) as u64, doc.line_span(low), "{at}: line {l}'s span, the JIT's");
                        assert_eq!(terminated(e, t, v, zc, ll, cd, low) != 0, doc.line_terminated(low), "{at}: line {l} terminated, the JIT's");
                        if doc.line_span(low) == rerail_clif::view_reads::NO_SPAN {
                            assert!(doc.entry.own_text == 0 || l > lines.count() as u32, "{at}: line {l} read");
                            continue;
                        }
                        let want = if l == 0 { own } else { let [a, b] = lines.text_of(l as usize, own.as_bytes()); &own[a as usize..b as usize] };
                        assert_eq!(doc.line_text(low), Some(want), "{at}: line {l}'s text");
                        let stop = doc.line_span(low) as u32;
                        if doc.line_terminated(low) {
                            let length = rerail_tape_format::newlines::length_ending_at(own.as_bytes(), stop as usize - 1) as u32;
                            assert_eq!(terminator(own.as_ptr(), stop - 1), length, "{at}: line {l}'s terminator, the JIT's");
                        }
                    }
                    for i in 0..p.after_siblings() {
                        let (l, _) = doc.after_sibling(i);
                        assert_eq!(doc.sibling(i, 0), p.prev_sibling(l).map_or(-1, |a| p.global(a)), "{at}: sibling row {i}'s before");
                        assert_eq!(doc.sibling(i, 1), p.global(l), "{at}: sibling row {i}'s node");
                    }
                    // `op`'s rows (`Item::Op`, decision 0353 row 7): each numbered node's anonymous children, its id and
                    // their kinds' names' atoms; the Rust read, the JIT's and the projection's alike.
                    let ops = p.ranks().count(Item::Op);
                    assert!(shape != Shape::Core || narrowed || ops > 0, "{at}: a document with operators has op rows");
                    for i in 0..ops {
                        let x = p.ranks().select(Item::Op, i).unwrap();
                        assert_eq!(doc.op_child(i), x, "{at}: op row {i}'s child");
                        let node = p.global(p.f().parent(x).map_or(0, |q| p.local_of_node(q)));
                        let name = i64::from(atoms.intern(dialect.name(p.f(), x)).unwrap());
                        assert_eq!([doc.op(i, 0), doc.op(i, 1)], [node, name], "{at}: op row {i}");
                        assert_eq!([view_op(e, t, v, zc, ll, cd, i, 0), view_op(e, t, v, zc, ll, cd, i, 1)], [node, name], "{at}: op row {i}, the JIT's");
                    }
                }
                if let (Some((shared, probe)), Some(cb)) = (probe, cb.as_ref()) {
                    let d = block.offset_of(entry.desc()) as u64;
                    // The tape where the device reads it: a test's buffer of its bytes, a word of room past them.
                    let mut bytes = tape.to_vec();
                    bytes.resize(tape.len() + 16, 0);
                    let tt = buffer_of(&bytes).unwrap();
                    let out = alloc::<i64>(n.max(1) as usize * WIDE).unwrap();
                    // Its lines where the device reads them: a test's buffer of their index.
                    let lb = buffer_of(&words).unwrap();
                    // A 16z tape's blocks through a cache every thread shares (0353 step 4b): one of a block a
                    // generation, which turns all the time and may find no room (a failure counted: the device
                    // refuses the batch), and one with room.
                    for room in [1u32, 4, 64] {
                    let mut view = view;
                    let spec = rerail_clif::view::cache::Spec::new(3, room, view.columns[3] as usize);
                    let cache = alloc::<u8>(spec.bytes()).unwrap();
                    if view.format == rerail_clif::view::F16Z_FORMAT {
                        // SAFETY: the buffer's bytes, shared with the host, not yet read by the device.
                        spec.init(unsafe { std::slice::from_raw_parts_mut(cache.contents().cast::<u8>(), spec.bytes()) }).unwrap();
                        (view.columns[3], view.columns[4]) = (spec.entry_bytes() as u32, 1);
                    }
                    // SAFETY: a `TapeView` is u32s alone, `#[repr(C)]`.
                    let view_words = unsafe { std::slice::from_raw_parts((&raw const view).cast::<u32>(), std::mem::size_of::<TapeView>() / 4) };
                    let tv = buffer_of(view_words).unwrap();
                    let mut q = ComputeQueue::new(&shared.queue);
                    launch(&q, probe)
                        .buffer("b", &block.device_buffer(&shared.device).unwrap())
                        .value("p", &ViewP { d, n, nf })
                        .buffer("tv", &tv)
                        .buffer("tt", &tt)
                        .buffer("zc", &cache)
                        .buffer("ll", &lb)
                        .buffer("cd", cb)
                        .buffer("out", &out)
                        .run(&[(u64::from(n) * 16).div_ceil(64)], &[64])
                        .unwrap_or_else(|e| panic!("{e}"));
                    q.flush().await_().unwrap();
                    let got: Vec<i64> = read(&out, want.len());
                    // SAFETY: the cache's header, its command completed.
                    let word = |at: i32| unsafe { *cache.contents().cast::<u8>().add(at as usize).cast::<u32>() };
                    if view.format == rerail_clif::view::F16Z_FORMAT {
                        // SAFETY: the cache's header, its command completed.
                        let counts = unsafe { rerail_clif::view::cache::Counts::read(cache.contents().cast::<u8>()) };
                        eprintln!("{at}, {room} a generation: the device's cache: {counts:?}, hit ratio {:.3}", counts.hit_ratio());
                    }
                    // Only a 16z tape's cache is set up (`spec.init`): a 16 tape's is a buffer no read touches, its
                    // bytes whatever the allocation held (zeroed on Metal, not on every device).
                    let failed = if view.format == rerail_clif::view::F16Z_FORMAT { word(rerail_clif::view::cache::FAILED) } else { 0 };
                    assert!(room == 1 || failed == 0, "{at}: the device's cache with room failed {failed} times");
                    if failed == 0 {
                        assert_eq!(got, want, "{at}, {room} a generation: the device's rows");
                    }
                    }
                }
                tried += 1;
            }
        }
    }
    assert_eq!(tried, cases.len() * Format::ALL.len() * 3, "every case, format and shape");
}

/// Decision 0494, R1 and R3: a batch read whole makes one group, whose relations hold the rows the eager batch's do;
/// one whose documents a probe of each made holds the same rows once scanned, over several groups.
#[test]
fn a_batch_made_by_group_holds_the_eager_batchs_rows() {
    let store = ContentStore::open(&temp("by-group")).unwrap();
    let docs = || -> Vec<Document> {
        (1..=4).map(|k| document(k, &format!("m{k}.py"), "python", &format!("def f{k}(x):\n    # c{k}\n    return g(x, {k}) + \"s{k}\"\n"))).collect()
    };
    let reads = ["node", "text", "comment", "op", "str", "name", "src_line", "line_count", "child", "line", "col", "visit_index", "ast_depth", "pkg", "path_part", "file_name"];
    let projection = Projection { shape: Shape::Core, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    // Each batch's rows located: a node's cell follows its batch's making order (decision 0724 §9), which the
    // probes change.
    let rows = |b: &Arc<Batch>, name: &str, s: &dyn Source| -> Vec<Vector<i64>> {
        use crate::code_rule_dsl::facts::vtab::Cells;
        let nodes = node_columns(b, name);
        let mut rows: Vec<Vector<i64>> = (0..s.len()).map(|r| (0..s.columns().len()).map(|c| if nodes.contains(&c) { b.located(s.value(r, c)) } else { s.value(r, c) }).collect()).collect();
        rows.sort();
        rows
    };
    let (built, eager, _, _) = Batch::build(&store, docs(), &projection, &[], &[], false).unwrap();
    let eager: HashMap<&str, Vec<Vector<i64>>> = eager.iter().map(|(n, r)| (*n, rows(&built, n, r))).collect();
    // Read whole from the first read: one group.
    let whole = Batch::new(&store, docs(), &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    for (name, _, s) in made_sources(&whole) {
        assert_eq!(rows(&whole, name, &*s), eager[name], "{name}, read whole");
    }
    assert_eq!(whole.groups(), 1, "a batch read whole makes one group");
    // A probe of each document's key, then a scan: three groups.
    let probed = Batch::new(&store, docs(), &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let sources = made_sources(&probed);
    let pkg = Arc::clone(&sources.iter().find(|(n, _, _)| *n == "pkg").unwrap().2);
    for k in [3, 1] {
        let found = pkg.lookup(0, &[k]).unwrap();
        assert_eq!(found.iter().map(|&r| pkg.value(r, 0)).collect::<Vec<_>>(), vec![k], "document {k}'s row");
    }
    assert_eq!(probed.groups(), 2, "each probe made its document's group");
    for (name, _, s) in &sources {
        assert_eq!(rows(&probed, name, &**s), eager[name], "{name}, made by probes then a scan");
    }
    assert_eq!(probed.groups(), 3, "the scan made the rest as one group");
}

/// A made relation's membership test (`Source::test_at` by the column that names its row's document, `text(n, s)`)
/// is what the eager batch's rows say: every row's own values held, a value no row of that key has not, through one
/// cursor in row order, each document's group made by the probe that first needs it; another column has no test.
#[test]
fn a_made_relations_membership_test_is_its_rows() {
    use crate::code_rule_dsl::facts::vtab::ProbeCursor;
    let store = ContentStore::open(&temp("made-test-at")).unwrap();
    let docs = || -> Vec<Document> {
        (1..=4).map(|k| document(k, &format!("m{k}.py"), "python", &format!("def f{k}(x):\n    # c{k}\n    return g(x, {k}) + \"s{k}\"\n"))).collect()
    };
    let reads = ["node", "text", "comment", "op", "str", "name", "child", "doc"];
    let projection = Projection { shape: Shape::Core, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let (_, eager, _, _) = Batch::build(&store, docs(), &projection, &[], &[], false).unwrap();
    let probed = Batch::new(&store, docs(), &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let mut tried = 0;
    for (name, _, s) in made_sources(&probed) {
        let Some((_, e)) = eager.iter().find(|(n, _)| *n == name) else { continue };
        let width = e.columns().len();
        if e.len() == 0 || width < 2 {
            continue;
        }
        let mut cursor = ProbeCursor::default();
        if s.test_at(0, e.value(0, 0), &[1], &[e.value(0, 1)], &mut cursor).is_none() {
            assert!(s.test_at(1, e.value(0, 1), &[0], &[e.value(0, 0)], &mut cursor).is_none(), "{name}: no test by another column");
            continue;
        }
        let mut cursor = ProbeCursor::default();
        for r in 0..e.len() {
            let key = e.value(r, 0);
            let others: Vec<usize> = (1..width).collect();
            let want: Vec<i64> = others.iter().map(|&c| e.value(r, c)).collect();
            assert_eq!(s.test_at(0, key, &others, &want, &mut cursor), Some(true), "{name} row {r}");
            let held = |w: i64| (0..e.len()).any(|q| e.value(q, 0) == key && e.value(q, 1) == w);
            let absent = (e.value(r, 1) + 1..).find(|&w| !held(w)).unwrap();
            assert_eq!(s.test_at(0, key, &[1], &[absent], &mut cursor), Some(false), "{name} row {r}: {absent}");
        }
        tried += 1;
    }
    assert!(tried >= 3, "made relations with a membership test: {tried}");
}

/// Decision 0353: core.rerail's places are the `Loc` view's (`places::Places`), and their statistics, counted in a
/// block, are what their rows measure. A line, which a span relation reads (`src_line`), is placed by its own reads
/// (`line_number`, decision 0724 step 3): its id is its number in its document, no row of the node places.
#[test]
fn places_are_the_view_and_the_spans_rows_measured_in_a_block() {
    let store = ContentStore::open(&temp("places")).unwrap();
    let docs: Vec<Document> = (1..=3).map(|k| document(k, &format!("m{k}.py"), "python", &format!("def f{k}(x):\n    # c{k}\n    return g(x,\n      {k})\n"))).collect();
    let reads = ["node", "line", "end_line", "col", "docof", "src_line", "source", "comment", "doc", "line_number"];
    let projection = Projection { shape: Shape::Core, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let sources = shaped(&store, docs, &projection).unwrap();
    let of = |name: &str| Arc::clone(&sources.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("{name} bound")).1);
    let node = of("node");
    let src_line = of("src_line");
    for name in ["line", "end_line", "col", "docof"] {
        let s = of(name);
        assert!(s.as_any().is_some_and(|a| a.downcast_ref::<places::Places>().is_some()), "{name}: the view and the spans' rows");
        // Every node has a place.
        let ids: BTreeSet<i64> = (0..s.len()).map(|r| s.value(r, 0)).collect();
        assert!((0..node.len()).all(|r| ids.contains(&node.value(r, 1))), "{name}: every node's place");
        let got = s.statistics().expect("counted in a block");
        assert_eq!(got, measured(&*s), "{name}: its statistics, as its rows measure");
    }
    let number = of("line_number");
    let at = |sp: i64| (0..number.len()).find(|&r| number.value(r, 0) == sp).map(|r| number.value(r, 1));
    // `src_line(d, l, sp)`: line `sp` is line `l`, by its own read.
    for r in 0..src_line.len() {
        assert_eq!(at(src_line.value(r, 2)), Some(src_line.value(r, 1)), "a line's number");
    }
}

/// A place relation's keyed walk (`Places::for_rows_keyed`: the cross part's count of `docof` at the exports' nodes,
/// decision 0458) gives the rows a per-row read finds, and at nodes makes no group of its batch. It made the whole
/// batch before (ab200). A line read (`src_line`) adds no key: a line is placed by its own reads (decision 0724 step 3).
#[test]
fn a_places_keyed_walk_at_nodes_makes_no_span_row() {
    let store = ContentStore::open(&temp("places-keyed")).unwrap();
    let docs = || -> Vec<Document> { (1..=3).map(|k| document(k, &format!("m{k}.py"), "python", &format!("def f{k}(x):\n    # c{k}\n    return g(x,\n      {k})\n"))).collect() };
    let reads = ["node", "line", "docof", "src_line", "source", "comment", "doc"];
    let projection = Projection { shape: Shape::Core, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let walk = |s: &Arc<dyn Source>, keys: &rustc_hash::FxHashSet<i64>| {
        let mut got: Vec<(usize, Vec<i64>)> = Vec::new();
        let walked = s.for_rows_keyed(0, keys, &[0, 1], &mut |r, row| {
            got.push((r, row.to_vec()));
            true
        });
        got.sort();
        walked.then_some(got)
    };
    // Node keys: the rows a per-row read finds.
    let sources = shaped(&store, docs(), &projection).unwrap();
    let of = |name: &str| Arc::clone(&sources.iter().find(|(n, _)| *n == name).unwrap().1);
    let node = of("node");
    for name in ["line", "docof"] {
        let s = of(name);
        let keys: rustc_hash::FxHashSet<i64> = (0..node.len()).step_by(2).map(|r| node.value(r, 1)).collect();
        let per_row: Vec<(usize, Vec<i64>)> = (0..s.len()).filter(|&r| keys.contains(&s.value(r, 0))).map(|r| (r, vec![s.value(r, 0), s.value(r, 1)])).collect();
        let places = s.as_any().is_some_and(|a| a.downcast_ref::<places::Places>().is_some());
        assert_eq!(walk(&s, &keys), Some(per_row), "{name} (places: {places}): the keyed walk at nodes");
    }
    // Node keys alone: no group of the batch made.
    let batch = Batch::new(&store, docs(), &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let mut made: Vec<(&'static str, Arc<dyn Source>)> = made_sources(&batch).into_iter().filter_map(|(_, name, source)| Some((name?, source))).collect();
    made.extend(views(&batch));
    places::join(&mut made, &batch);
    let docof = Arc::clone(&made.iter().find(|(n, _)| *n == "docof").unwrap().1);
    let ids: rustc_hash::FxHashSet<i64> = (0..3).flat_map(|d| (0..4).map(move |i| ((d + 1) << 32) | i)).filter(|&k| !granules::is_extra(k as u32)).collect();
    let places = docof.as_any().is_some_and(|a| a.downcast_ref::<places::Places>().is_some());
    assert!(walk(&docof, &ids).is_some(), "the made docof (places: {places}) walked by key");
    assert_eq!(batch.groups(), 0, "a walk at nodes made no span row");
}

/// Decision 0494: a place relation measured before its spans' rows are made counts the view on the tape and the spans
/// on a sample of their documents (`view_and_sampled`): its statistics are had with no whole read, its rows' count as
/// its rows give it, once made.
#[test]
fn places_are_measured_before_their_spans_are_made() {
    let store = ContentStore::open(&temp("places-sampled")).unwrap();
    let docs: Vec<Document> = (1..=40).map(|k| document(k, &format!("m{k}.py"), "python", &format!("def f{k}(x):\n    # c{k}\n    return g(x,\n      {k})\n"))).collect();
    let reads = ["node", "line", "col", "src_line", "source", "comment"];
    let projection = Projection { shape: Shape::Core, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let sources = shaped(&store, docs, &projection).unwrap();
    let of = |name: &str| Arc::clone(&sources.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("{name} bound")).1);
    // Before any is measured: a measure of one reads its rows, which makes the batch's rows of every relation.
    for name in ["line", "col"] {
        assert!(of(name).statistics().is_none(), "{name}: a sample is an estimate, not the relation's statistics");
    }
    for name in ["line", "col"] {
        let s = of(name);
        let got = s.estimated_statistics().expect("the view's counted, the spans' sampled");
        let want = measured(&*s);
        assert_eq!(got[0].1, want[0].1, "{name}: the documents are alike, so the sample's rows scale to the batch's");
    }
}

/// Decision 0353: `rr_long_text_node`'s statistics are counted on the tape, with no group made: the planner's measure
/// of it made every document's rows of every relation before (a 158 MB block at the M3's 300-file peak). They are
/// what its rows, once made, measure.
#[test]
fn long_text_nodes_are_measured_on_the_tape_with_no_row_made() {
    let store = ContentStore::open(&temp("long-text-stats")).unwrap();
    let long = "x".repeat(core_rr::TEXT_INLINE + 5);
    let docs = || -> Vec<Document> {
        (1..=3).map(|k| document(k, &format!("m{k}.py"), "python", &format!("def f{k}(x):\n    return \"{long}\" + \"s{k}\"\n"))).collect()
    };
    let projection = Projection { shape: Shape::Core, reads: Some(["node", "text", "rr_long_text_node", "doc"].iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let batch = Batch::new(&store, docs(), &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let sources = made_sources(&batch);
    let texts = Arc::clone(&sources.iter().find(|(n, _, _)| *n == LONG_TEXT_NODES).unwrap().2);
    let got = texts.statistics().expect("counted on the tape");
    assert_eq!(batch.groups(), 0, "the statistics made no group");
    let want = measured(&*texts);
    assert!(want[0].1 >= 6, "each document's long string and the nodes holding it: {want:?}");
    assert_eq!(got, want, "the tape's count, as the rows measure");
}

/// Decision 0353: `doc`'s statistics are its documents' (their paths and modules), with no row made, and are what its
/// rows measure: a module two files share counted once. It is a view of what the documents are given
/// (`tape_rows::DocRow`): neither its statistics nor a read of its rows makes a document.
#[test]
fn doc_is_measured_by_its_documents_with_no_row_made() {
    let store = ContentStore::open(&temp("doc-stats")).unwrap();
    let mut docs: Vec<Document> = (1..=3).map(|k| document(k, &format!("p/m{k}.py"), "python", &format!("def f{k}(x):\n    return {k}\n"))).collect();
    docs.push(document(4, "p/m1.pyi", "python", "def f1(x): ...\n"));
    docs.push(document(5, "data.json", "json", "{\"a\": 1}\n"));
    let projection = Projection { shape: Shape::Core, reads: Some(["node", "doc"].iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let batch = Batch::new(&store, docs, &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let doc = Arc::clone(&views(&batch).into_iter().find(|(n, _)| *n == "doc").unwrap().1);
    let got = doc.statistics().expect("its documents'");
    assert_eq!(doc.estimated_len(), 5, "a row a file");
    assert_eq!(batch.groups(), 0, "the statistics and the estimate made no group");
    let want = measured(&*doc);
    assert_eq!(want[0].1, 5, "a row a file: {want:?}");
    assert_eq!(got, want, "its documents' counts, as the rows measure");
    assert_eq!((batch.groups(), batch.docs.made_count()), (0, 0), "its rows read made no group and no document");
}

/// Decision 0494: a batch's relation no count gives is measured on a sample of its documents (one in 16, its first),
/// those made and no other, its statistics scaled to the batch: the planner's measure made the whole batch to measure
/// one. Made whole later, its rows are in the order of their ids.
#[test]
fn a_relation_with_no_counts_is_measured_on_a_sample_of_its_documents() {
    let store = ContentStore::open(&temp("sampled-stats")).unwrap();
    let docs: Vec<Document> = (1..=1024).map(|k| document(k, &format!("p{}/m{k}.py", k % 4), "python", &format!("def f{k}(x):\n    return g(x, {k}) + \"s{k}\"\n"))).collect();
    let projection = Projection { shape: Shape::Core, reads: Some(["node", "pkg", "name"].iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let batch = Batch::new(&store, docs, &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let sources = made_sources(&batch);
    let of = |name: &str| Arc::clone(&sources.iter().find(|(n, _, _)| *n == name).unwrap().2);
    let (pkg, text) = (of("pkg"), of("name"));
    assert!(pkg.statistics().is_none() && text.statistics().is_none(), "a sample is an estimate: the relation's statistics are counted");
    let got = [pkg.estimated_statistics().expect("sampled"), text.estimated_statistics().expect("sampled")];
    let estimates = [pkg.estimated_len(), text.estimated_len()];
    assert_eq!(batch.groups(), 1, "one group of the sample's documents");
    assert_eq!(batch.documents_with_rows(), 64, "one document in 16 made");
    for (rel, (got, estimate)) in [pkg, text].iter().zip(got.iter().zip(estimates)) {
        let want = measured(&**rel);
        assert_eq!(estimate, want[0].1 as usize, "the documents are alike: the sample's rows, scaled, are the batch's");
        assert_eq!(got[0].1, want[0].1, "{got:?} against {want:?}");
        // The sample is the batch's first documents, so the rest go on after them: the rows stay in their ids' order.
        let ids: Vec<i64> = (0..rel.len()).map(|r| rel.value(r, 0)).collect();
        assert!(ids.is_sorted(), "a made relation's rows in the order of their ids");
    }
}

/// Decision 0494 (Q396): reads of a batch side by side make each document once. Each thread reads a relation whole;
/// a read finding documents another is making waits for them, so every group made is kept, none made again and set
/// aside (the base relations counted on the pool made the whole batch once each).
#[test]
fn reads_side_by_side_make_each_document_once() {
    let store = ContentStore::open(&temp("side-by-side")).unwrap();
    let docs: Vec<Document> = (1..=48).map(|k| document(k, &format!("m{k}.py"), "python", &format!("def f{k}(x):\n    # c{k}\n    return g(x, {k}) + \"s{k}\"\n"))).collect();
    let reads = ["node", "text", "comment", "op", "str", "name", "line", "doc"];
    let projection = Projection { shape: Shape::Core, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let batch = Batch::new(&store, docs, &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let sources = made_sources(&batch);
    let start = std::sync::Barrier::new(sources.len());
    let read: Vector<usize> = std::thread::scope(|scope| {
        let threads: Vec<_> = sources
            .iter()
            .map(|(_, _, s)| {
                let start = &start;
                scope.spawn(move || {
                    start.wait();
                    (0..s.len()).filter(|&r| s.value(r, 0) >= 0).count()
                })
            })
            .collect();
        threads.into_iter().map(|t| t.join().unwrap()).collect()
    });
    assert!(read.iter().sum::<usize>() > 0);
    assert!(batch.groups() >= 1);
    assert_eq!(batch.makes(), batch.groups(), "no group made again and set aside");
}

/// The batch's sources as a run binds them: its made relations, its views, and each view a made relation follows
/// (`places::join`).
fn bound(batch: &Arc<Batch>) -> Vec<(&'static str, Arc<dyn Source>)> {
    let mut out: Vec<(&'static str, Arc<dyn Source>)> = made_sources(batch).into_iter().filter_map(|(_, name, source)| Some((name?, source))).collect();
    out.extend(views(batch));
    places::join(&mut out, batch);
    out
}

/// `text` as a batch binds it: the `Text` view (decision 0656 step 4), with no row made.
fn text_of(batch: &Arc<Batch>) -> Arc<dyn Source> {
    Arc::clone(&bound(batch).into_iter().find(|(n, _)| *n == "text").expect("text bound").1)
}

/// Decision 0494, R2: a probe of a relation by a node makes that node's document alone, its projection and its rows.
/// `text` is a view (decision 0656 step 4): given its documents' counts (as a run's kept ones), the probe makes the
/// document's projection alone, and no rows; a probe of a made relation then makes that document's rows.
#[test]
fn a_probe_makes_the_document_it_names_alone() {
    let store = ContentStore::open(&temp("probe-one")).unwrap();
    let docs = || -> Vec<Document> { (1..=5).map(|k| document(k, &format!("m{k}.py"), "python", &format!("x{k} = y({k})\n"))).collect() };
    let projection = Projection { shape: Shape::Core, reads: Some(["text".to_owned(), "name".to_owned()].into()), ..Projection::core() };
    let counts: HashMap<u32, made::ViewCounts> = Batch::new(&store, docs(), &projection, &[], &[], false, None, &HashMap::new()).unwrap().view_counts().into_iter().collect();
    let batch = Batch::new(&store, docs(), &projection, &[], &[], false, None, &counts).unwrap();
    let sources = made_sources(&batch);
    assert!(!sources.iter().any(|(n, _, _)| *n == "text"), "text is no made relation");
    let text = text_of(&batch);
    assert_eq!(batch.docs.made_count(), 0, "nothing is made before a read");
    let n = batch.docs[2].global(1);
    let found = text.lookup(0, &[n]).unwrap();
    assert!(!found.is_empty(), "the node's text");
    assert!(found.iter().all(|&r| text.value(r, 0) == n));
    assert_eq!(batch.docs.made_count(), 1, "only the probed document is made");
    assert_eq!(batch.groups(), 0, "no rows made");
    // `name` is made rows (`op` is a view of the rank index since c6129a7d93: it makes none).
    let name = Arc::clone(&sources.iter().find(|(n, _, _)| *n == "name").unwrap().2);
    let _ = name.lookup(0, &[batch.docs[2].global(0)]).unwrap();
    assert_eq!(batch.docs.made_count(), 1, "only the probed document is made");
    assert_eq!(batch.groups(), 1, "a probe of another relation makes its document's rows");
    assert!(text.failure().is_none());
}

/// Decision 0656 step 4: a read of `text` by its string makes only the documents whose index says a node or span can
/// have the text: a name one document holds, text across a node's tokens another holds, and text none holds (no
/// document made). Its rows are those a read of every document finds.
#[test]
fn a_read_of_text_by_its_string_makes_only_the_documents_that_can_hold_it() {
    let store = ContentStore::open(&temp("text-by-string")).unwrap();
    let docs = || -> Vec<Document> { (1..=6).map(|k| document(k, &format!("m{k}.py"), "python", &format!("x{k} = y({k})\nz = q{k} + 1\n"))).collect() };
    let projection = Projection { shape: Shape::Core, reads: Some(["text".to_owned()].into()), ..Projection::core() };
    let atom = |t: &str| i64::from(store.atoms_handle().intern(t).unwrap());
    // Every document's rows, read: what a routed read must find. A run gives a batch its documents' counts (kept), so
    // the view's rows are numbered with none made.
    let all = Batch::new(&store, docs(), &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let counts: HashMap<u32, made::ViewCounts> = all.view_counts().into_iter().collect();
    let all_text = text_of(&all);
    // Its nodes located: a node's cell follows its batch's making order (decision 0724 §9), which a routed read
    // changes.
    use crate::code_rule_dsl::facts::vtab::Cells;
    let every = |s: i64| -> Vec<i64> { let mut v: Vec<i64> = (0..all_text.len()).filter(|&r| all_text.value(r, 1) == s).map(|r| all.located(all_text.value(r, 0))).collect(); v.sort(); v };
    for (text, made) in [("q4", 1), ("q4 + 1", 1), ("z", 6), ("nowhere", 0)] {
        let batch = Batch::new(&store, docs(), &projection, &[], &[], false, None, &counts).unwrap();
        let t = text_of(&batch);
        assert_eq!(batch.docs.made_count(), 0);
        let s = atom(text);
        let mut found: Vec<i64> = t.lookup(1, &[s]).unwrap().iter().map(|&r| batch.located(t.value(r, 0))).collect();
        found.sort();
        assert_eq!(found, every(s), "{text:?}'s rows");
        assert_eq!(found.is_empty(), made == 0, "{text:?}");
        assert_eq!(batch.docs.made_count(), made, "{text:?}: the documents that can hold it, made");
        assert!(t.failure().is_none());
    }
}

/// Decision 0656 step 4: `text` is a view, with no row made and no text interned before a read: a row a numbered
/// node with text (within the inline bound, or token-like: a leaf, a comment, a prefixed literal), none for a longer
/// node, then a row a position with text (the tokens, where a rule reads a token's). Each row's `s` is its text's
/// atom, read by node and by string alike; the leaves of one text share it (their term's). Narrowed to the kinds a
/// rule reads the text of (`text_nodes`), only those nodes have rows.
#[test]
fn text_is_a_view_of_the_nodes_and_positions_with_text() {
    let store = ContentStore::open(&temp("text-view")).unwrap();
    let long = format!("x = [{}]\n", (0..100).map(|i| format!("a{i}")).collect::<Vec<_>>().join(", "));
    let source = format!("y = x\n{long}z = x\n");
    let atom = |s: &str| i64::from(store.atoms_handle().intern(s).unwrap());
    for narrowed in [false, true] {
        let mut projection = Projection { shape: Shape::Core, reads: Some(["text".to_owned()].into()), ..Projection::core() };
        if narrowed {
            projection.text_nodes = Some(TextNodes { kinds: ["identifier".to_owned()].into(), ..TextNodes::default() });
        }
        let batch = Batch::new(&store, vec![document(1, "m.py", "python", &source)], &projection, &[], &[], false, None, &HashMap::new()).unwrap();
        assert!(!made_sources(&batch).iter().any(|(n, _, _)| *n == "text"), "text is no made relation");
        let t = text_of(&batch);
        let p = &batch.docs[0];
        let dialect = Dialect::new(core::facts_tag(&p.facts)).unwrap();
        let mut long_nodes = 0;
        for (local, x, n) in p.node_ids() {
            let text = p.with_text(local, x, str::to_owned);
            let leaf = p.f().children(x).is_empty();
            let kind = dialect.name(p.f(), x);
            let want = (!narrowed || kind == "identifier") && (text.len() <= 256 || leaf);
            long_nodes += usize::from(text.len() > 256);
            let rows = t.lookup(0, &[n]).unwrap();
            assert_eq!(!rows.is_empty(), want, "{kind} {text:?} (narrowed: {narrowed})");
            for r in rows {
                assert_eq!((t.value(r, 0), t.value(r, 1)), (n, atom(&text)), "{kind}'s row");
            }
        }
        assert!(long_nodes >= 2, "the long statement and its list: past the bound");
        let mut by_value = 0;
        for r in 0..t.len() {
            let n = t.value(r, 0);
            assert!(t.lookup(1, &[t.value(r, 1)]).unwrap().contains(&r), "row {r} by its string");
            by_value += usize::from(t.value(r, 1) == atom("x"));
            // A cell names its document through its batch (decision 0724 §9): located, its key above its position.
            assert!(p.located_of(n) >> 32 == 1, "the document's id");
        }
        assert_eq!(by_value, 3, "the three leaves `x`, one term's atom");
        // A document's texts interned together (a text test's scan) are the atoms each row's read gives.
        let rows: Vec<(u32, u32)> = (0..p.text_rows()).map(|i| p.text_local(i)).collect();
        let atoms = store.atoms_handle();
        let together = p.text_atoms(atoms.as_ref(), &rows);
        let alone: Vec<i64> = rows.iter().map(|&(local, x)| p.text_atom(atoms.as_ref(), local, x)).collect();
        assert_eq!((together.len(), together), (t.len(), alone), "text_atoms is text_atom of each row");
        let positions = t.len() - p.node_ids().filter(|&(_, _, n)| !t.lookup(0, &[n]).unwrap().is_empty()).count();
        assert_eq!(positions as u32, p.extra.as_ref().map_or(0, |x| x.tokens), "a row a token (`token_text`)");
        assert_eq!(batch.groups(), 0, "no rows made");
    }
    // A program reading the source's text: its position's row in the view, and no `Extra` span of it: a line's text,
    // its source's too, is its own relation's (`line_text`, decision 0724 step 3).
    let projection = Projection { shape: Shape::Core, reads: Some(["text".to_owned(), "source".to_owned()].into()), ..Projection::core() };
    let batch = Batch::new(&store, vec![document(1, "m.py", "python", &source)], &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let t = text_of(&batch);
    let p = &batch.docs[0];
    let ids: Vec<i64> = t.lookup(1, &[atom(&source)]).unwrap().iter().map(|&r| t.value(r, 0)).collect();
    let position = p.global(p.len() + p.extra.as_ref().unwrap().tokens);
    assert!(ids.contains(&position), "the source's position: {ids:?}");
    assert!(!ids.iter().any(|&n| granules::is_extra(n as u32)), "no `Extra` span of the source: {ids:?}");
}

/// Decision 0656 step 4: in core.rerail's shape the `node` view's columns' counts are read off the documents'
/// indexes, none made, and are the counts of the rows a made batch reads. (T's shape leaves comments out of its
/// nodes, which the index does not count apart: its documents are made, `a_node_columns_counts_are_its_rows_counts`.)
#[test]
fn a_node_columns_counts_make_no_document() {
    let store = ContentStore::open(&temp("node-counts-index")).unwrap();
    let (_, node) = shaped(&store, documents().into_iter().take(4).collect(), &Projection::core()).unwrap().into_iter().find(|(name, _)| *name == "node").unwrap();
    let batch = node.python_batch().expect("a batch's view");
    let counted: Vec<_> = (0..3).map(|c| node_column_counts(&batch, c).unwrap()).collect();
    assert_eq!(batch.docs.made_count(), 0, "no document made to count");
    for (column, got) in counted.into_iter().enumerate() {
        let mut by: BTreeMap<i64, i64> = BTreeMap::new();
        for r in 0..node.len() {
            *by.entry(node.value(r, column)).or_default() += 1;
        }
        let counts: Vec<(i64, i64)> = by.into_iter().collect();
        assert_eq!(got.0, counts.len() as i64, "column {column}'s distinct values");
        if column != 1 {
            assert_eq!(got.2, Some(counts), "column {column}'s counts");
        }
    }
}

/// Decision 0494, R2 for `doc`'s other keys: a probe of it by a module (a file's import of another) finds that
/// module's row, as one by its path does, and makes no document: the batch knows each file's module from its path and
/// the corpus's name for it (`tape_rows::DocRow`).
#[test]
fn a_probe_of_doc_by_a_module_makes_that_document_alone() {
    let store = ContentStore::open(&temp("probe-module")).unwrap();
    let docs: Vec<Document> = (1..=5).map(|k| document(k, &format!("pkg/m{k}.py"), "python", &format!("x{k} = y({k})\n"))).collect();
    let projection = Projection { shape: Shape::Core, reads: Some(["doc".to_owned()].into()), ..Projection::core() };
    let batch = Batch::new(&store, docs, &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let doc = Arc::clone(&views(&batch).into_iter().find(|(n, _)| *n == "doc").unwrap().1);
    let module = i64::from(store.atoms_handle().intern("pkg.m4").unwrap());
    let found = doc.lookup(2, &[module]).unwrap();
    assert_eq!(found.iter().map(|&r| doc.value(r, 0)).collect::<Vec<_>>(), vec![4], "pkg/m4.py's row");
    let path = i64::from(store.atoms_handle().intern("pkg/m2.py").unwrap());
    assert_eq!(doc.lookup(1, &[path]).unwrap().iter().map(|&r| doc.value(r, 0)).collect::<Vec<_>>(), vec![2], "pkg/m2.py's row");
    assert_eq!(doc.lookup(2, &[i64::from(store.atoms_handle().intern("pkg.none").unwrap())]).unwrap(), Vec::<usize>::new(), "no file is that module");
    assert_eq!(batch.docs.made_count(), 0, "no document made for `doc`'s rows");
}

/// Decision 0494, R5: a batch given its documents' views' counts and its relations' rows knows every view's and
/// relation's `len` with no document made; a probe then makes its document alone. A made document whose counts differ
/// from those given fails, named, and so does a relation whose made rows are not the count given.
#[test]
fn a_batch_given_counts_knows_its_row_space_making_nothing() {
    let store = ContentStore::open(&temp("given-counts")).unwrap();
    let docs = || -> Vec<Document> {
        (1..=4).map(|k| document(k, &format!("m{k}.py"), "python", &format!("def f{k}(x, y={k}):\n    return g(x)\n\nclass C{k}:\n    pass\n"))).collect()
    };
    let reads = ["node", "child", "field", "next_sibling", "text", "name", "op", "line", "doc"];
    let projection = Projection { shape: Shape::Core, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let lens = |batch: &Arc<Batch>| -> BTreeMap<String, usize> {
        let mut out: BTreeMap<String, usize> = made_sources(batch).into_iter().map(|(n, _, s)| (n.to_owned(), s.len())).collect();
        out.extend(views(batch).into_iter().map(|(n, s)| (n.to_owned(), s.len())));
        out
    };
    // The counts, as a batch made eagerly has them.
    let eager = Batch::new(&store, docs(), &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let want = lens(&eager);
    let counts: HashMap<u32, made::ViewCounts> = eager.view_counts().into_iter().collect();
    // Every relation's rows, as the run gives them (their kept statistics'), the families' among them.
    let totals: HashMap<String, usize> = want.iter().map(|(n, &l)| (n.clone(), l)).collect();
    assert_eq!(counts.len(), 4);
    // Given them: every `len`, nothing made.
    let lazy = Batch::new(&store, docs(), &projection, &[], &[], false, None, &counts).unwrap();
    lazy.give_totals(&totals);
    assert!(lazy.lazy(), "a batch given every document's counts is made by its reads");
    assert_eq!(lens(&lazy), want, "the lens, from the counts");
    assert_eq!(lazy.docs.made_count(), 0, "no document made for the row space or a len");
    // A made relation (`name`; `text` is a view, which makes no row), probed by a node of the third document's that has
    // a name.
    let text = Arc::clone(&made_sources(&lazy).into_iter().find(|(n, _, _)| *n == "name").unwrap().2);
    let names = Arc::clone(&made_sources(&eager).into_iter().find(|(n, _, _)| *n == "name").unwrap().2);
    // A node's cell is its batch's (decision 0724 §9): found in the eager batch by its document, probed in the lazy
    // one by the node located.
    use crate::code_rule_dsl::facts::vtab::Cells;
    let n = (0..names.len()).map(|r| names.value(r, 0)).find(|&n| eager.document(n) == Some(3)).expect("a name in m3.py");
    assert!(!text.lookup(0, &[lazy.cell_of(eager.located(n))]).unwrap().is_empty());
    assert_eq!(lazy.docs.made_count(), 1, "the probe made its document alone");
    assert!(text.failure().is_none(), "{:?}", text.failure());
    // A document whose counts are not those given: it fails as it is made, named.
    let mut wrong = counts.clone();
    wrong.get_mut(&2).unwrap()[0] += 1;
    let off = Batch::new(&store, docs(), &projection, &[], &[], false, None, &wrong).unwrap();
    let text = Arc::clone(&made_sources(&off).into_iter().find(|(n, _, _)| *n == "name").unwrap().2);
    let _ = text.lookup(0, &[off.docs[1].global(1)]);
    let failed = text.failure().expect("a document's counts differ");
    assert!(failed.contains("m2.py") && failed.contains("0494"), "{failed}");
    // A relation whose rows, every document made, are not the count given: named.
    let mut wrong = totals.clone();
    *wrong.get_mut("name").unwrap() += 1;
    let off = Batch::new(&store, docs(), &projection, &[], &[], false, None, &counts).unwrap();
    off.give_totals(&wrong);
    let text = Arc::clone(&made_sources(&off).into_iter().find(|(n, _, _)| *n == "name").unwrap().2);
    let mut seen = 0;
    text.for_rows(&[0], &mut |_, _| seen += 1);
    let failed = text.failure().expect("a relation's rows differ from its count");
    assert!(failed.contains("name") && failed.contains("0494"), "{failed}");
}

/// A plan's estimates of a made relation (`estimated_matches`, `estimated_matches_all`) make no document, given its
/// rows and its distinct values or not: a semi-join's distinct values are of its held nodes (decision 0458), and an
/// edit's maintained join asking `docof`'s lead made 479 of the data layer's 518 documents (t43 step 21).
#[test]
fn a_made_relations_estimates_make_no_document() {
    let store = ContentStore::open(&temp("estimates")).unwrap();
    let docs = || -> Vec<Document> {
        (1..=4).map(|k| document(k, &format!("m{k}.py"), "python", &format!("def f{k}(x, y={k}):\n    return g(x)\n\nclass C{k}:\n    pass\n"))).collect()
    };
    let reads = ["node", "child", "field", "name", "line", "doc"];
    let projection = Projection { shape: Shape::Core, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let eager = Batch::new(&store, docs(), &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let counts: HashMap<u32, made::ViewCounts> = eager.view_counts().into_iter().collect();
    let totals: HashMap<String, usize> = made_sources(&eager).into_iter().map(|(n, _, s)| (n.to_owned(), s.len())).collect();
    for distinct in [false, true] {
        let lazy = Batch::new(&store, docs(), &projection, &[], &[], false, None, &counts).unwrap();
        lazy.give_totals(&totals);
        if distinct {
            lazy.give_distinct("name", vec![Some(totals["name"]), Some(3)]);
        }
        let text = Arc::clone(&made_sources(&lazy).into_iter().find(|(n, _, _)| *n == "name").unwrap().2);
        let estimates = [text.estimated_matches(0, false), text.estimated_matches(1, true), text.estimated_matches_all(&[0, 1])];
        assert!(estimates.iter().all(|&e| e >= 1), "an estimate of a relation with rows: {estimates:?}");
        assert_eq!(lazy.docs.made_count(), 0, "no document made for an estimate (distinct values given: {distinct})");
    }
}

/// A probe of a made relation by its document column (`docof(n, d)` by `d`, as a maintained join's lead reads it)
/// makes the documents that key names alone: it made the whole batch (`target`), every one of the data layer's 518
/// documents at an edit (t43 step 21). Its rows are the eager batch's.
#[test]
fn a_probe_by_a_document_key_makes_that_document_alone() {
    let store = ContentStore::open(&temp("by-key")).unwrap();
    let docs = || -> Vec<Document> {
        (1..=4).map(|k| document(k, &format!("m{k}.py"), "python", &format!("def f{k}(x, y={k}):\n    return g(x)\n\nclass C{k}:\n    pass\n"))).collect()
    };
    let reads = ["node", "child", "docof", "src_line", "doc"];
    let projection = Projection { shape: Shape::Core, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let eager = Batch::new(&store, docs(), &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let counts: HashMap<u32, made::ViewCounts> = eager.view_counts().into_iter().collect();
    let totals: HashMap<String, usize> = made_sources(&eager).into_iter().map(|(n, _, s)| (n.to_owned(), s.len())).collect();
    let lazy = Batch::new(&store, docs(), &projection, &[], &[], false, None, &counts).unwrap();
    lazy.give_totals(&totals);
    // `docof` as a program binds it: the `Loc` view (core.rerail's shape makes no row of it, a line's place is its own:
    // decision 0724 step 3), joined as `places::join` binds it.
    let of = |b: &Arc<Batch>| {
        let mut made: Vec<(&'static str, Arc<dyn Source>)> = made_sources(b).into_iter().filter_map(|(_, name, source)| Some((name?, source))).collect();
        made.extend(views(b));
        places::join(&mut made, b);
        Arc::clone(&made.iter().find(|(n, _)| *n == "docof").expect("docof bound").1)
    };
    let (want, got) = (of(&eager), of(&lazy));
    let key = i64::from(lazy.docs.key(2));
    // Cells follow making order, so the two batches' differ (decision 0724 §9): their rows compared located, each
    // through its own batch.
    let rows = |b: &Arc<Batch>, s: &Arc<dyn Source>, found: Vector<usize>| -> BTreeSet<(i64, i64)> { found.into_iter().map(|r| (b.docs[2].located_of(s.value(r, 0)), s.value(r, 1))).collect() };
    let found = rows(&lazy, &got, got.lookup(1, &[key]).unwrap());
    assert!(!found.is_empty(), "the document's nodes");
    assert_eq!(lazy.docs.made_count(), 1, "the probe made its document alone");
    assert_eq!(found, rows(&eager, &want, want.lookup(1, &[key]).unwrap()), "its rows are the eager batch's");
}

/// A probe of `docof(n, d)` with both bound (a join's membership step) makes the documents both columns name: none
/// where `n` is a node of another document than `d`. Probed by `n` alone and checked for `d`, it made `n`'s document,
/// 295 of the data layer's 518 at an edit's derive of one stratum (t43 step 21). Its rows are the eager batch's.
#[test]
fn a_probe_by_a_node_and_another_document_makes_no_document() {
    let store = ContentStore::open(&temp("by-node-and-key")).unwrap();
    let docs = || -> Vec<Document> {
        (1..=4).map(|k| document(k, &format!("m{k}.py"), "python", &format!("def f{k}(x, y={k}):\n    return g(x)\n\nclass C{k}:\n    pass\n"))).collect()
    };
    let reads = ["node", "child", "docof", "src_line", "doc"];
    // core.rerail's shape: `docof` the `Loc` view, joined as `places::join` binds it (a line's place is its own,
    // decision 0724 step 3). T's: made as rows of the batch's documents, a document's when first read (decision 0494).
    for shape in [Shape::Core, Shape::T] {
        let projection = Projection { shape, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
        let eager = Batch::new(&store, docs(), &projection, &[], &[], false, None, &HashMap::new()).unwrap();
        let counts: HashMap<u32, made::ViewCounts> = eager.view_counts().into_iter().collect();
        let totals: HashMap<String, usize> = made_sources(&eager).into_iter().map(|(n, _, s)| (n.to_owned(), s.len())).collect();
        let lazy = Batch::new(&store, docs(), &projection, &[], &[], false, None, &counts).unwrap();
        lazy.give_totals(&totals);
        let of = |b: &Arc<Batch>| {
            let mut made: Vec<(&'static str, Arc<dyn Source>)> = made_sources(b).into_iter().filter_map(|(_, name, source)| Some((name?, source))).collect();
            made.extend(views(b));
            places::join(&mut made, b);
            Arc::clone(&made.iter().find(|(n, _)| *n == "docof").expect("docof bound").1)
        };
        let (want, got) = (of(&eager), of(&lazy));
        let (home, other) = (i64::from(lazy.docs.key(1)), i64::from(lazy.docs.key(2)));
        let rows = |s: &Arc<dyn Source>, found: Vector<usize>| -> BTreeSet<(i64, i64)> { found.into_iter().map(|r| (s.value(r, 0), s.value(r, 1))).collect() };
        let probe = |n: i64, d: i64| got.lookup_columns(&[0, 1], &[n, d]).unwrap_or_else(|| panic!("{shape:?}: a probe kept to its documents"));
        // A node's cell is its batch's (its document's base, taken at its making: decision 0724 §9), so the node is
        // one of the lazy batch's own: its document's probe by key makes that document alone.
        let node = got.lookup(1, &[home]).unwrap().into_iter().map(|r| got.value(r, 0)).min().expect("a node of the document");
        assert_eq!(lazy.docs.made_count(), 1, "{shape:?}: its own document's probe made that document alone");
        let none = probe(node, other);
        assert!(none.is_empty(), "{shape:?}: a node of another document: no row");
        assert_eq!(lazy.docs.made_count(), 1, "{shape:?}: and no other document made");
        let found = rows(&got, probe(node, home));
        assert_eq!(lazy.docs.made_count(), 1, "{shape:?}: its row's probe made no document more");
        assert_eq!(found, BTreeSet::from([(node, home)]), "{shape:?}: its row");
        // The eager batch's same node, located: its row there too.
        let located = lazy.docs[1].located_of(node);
        let theirs: BTreeSet<(i64, i64)> = rows(&want, want.lookup(0, &[eager.docs[1].cell_of(located)]).unwrap()).into_iter().filter(|&(_, d)| d == home).collect();
        assert_eq!(theirs.into_iter().map(|(n, d)| (eager.docs[1].located_of(n), d)).collect::<BTreeSet<_>>(), BTreeSet::from([(located, home)]), "{shape:?}: the eager batch's row");
    }
}

/// A relation of another's runs reads their rows where they lie (decision 0616, R3): it shares the other's part, its
/// rows are the runs' in order, the rows grown after them follow, and a reader binding it whole (merged) reads the
/// same rows.
#[test]
fn a_relation_of_runs_reads_them_where_they_lie() {
    let cols = ["a", "b"];
    let base = Relation::from_rows(&cols, rerail_blocks::order::Order::on(0, &[]), &mut (0..10i64).map(|i| [i, 100 + i].into_iter().collect::<crate::code_rule_dsl::facts::vtab::Row>())).growable();
    let names: Vec<String> = cols.iter().map(|c| (*c).to_owned()).collect();
    let runs = Relation::of_runs(&names, &[(&base, 2..5), (&base, 7..9)]);
    let rows = |r: &Relation| -> Vec<(i64, i64)> { (0..Source::len(r)).map(|i| (Source::value(r, i, 0), Source::value(r, i, 1))).collect() };
    assert_eq!(rows(&runs), vec![(2, 102), (3, 103), (4, 104), (7, 107), (8, 108)], "the runs' rows, in order");
    assert!(runs.shares_rows(&base), "read in the base's part, not copied");
    let grown = runs.grown(Relation::from_rows(&cols, rerail_blocks::order::Order::on(0, &[]), &mut [[50, 150].into_iter().collect::<crate::code_rule_dsl::facts::vtab::Row>(), [51, 151].into_iter().collect::<crate::code_rule_dsl::facts::vtab::Row>()].into_iter()));
    assert_eq!(rows(&grown), vec![(2, 102), (3, 103), (4, 104), (7, 107), (8, 108), (50, 150), (51, 151)], "the rows grown after them follow");
    assert_eq!(rows(&base), (0..10).map(|i| (i, 100 + i)).collect::<Vec<_>>(), "the base is as it was");
    let more = grown.grown(Relation::from_rows(&cols, rerail_blocks::order::Order::on(0, &[]), &mut [[52, 152].into_iter().collect::<crate::code_rule_dsl::facts::vtab::Row>()].into_iter()));
    assert_eq!(Source::len(&more), 8);
    assert_eq!(Source::value(&more, 7, 0), 52);
    assert_eq!(more.bound_rows(), Some(8), "a reader binding it whole reads every row");
    assert_eq!(more.lookup(0, &[7]).unwrap(), vec![3], "its own index finds a run's row by its id");
}

/// A session's next corpus batch is renewed from its last (decision 0616): a held group every document of which is
/// unchanged is taken as made, and an edit makes the changed document alone (R2). Every relation's rows are a fresh
/// batch's, by probe and whole (R1), and so is its vocabulary (R4).
#[test]
fn a_renewed_batch_takes_its_unchanged_groups_and_makes_the_changed_document_alone() {
    let store = ContentStore::open(&temp("renewed")).unwrap();
    let src = |k: u32, v: u32| format!("def f{k}(x, y={v}):\n    return g(x, 'w{v}')\n\nclass C{k}:\n    pass\n");
    let docs = |changed: bool| -> Vec<Document> { (1..=4).map(|k| document(k, &format!("m{k}.py"), "python", &src(k, if changed && k == 3 { 99 } else { k }))).collect() };
    let reads = ["node", "child", "docof", "src_line", "doc", "text"];
    let projection = Projection { shape: Shape::Core, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let make = |docs: Vec<Document>, renew: Option<Arc<Batch>>| -> Arc<Batch> { Batch::after(&store, docs, &projection, Earlier { held: renew, session: true, ..Earlier::default() }).unwrap() };
    let of = |b: &Arc<Batch>, name: &str| Arc::clone(&made_sources(b).into_iter().find(|(n, _, _)| *n == name).expect("made as rows").2);
    // The last run made each document's rows in a group of its own, as an edit's probes do.
    let held = make(docs(false), None);
    for k in 0..4 {
        of(&held, "docof").lookup(1, &[i64::from(held.docs.key(k))]).unwrap();
    }
    assert_eq!(held.groups(), 4, "one group a document");
    let renewed = make(docs(true), Some(Arc::clone(&held)));
    let fresh = Batch::new(&store, docs(true), &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let rows = |s: &Arc<dyn Source>, found: Vector<usize>| -> Vec<Vec<i64>> {
        let mut v: Vec<Vec<i64>> = found.into_iter().map(|r| (0..s.columns().len()).map(|c| s.value(r, c)).collect()).collect();
        v.sort();
        v
    };
    for k in 0..4 {
        let key = i64::from(renewed.docs.key(k));
        assert_eq!(rows(&of(&renewed, "docof"), of(&renewed, "docof").lookup(1, &[key]).unwrap()), rows(&of(&fresh, "docof"), of(&fresh, "docof").lookup(1, &[key]).unwrap()), "document {key}'s docof rows");
    }
    assert_eq!(renewed.docs.made_count(), 1, "the changed document's projection alone is made");
    assert_eq!(renewed.makes(), 1, "and its rows alone, in one group");
    for (name, _, source) in made_sources(&renewed) {
        let theirs = of(&fresh, name);
        assert_eq!(rows(&source, (0..source.len()).collect()), rows(&theirs, (0..theirs.len()).collect()), "{name}: a fresh batch's rows");
    }
    assert_eq!(renewed.vocabulary_strings(), fresh.vocabulary_strings(), "a fresh batch's vocabulary");
}

/// A run's corpus batch shares the projections its chunks' batches made (decision 0683): a chunk's projection that
/// reads fewer relations makes each document alike, so none is projected again, and every relation's rows are a
/// fresh batch's. A chunk's batch whose projection makes a document otherwise (`end_point` read: its nodes' ends among
/// its positions) shares none.
#[test]
fn a_corpus_batch_shares_the_chunks_projections_where_they_are_made_alike() {
    let store = ContentStore::open(&temp("shared-chunks")).unwrap();
    let src = |k: u32| format!("def f{k}(x, y={k}):\n    return g(x, 'w{k}')\n\nclass C{k}:\n    pass\n");
    let docs = |keys: std::ops::RangeInclusive<u32>| -> Vec<Document> { keys.map(|k| document(k, &format!("m{k}.py"), "python", &src(k))).collect() };
    let projection_of = |more: &[&str]| {
        let reads = ["node", "child", "docof", "doc", "text"].iter().chain(more);
        Projection { shape: Shape::Core, reads: Some(reads.map(|r| (*r).to_owned()).collect()), ..Projection::core() }
    };
    let (chunk, corpus) = (projection_of(&[]), projection_of(&["line", "col"]));
    let whole = |b: &Arc<Batch>| -> Vec<(String, Vec<Vec<i64>>)> {
        made_sources(b)
            .into_iter()
            .map(|(name, _, s)| {
                let mut v: Vec<Vec<i64>> = (0..s.len()).map(|r| (0..s.columns().len()).map(|c| s.value(r, c)).collect()).collect();
                v.sort();
                (name.to_owned(), v)
            })
            .collect()
    };
    let made_ahead = |d: Vec<Document>, p: &Projection| {
        let b = Batch::after(&store, d, p, Earlier::default()).unwrap();
        b.make_every();
        b
    };
    let chunks = [made_ahead(docs(1..=2), &chunk), made_ahead(docs(3..=4), &chunk)];
    let shared = Batch::after(&store, docs(1..=4), &corpus, Earlier { chunks: chunks.iter().map(|b| b.projections()).collect(), ..Earlier::default() }).unwrap();
    let fresh = Batch::new(&store, docs(1..=4), &corpus, &[], &[], false, None, &HashMap::new()).unwrap();
    assert_eq!(whole(&shared), whole(&fresh), "every relation's rows are a fresh batch's");
    assert_eq!(shared.docs.made_count(), 0, "no document is projected again");
    let otherwise = made_ahead(docs(1..=2), &projection_of(&["end_point"]));
    let refused = Batch::after(&store, docs(1..=4), &corpus, Earlier { chunks: vec![otherwise.projections()], ..Earlier::default() }).unwrap();
    assert_eq!(whole(&refused), whole(&fresh), "a fresh batch's rows");
    assert_eq!(refused.docs.made_count(), 4, "a batch made otherwise shares none");
}

/// A session's batch read whole makes its documents in groups of `RERAIL_SESSION_GROUP` (decision 0616): the next
/// run, one document changed, takes every group but that document's, and makes that group's documents' rows alone
/// (the others' projections shared). Read whole as one group, the first run's batch left the next nothing to take.
#[test]
fn a_sessions_whole_read_makes_groups_the_next_run_takes_but_the_changed_ones() {
    // SAFETY: nextest runs each test in a process of its own; nothing else reads the environment here.
    unsafe { std::env::set_var("RERAIL_SESSION_GROUP", "2") };
    let store = ContentStore::open(&temp("session-groups")).unwrap();
    let src = |k: u32, v: u32| format!("def f{k}(x, y={v}):\n    return g(x, 'w{v}')\n\nclass C{k}:\n    pass\n");
    let docs = |changed: bool| -> Vec<Document> { (1..=4).map(|k| document(k, &format!("m{k}.py"), "python", &src(k, if changed && k == 3 { 99 } else { k }))).collect() };
    let reads = ["node", "child", "docof", "src_line", "doc", "text"];
    let projection = Projection { shape: Shape::Core, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let held = Batch::after(&store, docs(false), &projection, Earlier { held: None, session: true, ..Earlier::default() }).unwrap();
    let whole = |b: &Arc<Batch>| -> Vec<(String, Vec<Vec<i64>>)> {
        made_sources(b)
            .into_iter()
            .map(|(name, _, s)| {
                let mut v: Vec<Vec<i64>> = (0..s.len()).map(|r| (0..s.columns().len()).map(|c| s.value(r, c)).collect()).collect();
                v.sort();
                (name.to_owned(), v)
            })
            .collect()
    };
    whole(&held);
    assert_eq!(held.groups(), 2, "read whole in groups of two documents");
    let renewed = Batch::after(&store, docs(true), &projection, Earlier { held: Some(Arc::clone(&held)), session: true, ..Earlier::default() }).unwrap();
    let fresh = Batch::new(&store, docs(true), &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    assert_eq!(whole(&renewed), whole(&fresh), "every relation's rows are a fresh batch's");
    assert_eq!(renewed.makes(), 1, "the changed document's group alone is made");
    assert_eq!(renewed.docs.made_count(), 1, "and of its documents, the changed one's projection alone");
}

/// A session's batch of 16z tapes keeps no cache's memory between runs: held for the next run, it lets its cache's
/// bytes go (`Batch::let_go_of_caches`, a device lease back to the pool), and the next run's batch, renewed from it,
/// reads its documents through that one cache, its bytes had again only by a read that decodes a block: every
/// relation's rows are a fresh batch's.
#[test]
fn a_held_sessions_batch_keeps_no_cache_between_runs() {
    use crate::code_rule_dsl::tape::formats::{Format, this_thread_stores};
    this_thread_stores(Format::F16Z);
    // SAFETY: nextest runs each test in a process of its own; nothing else reads the environment here.
    unsafe { std::env::set_var("RERAIL_SESSION_GROUP", "2") };
    let store = ContentStore::open(&temp("session-zcache")).unwrap();
    let src = |k: u32, v: u32| format!("def f{k}(x, y={v}):\n    return g(x, 'w{v}')\n\nclass C{k}:\n    pass\n");
    let docs = |changed: bool| -> Vec<Document> { (1..=4).map(|k| document(k, &format!("m{k}.py"), "python", &src(k, if changed && k == 3 { 99 } else { k }))).collect() };
    let reads = ["node", "child", "docof", "src_line", "doc", "text"];
    let projection = Projection { shape: Shape::Core, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let whole = |b: &Arc<Batch>| -> Vec<(String, Vec<Vec<i64>>)> {
        made_sources(b)
            .into_iter()
            .map(|(name, _, s)| {
                let mut v: Vec<Vec<i64>> = (0..s.len()).map(|r| (0..s.columns().len()).map(|c| s.value(r, c)).collect()).collect();
                v.sort();
                (name.to_owned(), v)
            })
            .collect()
    };
    let held = Batch::after(&store, docs(false), &projection, Earlier { held: None, session: true, ..Earlier::default() }).unwrap();
    let before = whole(&held);
    let cache = Arc::clone(held.zcache().expect("a batch of 16z tapes has a cache"));
    assert!(cache.is_held(), "read: the cache holds its bytes");
    held.let_go_of_caches();
    assert!(!cache.is_held(), "held for the next run: its bytes went");
    let renewed = Batch::after(&store, docs(true), &projection, Earlier { held: Some(Arc::clone(&held)), session: true, ..Earlier::default() }).unwrap();
    assert!(renewed.zcache().is_some_and(|c| Arc::ptr_eq(c, &cache)), "the renewed batch reads through the held batch's cache");
    let fresh = Batch::new(&store, docs(true), &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    assert_eq!(whole(&renewed), whole(&fresh), "every relation's rows are a fresh batch's");
    assert_ne!(before, whole(&fresh), "the changed document changed rows");
    // Its bytes are had again only by a read that decodes a block through it; one had again holds no stale entry.
    if cache.is_held() {
        // SAFETY: the cache's bytes, which it holds; no read runs.
        assert_eq!(unsafe { rerail_clif::view::cache::Counts::read(cache.at()) }.failed, 0, "every block found room");
    }
}

/// A session's batch probed for many documents at once makes them in groups of `RERAIL_SESSION_GROUP` too (decision
/// 0616): a derive's probe of `docof` by every node it reads reached 250 of the data layer's 334 documents in one
/// group, and the next edit, one of them changed, took none of the 250.
#[test]
fn a_sessions_probe_of_many_documents_makes_groups_the_next_run_takes_but_the_changed_ones() {
    // SAFETY: nextest runs each test in a process of its own; nothing else reads the environment here.
    unsafe { std::env::set_var("RERAIL_SESSION_GROUP", "2") };
    let store = ContentStore::open(&temp("session-probe-groups")).unwrap();
    let src = |k: u32, v: u32| format!("def f{k}(x, y={v}):\n    return g(x, 'w{v}')\n\nclass C{k}:\n    pass\n");
    let docs = |changed: bool| -> Vec<Document> { (1..=4).map(|k| document(k, &format!("m{k}.py"), "python", &src(k, if changed && k == 3 { 99 } else { k }))).collect() };
    let reads = ["node", "child", "docof", "src_line", "doc", "text"];
    let projection = Projection { shape: Shape::Core, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let of = |b: &Arc<Batch>, name: &str| Arc::clone(&made_sources(b).into_iter().find(|(n, _, _)| *n == name).expect("made as rows").2);
    let keys = |b: &Arc<Batch>| (0..4).map(|k| i64::from(b.docs.key(k))).collect::<Vec<i64>>();
    let held = Batch::after(&store, docs(false), &projection, Earlier { held: None, session: true, ..Earlier::default() }).unwrap();
    of(&held, "docof").lookup(1, &keys(&held)).unwrap();
    assert_eq!(held.groups(), 2, "one probe of four documents, in groups of two");
    let renewed = Batch::after(&store, docs(true), &projection, Earlier { held: Some(Arc::clone(&held)), session: true, ..Earlier::default() }).unwrap();
    let fresh = Batch::new(&store, docs(true), &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let rows = |s: &Arc<dyn Source>, found: Vector<usize>| -> Vec<Vec<i64>> {
        let mut v: Vec<Vec<i64>> = found.into_iter().map(|r| (0..s.columns().len()).map(|c| s.value(r, c)).collect()).collect();
        v.sort();
        v
    };
    let (mine, theirs) = (of(&renewed, "docof"), of(&fresh, "docof"));
    assert_eq!(rows(&mine, mine.lookup(1, &keys(&renewed)).unwrap()), rows(&theirs, theirs.lookup(1, &keys(&fresh)).unwrap()), "a fresh batch's docof rows");
    assert_eq!(renewed.makes(), 1, "the changed document's group alone is made");
}

/// A tape value admitted into the batch (decision 0431 §8) runs `ast` matchers only on the admitted value itself (for
/// example, Python matchers over Python string annotation fragments): the files the batch was started with are matched
/// once, and are never matched again (`Grower::admit`). Each round of guests previously ran the wave over every file
/// of the chunk again, 17 s of 131 s of CPU on `all` once the reference graph's rules read string annotations
/// (decision 0483), before the rounds went with the embed slice (0431 step 7).
#[test]
fn a_value_admitted_into_the_batch_matches_no_file_again() {
    struct Seen(std::sync::Mutex<Vec<String>>);
    impl AstWave for Seen {
        fn len(&self) -> usize {
            1
        }
        fn accepts(&self, _tag: u8) -> bool {
            true
        }
        fn identities(&self) -> Vec<[u8; 32]> {
            vec![[0; 32]]
        }
        fn matched(
            &self,
            tapes: &[(Arc<Facts>, crate::code_rule_dsl::tape::TapeDoc, String)],
            _: &[Option<&Projected>],
            _: crate::code_rule_dsl::facts::nearest::Binding,
            _: &dyn crate::content_store::AtomTable,
        ) -> StoreResult<Vec<(String, Relation)>> {
            self.0.lock().unwrap().extend(tapes.iter().map(|(_, _, path)| path.clone()));
            // A node of each document matched: its key (the test's path `m{key}.py`) above its local id.
            let mut rows = Relation::new(&["n"], rerail_blocks::order::Order::on(0, &[]));
            for (_, _, path) in tapes {
                let key: i64 = path.trim_start_matches('m').trim_end_matches(".py").parse().unwrap();
                rows.push(&[key << 32 | 1]);
            }
            Ok(vec![("rr_ast_1_1".to_owned(), rows)])
        }
    }
    let store = ContentStore::open(&temp("grown-matchers")).unwrap();
    let wave = Arc::new(Seen(std::sync::Mutex::new(Vec::new())));
    let matchers = Matchers::new(Arc::clone(&wave) as Arc<dyn AstWave>);
    let tests = Arc::new(crate::code_rule_dsl::logic::strings::Vocabulary::default());
    let binding = crate::code_rule_dsl::facts::nearest::Binding::Cpu;
    let projection = Projection::core();
    let file = |k: u32| document(k, &format!("m{k}.py"), "python", &format!("def f{k}(x):\n    return x\n"));
    let read = |sources: &[(String, Arc<dyn Source>)]| {
        let (_, matched) = sources.iter().find(|(n, _)| n == "rr_ast_1_1").expect("the matchers' relation is bound");
        (0..matched.len()).for_each(|r| _ = std::hint::black_box(matched.value(r, 0)));
    };
    let (sources, mut grower) = Grower::start(&store, vec![file(1), file(2)], &[], &matchers, &tests, binding, &projection, &HashMap::new()).unwrap();
    read(&sources);
    let admitted = grower.admit(&store, vec![file(3)], &[], &tests, binding, &projection).unwrap();
    let (_, matched) = admitted.iter().find(|(n, _)| n == "rr_ast_1_1").expect("the admitted value's matchers' rows");
    let admitted_rows: Vec<i64> = (0..matched.len()).map(|r| matched.value(r, 0)).collect();
    assert_eq!(admitted_rows, [3i64 << 32 | 1], "only the admitted value's own matchers' rows");
    let mut seen = wave.0.lock().unwrap().clone();
    seen.sort();
    assert_eq!(seen, ["m1.py", "m2.py", "m3.py"], "the started files matched once, and none again when a value is admitted");
}

/// One answer's values are admitted together (decision 0431 §8): one batch of them, whose sources hold every value's
/// rows. Admitted one at a time, each paid a batch's fixed work: on corpus0 × B-now, 13,483 values made 40 GB of the
/// run's peak.
#[test]
fn an_answer_s_values_are_admitted_as_one_batch() {
    let store = ContentStore::open(&temp("admitted-together")).unwrap();
    let tests = Arc::new(crate::code_rule_dsl::logic::strings::Vocabulary::default());
    let binding = crate::code_rule_dsl::facts::nearest::Binding::Cpu;
    let projection = Projection::core();
    let file = |k: u32| document(k, &format!("m{k}.py"), "python", &format!("def f{k}(x):\n    return x\n"));
    let (_, mut grower) = Grower::start(&store, vec![file(1)], &[], &Matchers::default(), &tests, binding, &projection, &HashMap::new()).unwrap();
    let admitted = grower.admit(&store, vec![file(3), file(4)], &[], &tests, binding, &projection).unwrap();
    let batch = admitted.iter().find_map(|(_, s)| s.python_batch()).expect("the values' batch");
    assert_eq!(batch.docs.keys().collect::<Vec<u32>>(), [3, 4], "one batch of both values");
    let mut keys = BTreeSet::new();
    for (_, s) in admitted.iter().filter(|(_, s)| !s.made_on_lookup()) {
        let width = s.columns().len();
        for r in 0..s.len() {
            keys.extend((0..width).map(|c| s.value(r, c)).filter(|&v| v >= 1 << 32).map(|v| v >> 32));
        }
    }
    assert!(keys.contains(&3) && keys.contains(&4), "both values' rows: {keys:?}");
}

/// Decision 0707: a chunk with a value admitted (decision 0431 §8: `values::Layered`, its base the chunk's batch and
/// its parts the value's) is read where it lies on the host: `within` is the axis solved on the host into one relation
/// in its block, the batch's rows then the value's, which setfix's classes read as they lie. It was refused in place
/// before, and each stratum that read it uploaded every row: 1 GB of `within` over the data layer's 50 files. (A
/// place relation over the values' directory, `docof`, is read in place by the device alone.)
#[test]
fn a_chunks_axis_and_places_with_a_value_admitted_are_read_where_they_lie_on_the_host() {
    struct NoWave;
    impl AstWave for NoWave {
        fn len(&self) -> usize {
            0
        }
        fn accepts(&self, _tag: u8) -> bool {
            false
        }
        fn identities(&self) -> Vec<[u8; 32]> {
            Vec::new()
        }
        fn matched(
            &self,
            _: &[(Arc<Facts>, crate::code_rule_dsl::tape::TapeDoc, String)],
            _: &[Option<&Projected>],
            _: crate::code_rule_dsl::facts::nearest::Binding,
            _: &dyn crate::content_store::AtomTable,
        ) -> StoreResult<Vec<(String, Relation)>> {
            Ok(Vec::new())
        }
    }
    let store = ContentStore::open(&temp("values-in-place")).unwrap();
    let matchers = Matchers::new(Arc::new(NoWave) as Arc<dyn AstWave>);
    let tests = Arc::new(crate::code_rule_dsl::logic::strings::Vocabulary::default());
    let binding = crate::code_rule_dsl::facts::nearest::Binding::Cpu;
    let reads = ["node", "child", "within", "line", "docof", "source", "src_line"];
    let projection = Projection { shape: Shape::Core, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let file = |k: u32| document(k, &format!("m{k}.py"), "python", &format!("# a comment\ndef f{k}(x):\n    return [x for y in x]\n"));
    let (sources, mut grower) = Grower::start(&store, vec![file(1), file(2)], &[], &matchers, &tests, binding, &projection, &HashMap::new()).unwrap();
    // Each source the chunk binds, layered over its values, as the corpus run binds them.
    let values = Arc::new(values::Values::default());
    let src = |name: &str| -> Arc<dyn Source> {
        let (_, s) = sources.iter().find(|(n, _)| n == name).unwrap_or_else(|| panic!("{name} is bound"));
        Arc::new(values::Layered::new(name, Arc::clone(s), Arc::clone(&values)))
    };
    let (within, docof) = (src("within"), src("docof"));
    let before = (within.len(), docof.len());
    // A tape value, as a string annotation is (decision 0431 §8): a guest, so no `Extra` span of its own (a value's
    // spans would be rows of no one relation, and a layered read refuses them).
    let mut value = document(3, "m3.py", "python", "List[int]");
    let whole = Placement::Copied { delta: 0, within: [0, 9] };
    value.guest = Some(Arc::new(Guest { host: 1, file: 1, at: 1 << 32, grammar: "python".to_owned(), embedding: None, role: "annotation".to_owned(), root: 0, place: whole.clone(), in_file: whole, made: Made::Tape { places: Vec::new() } }));
    values.add(&[3], &[1], grower.admit(&store, vec![value], &[], &tests, binding, &projection).unwrap());
    assert!(within.len() > before.0 && docof.len() > before.1, "the value's rows are the chunk's too: {before:?}");
    let solved = within.in_block_whole().expect("within: the axis solved on the host into one relation in its block");
    assert!(solved.rows as usize >= within.len(), "within: every pair, the value's too ({} of {})", solved.rows, within.len());
}

/// Q216 (decision 0353 step 3): where a program reads spans, a node's and a token's places are the `Loc` view's, and
/// no place row is made for them. A line's are its own reads (decision 0724 step 3: `line_number`, `line_document`),
/// by its id, its number in its document: no row of the node places is a line's, and the bound relation is the view's.
#[test]
fn a_span_reader_s_places_are_the_view_s_then_the_spans() {
    let store = ContentStore::open(&temp("span-places")).unwrap();
    let docs = || vec![document(1, "a.py", "python", "x = 1\n# c\ny = 2\n")];
    let projection = |reads: &[&str]| Projection { shape: Shape::Core, reads: Some(reads.iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let places = ["line", "end_line", "col", "docof"];
    let spans = projection(&["node", "line", "end_line", "col", "docof", "source", "src_line", "line_number", "line_document"]);
    let batch = Batch::new(&store, docs(), &spans, &[], &[], false, None, &HashMap::new()).unwrap();
    for (name, _, s) in made_sources(&batch) {
        if places.contains(&name) {
            assert_eq!(s.len(), 0, "{name}: no line's place is a row of it");
        }
    }
    let out = shaped(&store, docs(), &spans).unwrap();
    let views = shaped(&store, docs(), &projection(&["node", "line", "end_line", "col", "docof"])).unwrap();
    let bound = |name: &str| Arc::clone(&out.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("{name} bound")).1);
    for name in places {
        let (whole, view) = (bound(name), Arc::clone(&views.iter().find(|(n, _)| *n == name).unwrap().1));
        assert_eq!(whole.len(), view.len(), "{name}: the view's rows alone");
        assert!((0..view.len()).all(|r| whole.value(r, 0) == view.value(r, 0) && whole.value(r, 1) == view.value(r, 1)), "{name}: the view's rows");
        let node = view.value(0, 0);
        assert_eq!(whole.lookup(0, &[node]).unwrap(), view.lookup(0, &[node]).unwrap(), "{name}: a node's place is the view's");
    }
    let key = bound("docof").value(0, 1);
    let src_line = bound("src_line");
    assert_eq!(src_line.len(), 4, "every line, the empty last one too");
    for r in 0..src_line.len() {
        let (l, sp) = (src_line.value(r, 1), src_line.value(r, 2));
        for (name, want) in [("line_number", l), ("line_document", key)] {
            let s = bound(name);
            let rows = s.lookup(0, &[sp]).unwrap();
            assert_eq!(rows.iter().map(|&row| s.value(row, 1)).collect::<Vec<_>>(), [want], "{name} of line {l}");
        }
    }
}

/// The codes' directory stays readable to the host while the device's wrap of it in place is held (decision 0697,
/// `Shared::wrap_static`): in the binary's read-only text, Metal's wrap left its pages unreadable, and the JIT's view
/// reads faulted on its first word. Its every page read, through a load the compiler keeps.
#[test]
fn the_codes_directory_is_readable_while_the_device_holds_it() {
    let bytes = rerail_tape_format::codes_dir::bytes();
    let before: Vec<u32> = (0..bytes.len()).step_by(4096).map(|i| bytes[i] as u32).collect();
    let Some(shared) = rerail_gpu::shared::get() else { return };
    let held = shared.wrap_static(bytes).unwrap_or_else(|e| panic!("the device's wrap of the codes' directory: {e}"));
    let after: Vec<u32> = (0..bytes.len()).step_by(4096).map(|i| {
        // SAFETY: inside the directory.
        u32::from(unsafe { std::ptr::read_volatile(bytes.as_ptr().add(i)) })
    }).collect();
    assert_eq!(after, before, "the directory's pages, read by the host with the device's wrap held");
    drop(held);
}

/// The codes' directory the binary holds (decision 0697) is each language's codes' kind atom and field atom as its
/// dialect reads them: a kind its name's canonical code's (`Dialect::kind_of_atom`), ERROR its dialect's 0, a field
/// `tag << 16 | field`. Every shipped table with a dialect, every code.
#[test]
fn the_codes_directory_is_the_dialects_atoms() {
    use rerail_tape_format::{CODE_ERROR, codes_dir};
    let mut tags = 0;
    for tag in 0..=u8::MAX {
        let Some(lang) = rerail_tape_format::f16::lang(tag) else {
            assert!(codes_dir::kinds(tag).is_empty() && codes_dir::fields(tag).is_empty(), "tag {tag}: no table, no codes");
            continue;
        };
        let Ok(dialect) = Dialect::new(tag) else { continue };
        let table = lang.table();
        let (kinds, fields) = (codes_dir::kinds(tag), codes_dir::fields(tag));
        assert_eq!((kinds.len(), fields.len()), (table.len(), table.len()), "tag {tag}: a kind and a field a code");
        for c in 0..table.len() as u32 {
            let e = table.entry(c);
            let kind = core::kind_atom(tag, if e.flags & CODE_ERROR != 0 { u16::MAX } else { e.kind });
            assert_eq!(kinds[c as usize], dialect.kind_of_atom(kind), "tag {tag}: code {c}'s kind (kind {}, flags {})", e.kind, e.flags);
            assert_eq!(fields[c as usize], field_atom(tag, e.field), "tag {tag}: code {c}'s field");
        }
        tags += 1;
    }
    assert!(tags >= 20, "the shipped languages' tables: {tags}");
}

/// Decision 0353, step 3 on the CPU (step 1): a batch's views' directory is made with or without a device, and
/// self-relative. Read from its offset in the batch's block, its homes resolved through the host's table of
/// descriptors (decision 0740: a home is its block's descriptor and an offset, never an address), each document's row
/// names that document's entry, its tape's bytes and its lines' words where they lie. The device's address of it is
/// given only where the device reads every home; with no device, the host's, which its join programs read it by.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[test]
fn the_views_directory_is_the_hosts_too() {
    use rerail_clif::view_reads::{ViewDir, ViewDoc, ViewHome, ViewRow};
    let store = ContentStore::open(&temp("views-dir-host")).unwrap();
    let docs: Vec<Document> = (1..=3).map(|k| document(k, &format!("m{k}.py"), "python", &format!("def f{k}(x):\n    return g(x, {k})\n"))).collect();
    let projection = Projection { shape: Shape::Core, reads: Some(["node".to_owned(), "child".to_owned()].into()), ..Projection::core() };
    let batch = Batch::new(&store, docs, &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let views = device_chunk::views_in_place(&batch).expect("a directory, device or not");
    let block = batch.block();
    // SAFETY: the directory, its rows and its homes, in the batch's block, which the batch holds.
    let dir = unsafe { &*block.ptr::<ViewDir>(views.at) };
    assert_eq!(dir.at as usize, views.at, "the directory's own offset");
    assert_eq!(dir.ndocs as usize, batch.docs.len());
    let rows = unsafe { std::slice::from_raw_parts(block.ptr::<ViewRow>(dir.rows as usize), dir.ndocs as usize) };
    let homes = unsafe { std::slice::from_raw_parts(block.ptr::<ViewHome>(dir.homes as usize), dir.nhomes as usize) };
    // A home's host address: its descriptor's word of the host's table, and its offset.
    let host = |h: u32| {
        let (d, off) = rerail_blocks::descriptor::split(homes[h as usize].r);
        assert_ne!(d, 0, "home {h} names a block");
        rerail_blocks::descriptor::host_base(d) + u64::from(off)
    };
    for (row, p) in rows.iter().zip(batch.docs.iter()) {
        let entry = unsafe { &*block.ptr::<ViewDoc>(row.entry as usize) };
        assert_eq!(entry.key, p.key(), "the row's entry is its document's");
        let (bytes, view) = p.facts.tape.as_ref().unwrap().in_place().unwrap();
        assert_eq!(host(row.homes[0]) + u64::from(row.tape), bytes.as_ptr() as u64, "document {}'s tape, where it lies", p.key());
        assert_eq!((row.view.format, row.view.nodes), (view.format, view.nodes));
        assert_eq!(host(row.homes[1]) + u64::from(row.lines), p.facts.lines.index().as_ptr() as u64, "document {}'s line index, in its tape or its own", p.key());
        assert_eq!(host(row.homes[2]) + u64::from(row.source), p.facts.source.as_bytes().as_ptr() as u64, "document {}'s source, where it lies", p.key());
    }
    // The homes its rows name (fixed: a row's tape in `3i`, its lines in `3i + 1`, its source in `3i + 2`), the
    // 16z cache's where it has one, and the codes' directory's. The device reads the directory where it reads every
    // tape and lines; a source it does not read keeps a node's text on the host alone (`ViewsInPlace::sources`).
    assert_eq!(dir.nhomes as usize, 3 * rows.len() + 2, "three homes a row, the cache's and the codes'");
    // The codes' directory's home: the binary's (decision 0697), by its fixed descriptor.
    assert_eq!(host(dir.codes), rerail_tape_format::codes_dir::bytes().as_ptr() as u64, "the codes' home is the binary's directory");
    let reads: Vec<_> = (0..batch.docs.len()).map(|i| batch.docs.reads(i).expect("its row")).collect();
    let all_on_device = crate::code_rule_dsl::tape::placed::device().is_some() && reads.iter().all(|r| r.tape_device && r.lines_device);
    assert_eq!(views.dir.is_some(), all_on_device, "the device's reference only where it reads every tape and lines its rows name");
    // Its nodes' texts are read on the device only where it reaches every source too (`ViewsInPlace::sources`).
    let sources_on_device = all_on_device && reads.iter().all(|r| r.source_device);
    assert_eq!(views.sources, sources_on_device, "the device reads the sources where it reaches every one");
    // The directory's reference (decision 0740), the host's and the device's alike: its block's descriptor, its
    // offset there.
    let (d, off) = rerail_blocks::descriptor::split(views.host.dir);
    assert_eq!(rerail_blocks::descriptor::host_base(d) + u64::from(off), block.base_ptr() as u64 + views.at as u64, "the directory's reference resolves to it");
    assert!(views.dir.is_none_or(|r| r == views.host.dir), "the device names the directory by the host's reference");
}

/// Decision 0353, step 3 on the CPU (step 3): `Viewed` reads each row through its document's directory row
/// (`view_reads::Doc`, the reads written directly in Rust over the batch's entry, tape and lines where they lie).
/// Every view's every row and column read so is the projection's (`Viewed::value_at`), for each format and
/// dialect, in core.rerail's shape and T's, a document of a docstring alone among them; every document's row is
/// read, none refused; and the rows the source answers (`Source::value`, `row_at`) are those.
#[test]
fn the_views_read_through_the_directory_are_the_projections() {
    use crate::code_rule_dsl::lines::{LineTable, Terminators};
    use crate::code_rule_dsl::tape::{Grammar, TapeImage, formats::Format};
    let cases: &[(&str, &str, &str)] = &[
        ("python", "m.py", "import os\nX = 1\n@dec\ndef f(a, b=2):\n    '''doc'''\n    return [x for x in a if x]\n\nclass C(B):\n    def m(self):\n        def inner():\n            pass\n        return inner\n"),
        ("python", "d.py", "\"\"\"only a docstring\"\"\"\n"),
        ("typescript", "k.ts", "import { a } from 'b';\nexport const App = () => 1;\nclass K { x = 1; m(): number { return this.x; } }\nfunction g(n: number) { if (n) { return n; } }\n"),
    ];
    let store = ContentStore::open(&temp("views-read-dir")).unwrap();
    let mut tried = 0usize;
    for format in Format::ALL {
        for shape in [Shape::Core, Shape::T] {
            let docs: Vec<Document> = cases
                .iter()
                .enumerate()
                .map(|(k, &(label, path, source))| {
                    let lang = dialect_by_label(label).unwrap();
                    let grammar = Grammar::new(lang).unwrap();
                    let source = Arc::new(crate::code_rule_dsl::tape::Text::from(source));
                    let image = crate::code_rule_dsl::tape::formats::as_run(format, || TapeImage::parse(&grammar, &source, &|| false).unwrap().unwrap().primary);
                    let lines = Arc::new(LineTable::new(&source, crate::code_rule_dsl::lines::terminators(lang)));
                    let facts = Arc::new(core::from_image(Arc::clone(&source), &grammar, image, lines).unwrap());
                    Document { key: k as u32 + 1, core: format!("/w#core:{path}"), digest: core::digest(&facts), path: path.to_owned(), facts, tape: None, guest: None, module: None, unpackaged: false }
                })
                .collect();
            let projection = Projection { shape, ..Projection::core() };
            let batch = Batch::new(&store, docs, &projection, &[], &[], false, None, &HashMap::new()).unwrap();
            let at = format!("{} {shape:?}", format.name());
            // A node's place is read in its tape's auxiliary index (decision 0656 step 4), which the host's reads read too
            // (`view_reads::Tape::place`): among its named siblings in core.rerail's shape, past the comments in T's.
            let among = if shape == Shape::T { PlaceAmong::PastComments } else { PlaceAmong::Named };
            assert!((0..batch.docs.len()).all(|i| batch.docs.get(i).is_none_or(|p| p.place_kind() == among)), "{at}: the documents' places");
            for (name, row, [want, read, value, whole]) in views_read_both_ways(&batch).unwrap_or_else(|e| panic!("{at}: {e}")) {
                assert_eq!(read, want, "{at} {name}: row {row}, read through the directory");
                assert_eq!(value, want, "{at} {name}: row {row}'s values");
                assert_eq!(whole, want, "{at} {name}: row {row} whole");
                tried += want.len();
            }
        }
    }
    assert!(tried > 1000, "{tried} values read");
}

/// Decision 0353, step 3 on the CPU (step 2): the directory's searches written directly in Rust (`ViewDir::doc_of_row`,
/// `doc_of_key`) answer what their CLIF answers, by the JIT, for every row of every view, every key and a key of
/// none, with a memo of the right document, of a wrong one, and of none. Documents of no rows in a view (a module's
/// docstring alone) are among them.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[test]
fn the_directorys_searches_are_the_jits() {
    use rerail_clif::view_reads::{NO_DOC, VIEWS, ViewDir};
    let store = ContentStore::open(&temp("views-dir-search")).unwrap();
    let mut docs: Vec<Document> = (1..=5).map(|k| document(k * 3, &format!("m{k}.py"), "python", &format!("def f{k}(x):\n    return g(x, {k})\n"))).collect();
    docs.push(document(40, "m40.py", "python", "\"\"\"only a docstring\"\"\"\n"));
    let projection = Projection { shape: Shape::Core, reads: Some(["node".to_owned(), "child".to_owned(), "field".to_owned()].into()), ..Projection::core() };
    let batch = Batch::new(&store, docs, &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let views = device_chunk::views_in_place(&batch).expect("a directory");
    // One directory: the batch's, its search layer's and its reads layer's (no second one made for the device).
    assert_eq!(views.at, batch.docs.dir_at(), "the views' directory is the batch's");
    let jit = rerail_clif::jit::Reads::new();
    type ByRow = extern "C" fn(*const u8, u32, u32, u32) -> u32;
    type ByKey = extern "C" fn(*const u8, u32, u32) -> u32;
    // SAFETY: each read's signature: the descriptor, then its arguments.
    let (by_row, by_key): (ByRow, ByKey) = unsafe { (std::mem::transmute::<*const u8, ByRow>(jit.function("dir_doc_of_row")), std::mem::transmute::<*const u8, ByKey>(jit.function("dir_doc_of_key"))) };
    let d = batch.block().ptr::<u8>(views.at).cast_const();
    // SAFETY: the directory in the batch's block, which the batch holds.
    let dir = unsafe { &*d.cast::<ViewDir>() };
    let rows = unsafe { dir.rows() };
    let n = dir.ndocs;
    assert_eq!(n, 6);
    let mut tried = 0;
    for k in 0..VIEWS.len() as u32 {
        let last = rows.last().map_or(0, |r| r.rows[k as usize]) + 4;
        for r in 0..last {
            for memo in [0, n / 2, n - 1, n, NO_DOC] {
                // SAFETY: as `dir`.
                let host = unsafe { ViewDir::doc_of_row(dir, k, r, memo) };
                assert_eq!(by_row(d, k, r, memo), host, "view {k}, row {r}, memo {memo}");
                let next = rows.get(host as usize + 1).map_or(u32::MAX, |e| e.rows[k as usize]);
                assert!(rows[host as usize].rows[k as usize] <= r && r < next || host + 1 == n, "view {k}, row {r}: document {host}");
                tried += 1;
            }
        }
    }
    for key in 0..45 {
        for memo in [0, 2, n, NO_DOC] {
            // SAFETY: as `dir`.
            let host = unsafe { ViewDir::doc_of_key(dir, key, memo) };
            assert_eq!(by_key(d, key, memo), host, "key {key}, memo {memo}");
            let expect = batch.docs.iter().position(|p| p.key() == key).map_or(NO_DOC, |i| i as u32);
            assert_eq!(host, expect, "key {key}");
            tried += 1;
        }
    }
    assert!(tried > 100);
}

/// Decision 0704: the host's reads of the views in place, the views' one Rust reader (`view_reads::Doc`) over a
/// document found from its directory's row where it lies (`rerail_reads::dir_reads`: its tape, lines,
/// source, 16z cache and codes at their homes), answer what their CLIF answers by the JIT, in each format a tape is made
/// in (16z's read through the directory's shared cache, by both): every column of every row of every view of each
/// document, and each walk (`view_child_first`, `child_next`, `up`, `end`, `number`, `loc_number`, `unit_wrapped`,
/// `unit_step`, `unit_root`) and node read (`kind_flags`, `op_at`, `value`: W's values derived) from every node. The documents
/// include a docstring alone (no rows in some views), a broken one and a TypeScript one; the last document's rows are
/// not bounded by a next one's, so a small one comes last and is not read.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[test]
fn the_join_programs_view_reads_are_the_jits() {
    use crate::code_rule_dsl::tape::formats::{Format, as_run};
    use rerail_clif::view::{F16Z_FORMAT, TapeView};
    use rerail_clif::view_reads::{VIEWS, ViewDir};
    use rerail_reads::dir_reads::{at, block, col, doc, home, row};
    type Row = extern "C" fn(*const u8, *const u8, *const TapeView, *const u8, *const u8, *const u8, u32, u32) -> u64;
    type Walk = extern "C" fn(*const u8, *const u8, *const TapeView, *const u8, *const u8, *const u8, u32) -> u32;
    let jit = rerail_clif::jit::Reads::new();
    // SAFETY: each read's signature: the entry, the tape's base, its view, its 16z cache, the lines' base, the codes'
    // directory, then its arguments.
    // A token's `Loc` views (`view_tok_*`, slots 13 to 16) are read by the node's (`view_loc_*`): a row is its position
    // (decision 0724 §3), so the JIT has no reads of their own.
    let rows: Vec<Row> = VIEWS.iter().map(|name| unsafe { std::mem::transmute::<*const u8, Row>(jit.function(&name.replace("view_tok_", "view_loc_"))) }).collect();
    type Walk2 = extern "C" fn(*const u8, *const u8, *const TapeView, *const u8, *const u8, *const u8, u32, u32) -> u32;
    // SAFETY: as `walks`', of two arguments.
    let op_at = unsafe { std::mem::transmute::<*const u8, Walk2>(jit.function("view_op_at")) };
    let walks: [Walk; 11] = ["view_child_first", "view_child_next", "view_up", "view_end", "view_number", "view_loc_number", "view_unit_wrapped", "view_unit_step", "view_unit_root", "view_kind_flags", "view_value"].map(|name| unsafe { std::mem::transmute::<*const u8, Walk>(jit.function(name)) });
    let python = |k: u32| format!("import os\n@dec\ndef f{k}(a, b=2):\n    '''doc'''\n    return [x for x in a if g(x, {k})]\n\nclass C(B):\n    def m(self):\n        return self.x\n");
    let (mut tried, mut valued) = (0usize, 0usize);
    // W's values derived (`rr_value_req`): each document's values run (`ViewDoc::values`), which `view_value` reads.
    let projection = Projection { derived: [VALUE_REQ.to_owned()].into_iter().collect(), ..Projection::core() };
    for format in Format::ALL {
        as_run(format, || {
            let store = ContentStore::open(&temp(&format!("join-reads-{}", format.name()))).unwrap();
            let mut docs: Vec<Document> = (1..=3).map(|k| document(k * 3, &format!("m{k}.py"), "python", &python(k))).collect();
            docs.push(document(20, "only.py", "python", "\"\"\"only a docstring\"\"\"\n"));
            docs.push(document(21, "broken.py", "python", "def f(a, b:\n    return [a for\n"));
            docs.push(document(22, "k.ts", "typescript", "import { a } from 'b';\nexport const App = () => 1;\nclass K { x = 1; m(): number { return this.x; } }\n"));
            docs.push(document(40, "last.py", "python", "x = 1\n"));
            let batch = Batch::new(&store, docs, &projection, &[], &[], false, None, &HashMap::new()).unwrap();
            // Its documents' values in its entries, as a reader of them on the host asks (a device's directory makes
            // them itself).
            let views = device_chunk::views_valued(&batch).expect("a directory");
            let d = batch.block().ptr::<ViewDir>(views.at).cast_const();
            // SAFETY: the directory in the batch's block, which the batch holds; its documents' tapes and lines.
            let dir = unsafe { &*d };
            let firsts = unsafe { dir.rows() };
            for m in 0..dir.ndocs - 1 {
                // SAFETY: the directory's document `m`, its homes' bytes where they lie.
                // The homes through the host's table of descriptors (decision 0740), as a host executor reads them.
                let hb = rerail_blocks::descriptor::host_table().cast::<*mut u8>();
                let (doc, e, t, v, l, c) = unsafe {
                    let w = row(d, m);
                    (doc(hb, d, m), block(d).add(w.entry as usize), home(hb, d, w.homes[0], u64::from(w.tape)), w.view, home(hb, d, w.homes[1], u64::from(w.lines)), home(hb, d, dir.codes, 0))
                };
                // The JIT's 16z reads take the directory's cache by its first byte, at its host address.
                // SAFETY: the directory's cache home.
                let zc = if dir.cache != 0 && v.format == F16Z_FORMAT { unsafe { home(hb, d, dir.cache - 1, 0) } } else { std::ptr::null() };
                let v = &raw const v;
                let place = format!("{} document {m}", format.name());
                for k in 0..VIEWS.len() {
                    let n = firsts[m as usize + 1].rows[k] - firsts[m as usize].rows[k];
                    let cols = [5, 3, 3, 3, 2, 2, 2, 2, 2, 4, 2, 2, 2, 2, 2, 2, 2, 3, 2, 2, 2][k];
                    for r in 0..n {
                        let found = at(doc.clone(), k as u32, r);
                        for col in 0..cols {
                            assert_eq!(found.col(col), rows[k](e, t, v, zc, l, c, r, col), "{place}: {} row {r} column {col}", VIEWS[k]);
                            tried += 1;
                        }
                    }
                    // Its rows read in order through one document's reads (an index's key pass: each row's node the
                    // walk's next, `Numbering::nodes_at`), from each first row the walk may start at: each as a
                    // document's reads made for it alone find it.
                    for from in [0, n / 3, n.saturating_sub(1)].into_iter().filter(|&f| f < n) {
                        let (walked, mut units) = (doc.clone(), rerail_clif::units::UnitWalk::new());
                        for r in from..n {
                            for c in 0..cols {
                                assert_eq!(col(&walked, &mut units, k as u32, r, c), at(doc.clone(), k as u32, r).col(c), "{place}: {} row {r} column {c}, walked from {from}", VIEWS[k]);
                                tried += 1;
                            }
                        }
                    }
                }
                // Each `Loc` row's id (`docof`'s, view 8) read back to its position (`view_loc_number`), the JIT's;
                // and ids of none.
                let locs = firsts[m as usize + 1].rows[8] - firsts[m as usize].rows[8];
                for r in 0..locs {
                    // `docof`'s id column (0): the position's id (`Doc::loc_id`), a cell where the batch's are based: its
                    // tape position is its page's (`ViewDir::pos_of_cell`, decision 0724 §9).
                    // SAFETY: the directory, and a cell of its document `m`.
                    let low = unsafe { ViewDir::pos_of_cell(d, doc.loc_id(r)) };
                    for q in [low, low ^ 1, u32::MAX - 1, 0x7fff_0000] {
                        assert_eq!(doc.loc_number(q), walks[5](e, t, v, zc, l, c, q), "{place}: loc_number {q:#x}");
                    }
                    assert_eq!(doc.loc_number(low), r, "{place}: loc_number of docof row {r}'s id {low:#x}");
                    tried += 1;
                }
                let nodes = doc.entry.nodes;
                for x in 0..nodes {
                    assert_eq!(doc.child_first(x), walks[0](e, t, v, zc, l, c, x), "{place}: child_first {x}");
                    if x + 1 < nodes {
                        assert_eq!(doc.child_next(x), walks[1](e, t, v, zc, l, c, x), "{place}: child_next {x}");
                    }
                    assert_eq!(doc.up(x), walks[2](e, t, v, zc, l, c, x), "{place}: up {x}");
                    assert_eq!(doc.end(x), walks[3](e, t, v, zc, l, c, x), "{place}: end {x}");
                    // A unit's walk's steps (`by_unit`; the documents hold decorated definitions).
                    assert_eq!(doc.unit_wrapped(x), walks[6](e, t, v, zc, l, c, x), "{place}: unit_wrapped {x}");
                    assert_eq!(doc.unit_step(x), walks[7](e, t, v, zc, l, c, x), "{place}: unit_step {x}");
                    assert_eq!(doc.unit_root(x), walks[8](e, t, v, zc, l, c, x), "{place}: unit_root {x}");
                    // Its kind's flags (`@rr_node_name`'s test of its kind on the device).
                    assert_eq!(doc.kind_flags(x), walks[9](e, t, v, zc, l, c, x), "{place}: kind_flags {x}");
                    // Its operators at each place and past them (`@rr_node_op_at`'s on the device).
                    for i in 0..3 {
                        assert_eq!(doc.op_at(x, i), op_at(e, t, v, zc, l, c, x, i), "{place}: op_at {x} {i}");
                    }
                    // Its value's atom (`@rr_node_value`'s on the device).
                    assert_eq!(doc.value(x), walks[10](e, t, v, zc, l, c, x), "{place}: value {x}");
                    valued += usize::from(doc.value(x) < rerail_clif::view_reads::VALUE_UNHELD);
                    let low = doc.node_id(x) as u32;
                    for q in [low, low ^ 1, low.wrapping_add(nodes), u32::MAX - 1] {
                        assert_eq!(doc.number(q), walks[4](e, t, v, zc, l, c, q), "{place}: number {q:#x}");
                    }
                    tried += 1;
                }
            }
        });
    }
    assert!(tried > 1000, "{tried} reads");
    assert!(valued > 0, "the documents' values are read");
}

/// Plan "Chunk node numbers", step 1: a growth's ids. Each document takes whole pages of 32-bit ids when it is first
/// made in the growth, in its role's region (files from 0, code guests from 2^30, hidden documents from 1.5 × 2^30)
/// and in making order, and its later spans one run more; every id's document and local id come back from its page,
/// on the host and by the JIT (`dir_doc_of_id`, `dir_local_of_id`), through each directory that holds it: the
/// chunk's first batch, the batch a round grew it into (its documents in key order, so a document's place moves),
/// and the layered directory with a tape value admitted (`views_over`). A row is the document's number less the
/// directory's first, the same in each: one load from the page. An id handed out in the first round is the same id
/// in the second. The directory's searches by row and by key (`dir_doc_of_row`, `dir_doc_of_key`) are the JIT's
/// too on the grown and the layered directories, where a document's row is not its place in their order.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[test]
fn an_ids_document_and_local_id_come_back_in_every_role_and_round() {
    use crate::code_rule_dsl::facts::nearest::Binding;
    use rerail_clif::view_reads::{NO_DOC, PAGE, PAGE_BITS, ROLE_PAGES, VIEWS, ViewDir};
    let store = ContentStore::open(&temp("chunk-ids")).unwrap();
    let tests = Arc::new(crate::code_rule_dsl::logic::strings::Vocabulary::default());
    let projection = Projection::core();
    let file = |k: u32, p: &str| document(k, p, "python", &format!("def f(x):\n    return g(x, {k})\n\nclass C:\n    pass\n"));
    let (guest, hidden) = (GUEST_KEYS + 2, HIDDEN_KEYS + 5);
    let (_, mut grower) = Grower::start(&store, vec![file(3, "a.py"), file(9, "b.py"), file(guest, "g.py")], &[], &Matchers::default(), &tests, Binding::Cpu, &projection, &HashMap::new()).unwrap();
    let first = Arc::clone(grower.batch().expect("a batch"));
    let jit = rerail_clif::jit::Reads::new();
    type OfId = extern "C" fn(*const u8, u32) -> u32;
    // SAFETY: each read's signature: the descriptor (a directory), then the id.
    let (doc_of, local_of): (OfId, OfId) = unsafe { (std::mem::transmute::<*const u8, OfId>(jit.function("dir_doc_of_id")), std::mem::transmute::<*const u8, OfId>(jit.function("dir_local_of_id"))) };
    type ByRow = extern "C" fn(*const u8, u32, u32, u32) -> u32;
    type ByKey = extern "C" fn(*const u8, u32, u32) -> u32;
    // SAFETY: each read's signature: the descriptor, then its arguments.
    let (by_row, by_key): (ByRow, ByKey) = unsafe { (std::mem::transmute::<*const u8, ByRow>(jit.function("dir_doc_of_row")), std::mem::transmute::<*const u8, ByKey>(jit.function("dir_doc_of_key"))) };
    // The searches of directory `d` (its first rows counted), the host's and the JIT's, over every row of the
    // node and child views and every key: the row found holds the view's row, and is the key's.
    let searched = |d: *const ViewDir, keys: &[(u32, u32)], at: &str| {
        // SAFETY: the directory in its batch's block, which the test holds, its first rows counted.
        let (n, span, ends) = unsafe { ((*d).ndocs, (*d).span, (*d).ends) };
        for k in 0..2u32.min(VIEWS.len() as u32) {
            for r in 0..ends[k as usize] {
                for memo in [0, span / 2, span.saturating_sub(1), span, NO_DOC] {
                    // SAFETY: as above.
                    let host = unsafe { ViewDir::doc_of_row(d, k, r, memo) };
                    assert_eq!(by_row(d.cast(), k, r, memo), host, "{at}: view {k}, row {r}, memo {memo}");
                    // SAFETY: as above; the row found one of its documents'.
                    let (place, from) = unsafe { (ViewDir::at_of(d, host), ViewDir::first_of(d, k as usize, ViewDir::at_of(d, host))) };
                    // SAFETY: as above.
                    let to = unsafe { ViewDir::first_of(d, k as usize, place + 1) };
                    assert!(place < n && from <= r && r < to, "{at}: view {k}, row {r}: row {host}, place {place}, rows {from}..{to}");
                }
            }
        }
        for &(key, row) in keys {
            for memo in [0, row, span, NO_DOC] {
                // SAFETY: as above.
                let host = unsafe { ViewDir::doc_of_key(d, key, memo) };
                assert_eq!((by_key(d.cast(), key, memo), host), (row, row), "{at}: key {key}, memo {memo}");
            }
        }
    };
    // Every id of `ids` (first id, first local id, how many) comes back as document `row` through directory `d`.
    let mut tried = 0usize;
    let mut check = |d: *const ViewDir, row: u32, (id, local, n): (u32, u32, u32), at: &str| {
        for k in 0..n {
            // SAFETY: the directory in its batch's block, which the test holds; each id handed out.
            let (doc, loc) = unsafe { (ViewDir::doc_of_id(d, id + k), ViewDir::local_of_id(d, id + k)) };
            assert_eq!((doc, loc), (row, local + k), "{at}: id {:#x}", id + k);
            assert_eq!((doc_of(d.cast(), id + k), local_of(d.cast(), id + k)), (doc, loc), "{at}: id {:#x} by the JIT", id + k);
            tried += 1;
        }
    };
    let ids_of = |docs: &made::Docs, i: usize| {
        let p = docs.get(i).expect("a document");
        p.locs() + p.f().lines.count() as u32 + 1
    };
    let docs = &first.docs;
    let row = |docs: &made::Docs, key: u32| docs.position(key).expect("a document of the key");
    // Made in reverse key order: the guest, then b.py, then a.py.
    let (a, b, g) = (row(docs, 3), row(docs, 9), row(docs, guest));
    for i in [g, b, a] {
        docs.get(i);
    }
    let base = |docs: &made::Docs, i: usize| docs.base(i).expect("room in its region");
    let pages = |n: u32| n.div_ceil(PAGE) * PAGE;
    assert_eq!(base(docs, b), 0, "b.py, made first of the files, takes the files' first page");
    assert_eq!(base(docs, a), pages(ids_of(docs, b)), "a.py's pages follow b.py's");
    assert_eq!(base(docs, g), ROLE_PAGES[1] << PAGE_BITS, "the guest takes the guests' first page");
    // Later spans: one run more, past the pages taken since, its local ids past the document's first.
    let later = docs.later_ids(a, 5000).expect("room");
    assert_eq!(later, (pages(ids_of(docs, b)) + pages(ids_of(docs, a)), ids_of(docs, a)), "a.py's later spans");
    assert_eq!(docs.later_ids(a, 7), Some(later), "taken once");
    let held: Vec<(u32, [(u32, u32, u32); 2])> = [a, b, g]
        .into_iter()
        .map(|i| (docs.key(i), [(base(docs, i), 0, ids_of(docs, i)), if i == a { (later.0, later.1, 5000) } else { (0, 0, 0) }]))
        .collect();
    // A document's row in any directory of the growth: its number less the directory's first.
    // SAFETY: each directory in the chunk's block, which the test holds.
    let row_in = |d: *const ViewDir, docs: &made::Docs, key: u32| docs.number(row(docs, key)) - unsafe { (*d).first };
    for &(key, runs) in &held {
        assert_eq!(docs.row(row(docs, key)), row_in(docs.dir(), docs, key), "key {key}: its row is its number");
        for run in runs {
            check(docs.dir(), row_in(docs.dir(), docs, key), run, "the first batch");
        }
    }
    // A round grows the batch: c.py's row comes between a.py's and b.py's, and every id stays.
    grower.grow(&store, vec![file(5, "c.py")], &[], &tests, Binding::Cpu, &projection).unwrap();
    let second = Arc::clone(grower.batch().expect("a batch"));
    assert!(Arc::ptr_eq(second.docs.ids(), first.docs.ids()), "one growth, one numbering");
    let c = row(&second.docs, 5);
    second.docs.get(c);
    assert_eq!(base(&second.docs, c), pages(ids_of(docs, b)) + pages(ids_of(docs, a)) + pages(5000), "c.py's pages follow the later spans'");
    let sd = second.docs.dir();
    assert_eq!(c, 1, "c.py is second by key");
    assert_ne!(second.docs.row(c), c as u32, "c.py's row is its number, not its place");
    for &(key, runs) in &held {
        let i = row(&second.docs, key);
        assert_eq!(base(&second.docs, i), runs[0].0, "key {key}: its ids in the second round");
        assert_eq!(row_in(sd, &second.docs, key), row_in(docs.dir(), docs, key), "key {key}: its row in the second round");
        for run in runs {
            check(sd, row_in(sd, &second.docs, key), run, "the grown batch");
        }
    }
    check(sd, row_in(sd, &second.docs, 5), (base(&second.docs, c), 0, ids_of(&second.docs, c)), "the grown batch, c.py");
    // Its first rows counted, its rows' reads written (the views' directory, device or not).
    device_chunk::views_in_place(&second).expect("the grown batch's directory");
    let keys_of = |d: *const ViewDir, docs: &[&made::Docs]| -> Vec<(u32, u32)> {
        let mut keys: Vec<(u32, u32)> = docs.iter().flat_map(|docs| docs.keys().map(|k| (k, row_in(d, docs, k))).collect::<Vec<_>>()).collect();
        keys.extend([(0, NO_DOC), (4, NO_DOC), (u32::MAX - 1, NO_DOC)]);
        keys
    };
    searched(sd, &keys_of(sd, &[&second.docs]), "the grown batch");
    // A tape value admitted: a hidden document, numbered in the chunk's growth.
    let admitted = grower.admit(&store, vec![file(hidden, "v.py")], &[], &tests, Binding::Cpu, &projection).unwrap();
    let value = admitted.iter().find_map(|(_, s)| s.python_batch()).expect("the value's batch");
    assert!(Arc::ptr_eq(value.docs.ids(), first.docs.ids()), "the value is numbered in the chunk's growth");
    value.docs.get(0);
    let v = base(&value.docs, 0);
    assert_eq!(v, ROLE_PAGES[2] << PAGE_BITS, "the value takes the hidden documents' first page");
    check(value.docs.dir(), 0, (v, 0, ids_of(&value.docs, 0)), "the value's batch: its row 0, its number its first");
    // SAFETY: the value's directory, in the chunk's block: none of its rows is a chunk's file.
    assert_eq!(unsafe { ViewDir::doc_of_id(value.docs.dir(), base(&second.docs, c)) }, NO_DOC, "c.py is no row of the value's batch");
    let layered = device_chunk::views_over(&second, std::slice::from_ref(&value)).expect("a layered directory");
    let ld = second.block().ptr::<ViewDir>(layered.at).cast_const();
    // SAFETY: the layered directory, in the chunk's block.
    assert_eq!(unsafe { ((*ld).first, (*ld).span) }, (0, 5), "the layered directory's rows: the growth's five numbers");
    check(ld, row_in(ld, &value.docs, hidden), (v, 0, ids_of(&value.docs, 0)), "the layered directory, the value");
    for &(key, runs) in &held {
        assert_eq!(row_in(ld, &second.docs, key), row_in(sd, &second.docs, key), "key {key}: its row in the layered directory");
        for run in runs {
            check(ld, row_in(ld, &second.docs, key), run, "the layered directory");
        }
    }
    searched(ld, &keys_of(ld, &[&second.docs, &value.docs]), "the layered directory");
    assert!(tried > 5000, "{tried} ids");
}

/// Decision 0724 §9: a node's cell is its document's base in the growth and its tape position, 32 bits. Every tape
/// position of every document (two files and a code guest, each in its role's region) comes back as its document
/// and position from its cell (`Docs::of_cell`, the cell's page), and a value in no page taken is no cell.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[test]
fn a_node_cell_is_its_documents_base_and_tape_position() {
    use crate::code_rule_dsl::facts::nearest::Binding;
    let store = ContentStore::open(&temp("node-cells")).unwrap();
    let tests = Arc::new(crate::code_rule_dsl::logic::strings::Vocabulary::default());
    let projection = Projection::core();
    let file = |k: u32, p: &str| document(k, p, "python", &format!("def f(x):\n    return g(x, {k})\n\nclass C:\n    pass\n"));
    let (_, grower) = Grower::start(&store, vec![file(3, "a.py"), file(9, "b.py"), file(GUEST_KEYS + 2, "g.py")], &[], &Matchers::default(), &tests, Binding::Cpu, &projection, &HashMap::new()).unwrap();
    let batch = grower.batch().expect("a batch");
    use rerail_clif::view_reads::{NO_DOC, ViewDir};
    let dir = batch.docs.dir();
    let jit = rerail_clif::jit::Reads::new();
    type OfCell = extern "C" fn(*const u8, i64, u32) -> u32;
    type PosOfCell = extern "C" fn(*const u8, i64) -> u32;
    // SAFETY: each read's signature: the descriptor (a directory), then its arguments.
    let (of_cell, pos_of_cell): (OfCell, PosOfCell) = unsafe { (std::mem::transmute::<*const u8, OfCell>(jit.function("dir_doc_of_cell")), std::mem::transmute::<*const u8, PosOfCell>(jit.function("dir_pos_of_cell"))) };
    let mut cells = BTreeSet::new();
    for i in 0..batch.docs.len() {
        let n = batch.docs[i].f().len() as u32;
        assert!(n > 0, "document {i} has a tape");
        for x in 0..n {
            let c = batch.docs.node_cell(i, x).expect("its ids taken");
            assert!((0..1i64 << 32).contains(&c), "a cell is 32 bits: {c:#x}");
            assert_eq!(batch.docs.of_cell(c as u32), Some((i, x)), "document {i}, position {x}, cell {c:#x}");
            assert!(cells.insert(c), "cell {c:#x} is one node's");
            // Its row and position in the directory, the host's and the JIT's, of the cell and of its keyed form.
            let keyed = rerail_blocks::located::Located::new(batch.docs.key(i), x).0;
            for v in [c, keyed] {
                // SAFETY: the batch's directory in its block, which the test holds; its pages written.
                let (row, pos) = unsafe { (ViewDir::doc_of_cell(dir, v, NO_DOC), ViewDir::pos_of_cell(dir, v)) };
                assert_eq!((of_cell(dir.cast(), v, NO_DOC), pos_of_cell(dir.cast(), v)), (row, pos), "the JIT's, cell {v:#x}");
                // SAFETY: as above, the row one of the directory's.
                assert_eq!((unsafe { ViewDir::at_of(dir, row) } as usize, pos), (i, x), "document {i}, position {x}, cell {v:#x}");
            }
        }
    }
    // The guest's cells are in the guests' region, the files' below it.
    let guest = batch.docs.position(GUEST_KEYS + 2).expect("the guest");
    assert!(batch.docs.node_cell(guest, 0).unwrap() >= 1 << 30);
    assert!(batch.docs.node_cell(0, 0).unwrap() < 1 << 30);
    for v in [(1u32 << 30) - 1, (1 << 30) + (1 << 28), u32::MAX] {
        assert_eq!(batch.docs.of_cell(v), None, "{v:#x} is in no page taken");
        assert_eq!(of_cell(dir.cast(), i64::from(v), NO_DOC), NO_DOC, "the JIT's: {v:#x} is in no page taken");
    }
}

/// Decision 0353, step 3 on the CPU (step 2): the directory's searches in the kernels (`clif_dir_doc_of_row`,
/// `clif_dir_doc_of_key`, the UKL of their CLIF), over the directory where it lies in its batch's block, answer what
/// the host's answer: every row of every view, every key and keys of none, with each memo. The kernel is UKL, on the
/// process's device (decision 0440 step C).
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
#[test]
fn the_kernels_directory_searches_are_the_hosts() {
    use rerail_clif::view_reads::{NO_DOC, VIEWS, ViewDir};
    use rerail_gpu::device::ComputeQueue;
    use rerail_gpu::kernels::{alloc, launch, read};
    let Some(shared) = rerail_gpu::shared::get() else { return };
    /// A probe's arguments, each search's: the directory's offset in its block, then (view or key, row, memo) by
    /// thread.
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DirP {
        d: u64,
        n: u32,
        pad: u32,
    }
    rerail_gpu::pod_struct!(DirP { d, n, pad });
    const KERNEL: &str = r#"
typedef struct DirP { uint64_t d; uint32_t n; uint32_t pad; } DirP;
UKL_REFLECT_STRUCT(DirP, d, n, pad)
UKL_DEFINE_KERNEL(syntax_tests, dir_probe, ROBUFFER, uint8_t, b, "[block]", ARGS, DirP, p, , ROBUFFER, uint32_t, ask, "[n * 4]",
                  RWBUFFER, uint32_t, out, "[n]", GID0, uint32_t, x, )
{
    if (x >= p.n) return;
    UKL_GLOBAL const uint32_t* a = ask + x * 4u;
    out[x] = a[0] == 0u ? clif_dir_doc_of_row(b, p.d, a[1], a[2], a[3]) : clif_dir_doc_of_key(b, p.d, a[1], a[3]);
}
"#;
    let store = ContentStore::open(&temp("views-dir-kernel")).unwrap();
    let mut docs: Vec<Document> = (1..=5).map(|k| document(k * 3, &format!("m{k}.py"), "python", &format!("def f{k}(x):\n    return g(x, {k})\n"))).collect();
    docs.push(document(40, "m40.py", "python", "\"\"\"only a docstring\"\"\"\n"));
    let projection = Projection { shape: Shape::Core, reads: Some(["node".to_owned(), "child".to_owned(), "field".to_owned()].into()), ..Projection::core() };
    let batch = Batch::new(&store, docs, &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let views = device_chunk::views_in_place(&batch).expect("a directory");
    // SAFETY: the directory in the batch's block, which the batch holds.
    let dir = unsafe { &*batch.block().ptr::<ViewDir>(views.at) };
    let rows = unsafe { dir.rows() };
    let n = dir.ndocs;
    let mut asks: Vec<[u32; 4]> = Vec::new();
    for k in 0..VIEWS.len() as u32 {
        for r in 0..rows.last().map_or(0, |e| e.rows[k as usize]) + 4 {
            for memo in [0, n / 2, n - 1, n, NO_DOC] {
                asks.push([0, k, r, memo]);
            }
        }
    }
    for key in 0..45 {
        for memo in [0, 2, n, NO_DOC] {
            asks.push([1, key, 0, memo]);
        }
    }
    // SAFETY: as `dir`.
    let want: Vec<u32> = asks.iter().map(|&[op, a, r, memo]| unsafe { if op == 0 { ViewDir::doc_of_row(dir, a, r, memo) } else { ViewDir::doc_of_key(dir, a, memo) } }).collect();
    let source = format!("#include <ukl/backend.h>\n#include <ukl/reads/relation.h>\n{KERNEL}");
    let program = rerail_gpu::kernels::program("dir_probe.uglykl", Box::leak(source.into_boxed_str())).unwrap_or_else(|e| panic!("the directory's searches compile: {e}"));
    let probe = program.function("dir_probe").unwrap();
    let m = asks.len() as u32;
    let flat: Vec<u32> = asks.iter().flatten().copied().collect();
    let ask = rerail_gpu::kernels::buffer_of(&flat).unwrap();
    let out = alloc::<u32>(asks.len()).unwrap();
    let mut q = ComputeQueue::new(&shared.queue);
    launch(&q, probe)
        .buffer("b", &batch.block().device_buffer(&shared.device).unwrap())
        .value("p", &DirP { d: views.at as u64, n: m, pad: 0 })
        .buffer("ask", &ask)
        .buffer("out", &out)
        .run(&[(u64::from(m)).div_ceil(64)], &[64])
        .unwrap_or_else(|e| panic!("{e}"));
    q.flush().await_().unwrap();
    let got: Vec<u32> = read(&out, asks.len());
    for (i, (g, w)) in got.iter().zip(&want).enumerate() {
        assert_eq!(g, w, "ask {:?}", asks[i]);
    }
    assert!(m > 100);
}

/// The cost of projecting a corpus's documents with `text` read and without (decision 0656 step 4): the identity maps'
/// walk marks the nodes with text. `RERAIL_BENCH_DIR`: a directory of Python files (the first `RERAIL_BENCH_FILES`,
/// default 300). Prints each projection's time, best of five.
#[test]
#[ignore = "a measurement: RERAIL_BENCH_DIR"]
fn bench_projections_with_and_without_text() {
    let Some(dir) = std::env::var_os("RERAIL_BENCH_DIR") else { return };
    let n: usize = std::env::var("RERAIL_BENCH_FILES").ok().and_then(|v| v.parse().ok()).unwrap_or(300);
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut stack = vec![PathBuf::from(dir)];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        let mut es: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
        es.sort();
        for p in es {
            if p.is_dir() && !p.ends_with(".git") {
                stack.push(p);
            } else if p.extension().is_some_and(|e| e == "py") {
                paths.push(p);
            }
        }
    }
    paths.truncate(n);
    let sources: Vec<(String, String)> = paths.iter().filter_map(|p| Some((p.display().to_string(), std::fs::read_to_string(p).ok()?))).collect();
    let build = || -> Vec<Document> { sources.iter().enumerate().map(|(k, (p, s))| document(k as u32 + 1, p, "python", s)).collect() };
    // `RERAIL_BENCH_BUILD=1`: the documents built alone (parse, tape and its auxiliary index), `rounds` times.
    if std::env::var_os("RERAIL_BENCH_BUILD").is_some() {
        let rounds: usize = std::env::var("RERAIL_BENCH_ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(5);
        let mut best = f64::MAX;
        for _ in 0..rounds {
            let t = std::time::Instant::now();
            assert_eq!(build().len(), sources.len());
            best = best.min(t.elapsed().as_secs_f64());
        }
        eprintln!("bench: {} documents built in {:.1} ms (best of {rounds})", sources.len(), best * 1e3);
        return;
    }
    let docs = build();
    let store = ContentStore::open(&temp("bench-text")).unwrap();
    // `RERAIL_BENCH_READS` (a comma list) and `RERAIL_BENCH_ROUNDS`: one projection, many rounds (to sample).
    let only: Option<Vec<String>> = std::env::var("RERAIL_BENCH_READS").ok().map(|v| v.split(',').map(str::to_owned).collect());
    let rounds: usize = std::env::var("RERAIL_BENCH_ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(5);
    let all: Vec<Vec<String>> = match only {
        Some(r) => vec![r],
        None => [&["op"][..], &["text"][..], &["text", "op"][..]].iter().map(|r| r.iter().map(|s| (*s).to_owned()).collect()).collect(),
    };
    for reads in &all {
        let projection = Projection { shape: Shape::Core, reads: Some(reads.iter().cloned().collect()), ..Projection::core() };
        let mut best = f64::MAX;
        for _ in 0..rounds {
            let batch = Batch::new(&store, docs.clone(), &projection, &[], &[], false, None, &HashMap::new()).unwrap();
            let t = std::time::Instant::now();
            let counts = batch.view_counts();
            best = best.min(t.elapsed().as_secs_f64());
            assert_eq!(counts.len(), docs.len());
        }
        eprintln!("bench: reads {reads:?}: {} documents projected in {:.1} ms (best of 5)", docs.len(), best * 1e3);
    }
}

/// The tape's answers `tape_rows` serves are the rows `core_rr` and `tree` made (their making kept here as the
/// reference): `rr_token_named` and the four token neighbours, read row by row, walked, and looked up by their own
/// column (and `rr_token_named` by its parent), with no group of the batch made.
#[test]
fn tape_row_views_hold_the_rows_their_makers_made() {
    use super::ranks::Item;
    use super::tape_rows::{DIGEST, NAMED, STRUCTURAL, TOKENS, VISIT};
    let store = ContentStore::open(&temp("tape-rows")).unwrap();
    let docs: Vec<Document> = vec![
        document(1, "m.py", "python", "# top\nimport os.path as p\ndef f(a, b):  # tail\n    \"\"\"d\"\"\"\n    x = a not in b\n    g(*a, f\"v{a}w\", 0xff)\n    return x\n"),
        document(2, "bad.py", "python", "x = (\n"),
        document(3, "e.py", "python", ""),
        document(4, "w.py", "python", &format!("v = [{}]\n", (0..90).map(|i| i.to_string()).collect::<Vec<_>>().join(", "))),
    ];
    // The views read as a program reads them: the token order is marked where one of its relations is (`tokens::VIEWS`).
    let reads = ["node", "text"].into_iter().chain([NAMED, DIGEST, VISIT]).chain(TOKENS).chain(STRUCTURAL);
    let projection = Projection { shape: Shape::Core, reads: Some(reads.map(str::to_owned).collect()), ..Projection::core() };
    let batch = Batch::new(&store, docs, &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let views: HashMap<&str, Arc<dyn Source>> = views(&batch).into_iter().collect();
    // The makers' rows.
    let mut want: HashMap<&str, BTreeSet<Vec<i64>>> = HashMap::new();
    for d in 0..batch.docs.len() {
        let p = &batch.docs[d];
        let f = p.f();
        for (_, id, n) in p.node_ids() {
            for (i, &c) in f.children(id).iter().enumerate() {
                let at = p.local_of_node(c);
                if f.named(c) && at != core::NONE {
                    want.entry(NAMED).or_default().insert(vec![n, i as i64, p.global(at), i64::from(f.start(c)), i64::from(f.end(c))]);
                }
            }
        }
        // The gaps, by each node's parent (`Facts::parent`, a search of the tape), not a walk of the children: a
        // node's whose parent is a node of the projection, and the root's, to the source's edges.
        let between = |a: u32, b: u32| if a < b { &p.facts.source[a as usize..b as usize] } else { "" };
        for (_, x, n) in p.node_ids() {
            let (before, after) = match f.parent(x) {
                None if x == 0 => (between(0, f.start(0)), between(f.end(0), p.facts.source.len() as u32)),
                Some(q) if p.local_of_node(q) != core::NONE => {
                    let ch = f.children(q);
                    let k = ch.iter().position(|&c| c == x).expect("a child of its parent");
                    let a = if k == 0 { f.start(q) } else { f.end(ch[k - 1]) };
                    let b = ch.get(k + 1).map_or(f.end(q), |&d| f.start(d));
                    (between(a, f.start(x)), between(f.end(x), b))
                }
                _ => continue,
            };
            let atoms = store.intern_atoms(&[before, after]).unwrap();
            want.entry(STRUCTURAL[0]).or_default().insert(vec![n, i64::from(atoms[0])]);
            want.entry(STRUCTURAL[1]).or_default().insert(vec![n, i64::from(atoms[1])]);
        }
        let Some(dialect) = batch.dialects.get(p.tag()) else { continue };
        // Every node's digest (`core_rr::digests`, by tape node) and key in CPython's visit order (`tree::visit_order`,
        // keyed by granule run: `tree::keys_by_run`).
        if !batch.docs.withheld(d) {
            let (hash, _) = super::core_rr::digests(f, dialect, true, false);
            for (_, id, n) in p.node_ids() {
                want.entry(DIGEST).or_default().insert(vec![n, super::core_rr::digest_value(&hash[id as usize])]);
            }
            let (mut order, mut keys) = (Vec::new(), vec![u32::MAX; p.len() as usize]);
            super::tree::visit_order(p, dialect, true, &mut |l, i| {
                keys[l as usize] = i;
                order.push(l);
            });
            super::tree::keys_by_run(&order, |l| (p.global(l) as u32) >> rerail_clif::ids::INDEX_BITS, &mut keys);
            for &l in &order {
                want.entry(VISIT).or_default().insert(vec![p.global(l), i64::from(keys[l as usize])]);
            }
        }
        let mut toks: Vec<(u32, u32, i64)> = p
            .node_ids()
            .filter_map(|(_, id, n)| {
                let [a, b] = [f.start(id), f.end(id)];
                (f.children(id).is_empty() && b > a && !core_rr::is_comment(dialect.name(f, id))).then_some((a, b, n))
            })
            .collect();
        toks.extend(p.token_ids().map(|(l, _, n)| {
            let [a, b] = p.span(l);
            (a, b, n)
        }));
        toks.sort_unstable();
        let starts: Vec<u32> = toks.iter().map(|t| t.0).collect();
        let ends: Vec<u32> = toks.iter().map(|t| t.1).collect();
        for ((_, [a, b]), (_, id)) in p.spans().zip(p.loc_ids()).take((p.len() + p.ranks().count(Item::Token)) as usize) {
            let first = starts.partition_point(|&s| s < a);
            if first < toks.len() && toks[first].1 <= b {
                let last = ends.partition_point(|&e| e <= b) - 1;
                want.entry("first_token").or_default().insert(vec![id, toks[first].2]);
                want.entry("last_token").or_default().insert(vec![id, toks[last].2]);
            }
            let k = ends.partition_point(|&e| e <= a);
            if k > 0 && toks[k - 1].2 != id {
                want.entry("token_before").or_default().insert(vec![id, toks[k - 1].2]);
            }
            let j = starts.partition_point(|&s| s < b);
            if j < toks.len() && toks[j].2 != id {
                want.entry("token_after").or_default().insert(vec![id, toks[j].2]);
            }
        }
    }
    for name in std::iter::once(NAMED).chain(TOKENS).chain(STRUCTURAL).chain([DIGEST, VISIT]) {
        let (s, want) = (&views[name], want.remove(name).unwrap_or_default());
        assert!(want.len() > 3, "{name}: rows to compare");
        let width = s.columns().len();
        let all: Vec<usize> = (0..width).collect();
        let read: Vec<Vec<i64>> = (0..s.len()).map(|r| (0..width).map(|c| s.value(r, c)).collect()).collect();
        assert_eq!(read.iter().cloned().collect::<BTreeSet<_>>(), want, "{name}: its rows, read row by row");
        assert_eq!(read.len(), want.len(), "{name}: no row twice");
        let mut walked = Vec::new();
        s.for_rows(&all, &mut |r, row| walked.push((r, row.to_vec())));
        assert_eq!(walked, read.iter().cloned().enumerate().collect::<Vec<_>>(), "{name}: walked as read");
        let keyed = |column: usize| {
            for v in read.iter().map(|r| r[column]).collect::<BTreeSet<_>>() {
                let got: Vec<usize> = s.lookup(column, &[v]).expect("looked up").to_vec();
                let per_row: Vec<usize> = (0..read.len()).filter(|&r| read[r][column] == v).collect();
                assert_eq!(got, per_row, "{name}: looked up at {v} on column {column}");
            }
        };
        keyed(if name == NAMED { 2 } else { 0 });
        if name == NAMED {
            keyed(0);
        }
    }
    assert_eq!(batch.groups(), 0, "the views made no group");
}

/// A text test's scan tests the batch's strings (`Batch::vocabulary`), the strings its views hold among them
/// (`tape_rows::strings`): a gap (`structural_after`, a view of the tape) is interned only when read, and a scan that
/// tested the rows' strings alone missed it where a probe found it (ab218: 463 or 467 violations by the plan chosen).
#[test]
fn a_scanned_text_test_tests_the_strings_a_view_holds() {
    let store = ContentStore::open(&temp("view-strings")).unwrap();
    // The gap after `1`, before `+`: a tab, a space, a tab, which no other string of the file is.
    let docs = vec![document(1, "m.py", "python", "x = 1\t \t+ 2\n")];
    let tests = Arc::new(crate::code_rule_dsl::logic::strings::Vocabulary::from_specs(&["strtest_0".to_owned()], vec![("equals".to_owned(), vec!["\t \t".to_owned()])]).unwrap());
    let projection = Projection { shape: Shape::Core, reads: Some(["node", "structural_after", "strtest_0"].iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let sources = with_matchers(&store, docs, &[], &Matchers::default(), &tests, crate::code_rule_dsl::facts::nearest::Binding::Cpu, &projection, &HashMap::new()).unwrap();
    let source = |name: &str| Arc::clone(&sources.iter().find(|(n, _)| n == name).unwrap_or_else(|| panic!("no {name}")).1);
    let gap = store.intern_atoms(&["\t \t"]).unwrap()[0];
    // Scanned: its rows read whole, before any probe.
    let test = source("strtest_0");
    let mut scanned = Vec::new();
    test.for_rows(&[0], &mut |_, row| scanned.push(row[0]));
    assert_eq!(scanned, [i64::from(gap)], "the scan tests the view's strings");
    let after = source("structural_after");
    assert!((0..after.len()).any(|r| after.value(r, 1) == i64::from(gap)), "the view holds the gap");
}

/// A batch with no counts given (a cold run's corpus batch): whether a relation may hold rows is answered making no
/// document (a rule over an empty input is left out by it, `plan::native_stratum_`), and a probe of a group's node
/// column reads the group's rows by value (`Group::rows_with`), the rows a filter of the group finds. `name`: a
/// relation made per node (`text` is a view, decision 0656 step 4).
#[test]
fn a_batch_answers_may_hold_rows_and_probes_by_value_making_only_what_is_probed() {
    let store = ContentStore::open(&temp("may-hold")).unwrap();
    let source = (0..40).map(|i| format!("def f{i}(x, y):\n    return g(x, y, {i})\n")).collect::<String>();
    let docs = || -> Vec<Document> { (1..=3).map(|k| document(k, &format!("m{k}.py"), "python", &source)).collect() };
    let projection = Projection { shape: Shape::Core, reads: Some(["node", "name", "doc"].iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let eager = Batch::new(&store, docs(), &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let counts: HashMap<u32, made::ViewCounts> = eager.view_counts().into_iter().collect();
    let lazy = Batch::new(&store, docs(), &projection, &[], &[], false, None, &counts).unwrap();
    let name = Arc::clone(&made_sources(&lazy).into_iter().find(|(n, _, _)| *n == "name").unwrap().2);
    assert!(name.may_hold_rows(), "a batch with documents may hold rows");
    assert_eq!(lazy.docs.made_count(), 0, "asked whether it may hold rows, it made no document");
    let whole = Arc::clone(&made_sources(&eager).into_iter().find(|(n, _, _)| *n == "name").unwrap().2);
    let nodes: Vec<i64> = (1..60).map(|i| lazy.docs[1].global(i)).collect();
    let want: BTreeSet<(i64, i64)> = whole.lookup(0, &nodes).unwrap().into_iter().map(|r| (whole.value(r, 0), whole.value(r, 1))).collect();
    assert!(whole.len() / 3 > 64, "a document's rows are past the bound a filter reads alone: {}", whole.len() / 3);
    assert!(!want.is_empty());
    let rows = name.lookup(0, &nodes).unwrap();
    assert!(rows.windows(2).all(|w| w[0] < w[1]), "in row order, each once");
    let got: BTreeSet<(i64, i64)> = rows.into_iter().map(|r| (name.value(r, 0), name.value(r, 1))).collect();
    assert_eq!(got, want, "a probe by value reads the rows a filter of the group finds");
    assert_eq!(lazy.docs.made_count(), 1, "the probe made its document alone");
}

/// Decision 0353 step 3, now the `text` view's (decision 0656 step 4): `text` probed by node, its document not made,
/// finds the rows a batch with every document made finds (none where it has none), its document projected alone and
/// no row made.
#[test]
fn text_probed_by_node_is_read_off_the_tape_as_its_rows_hold_it() {
    let store = ContentStore::open(&temp("tape-text")).unwrap();
    let source = "# a comment\nclass C:\n    \"\"\"Doc.\"\"\"\n    def f(self, x=f\"{y}\", z=b'raw'):\n        return x.attr + 0x1F - \"a\" \"b\"\n".repeat(3)
        + &format!("s = \"{}\"\n", "long ".repeat(60));
    let docs = || -> Vec<Document> { (1..=2).map(|k| document(k, &format!("m{k}.py"), "python", &source)).collect() };
    let projection = Projection { shape: Shape::Core, reads: Some(["node", "text", "doc"].iter().map(|r| (*r).to_owned()).collect()), ..Projection::core() };
    let eager = Batch::new(&store, docs(), &projection, &[], &[], false, None, &HashMap::new()).unwrap();
    let counts: HashMap<u32, made::ViewCounts> = eager.view_counts().into_iter().collect();
    let lazy = Batch::new(&store, docs(), &projection, &[], &[], false, None, &counts).unwrap();
    let text = text_of(&lazy);
    let whole = text_of(&eager);
    let nodes: Vec<i64> = (0..eager.docs[1].len()).map(|l| eager.docs[1].global(l)).collect();
    assert!(nodes.len() > 50, "{}", nodes.len());
    // A node's cell is its batch's (decision 0724 §9): the lazy batch's is found by the node located.
    use crate::code_rule_dsl::facts::vtab::Cells;
    for &n in &nodes {
        let want: Vec<i64> = whole.lookup(0, &[n]).unwrap().into_iter().map(|r| whole.value(r, 1)).collect();
        let m = lazy.cell_of(eager.located(n));
        let rows = text.lookup(0, &[m]).unwrap();
        let got: Vec<i64> = rows.iter().map(|&r| text.value(r, 1)).collect();
        assert_eq!(got, want, "node {n:#x}'s text");
        let mut read = Vec::new();
        assert!(text.lookup_read(0, m, &[0, 1], &mut |_, row| read.push(row[1])));
        assert_eq!(read, want, "node {n:#x}'s text, read");
    }
    assert_eq!(lazy.docs.made_count(), 1, "its document projected, once");
    assert_eq!(lazy.groups(), 0, "no rows made");
}

/// A node read's value as the text the made rows hold: a number's digits, a text as it is.
fn read_text(v: Option<rusqlite::types::Value>) -> Option<String> {
    match v? {
        rusqlite::types::Value::Text(t) => Some(t),
        rusqlite::types::Value::Integer(i) => Some(i.to_string()),
        other => panic!("a node read of neither text nor number: {other:?}"),
    }
}

/// What one test `kind(n, #k)` of a bound node costs through the node view's read as found (`lookup_read_at`, a
/// membership step's `tests_keys`), against its parts read directly: the node found by its id (`Batch::node`), and
/// then its tape node and kind read. The planner fixture's corpus, every node's id, in row order and shuffled. A
/// measurement (t57 E6).
#[test]
#[ignore]
fn what_a_kind_test_of_a_bound_node_costs() {
    use crate::code_rule_dsl::facts::vtab::ProbeCursor;
    let store = ContentStore::open(&temp("kind-test-cost")).unwrap();
    let (_, node) = sources(&store, documents()).unwrap().into_iter().find(|(name, _)| *name == "node").unwrap();
    let batch = node.python_batch().expect("a batch's view");
    let ids: Vec<i64> = (0..node.len()).map(|r| node.value(r, 1)).collect();
    let want: Vec<i64> = (0..node.len()).map(|r| node.value(r, 2)).collect();
    let k = want[want.len() / 2];
    let mut shuffled: Vec<usize> = (0..ids.len()).collect();
    let mut r = 7u64;
    for i in (1..shuffled.len()).rev() {
        r = r.wrapping_mul(6364136223846793005).wrapping_add(1);
        shuffled.swap(i, (r >> 33) as usize % (i + 1));
    }
    let reps = 20;
    for (label, order) in [("row order", (0..ids.len()).collect::<Vec<_>>()), ("shuffled", shuffled)] {
        let mut hits = 0usize;
        let t = std::time::Instant::now();
        for _ in 0..reps {
            let mut cursor = ProbeCursor::default();
            for &i in &order {
                let mut found = false;
                assert!(node.lookup_read_at(1, ids[i], &[2], &mut cursor, &mut |_, got| found |= got[0] == k));
                hits += usize::from(found);
            }
        }
        let read = t.elapsed().as_secs_f64() / (reps * order.len()) as f64;
        let t = std::time::Instant::now();
        let mut sum = 0u64;
        for _ in 0..reps {
            let mut memo = 0u32;
            for &i in &order {
                sum += batch.node(ids[i], &mut memo).map_or(0, |(_, l)| u64::from(l));
            }
        }
        let find = t.elapsed().as_secs_f64() / (reps * order.len()) as f64;
        let t = std::time::Instant::now();
        for _ in 0..reps {
            let mut memo = 0u32;
            for &i in &order {
                if let Some((doc, local)) = batch.node(ids[i], &mut memo) {
                    let p = &batch.docs[doc];
                    sum += u64::from(p.f().kind(p.node(local)));
                }
            }
        }
        let direct = t.elapsed().as_secs_f64() / (reps * order.len()) as f64;
        eprintln!(
            "{} nodes, {label}: the view's read {:.1} ns a test ({} of kind {k}); the node found {:.1} ns; found, tape node and kind read {:.1} ns ({sum})",
            ids.len(),
            read * 1e9,
            hits / reps,
            find * 1e9,
            direct * 1e9
        );
    }
}

/// t57 E6: the node view's tests of a chunk of nodes by their own ids, read as one batch (`Source::read_own_batch`,
/// the fused row program's view tests, decision 0706 E1) answer as its probes do (`lookup_read_at`): every node's id
/// in row order and shuffled, ids of no node, each kind the documents have and none (a node's row alone), across
/// chunks that keep one cursor.
#[test]
fn a_node_views_tests_of_a_chunk_are_its_probes() {
    use crate::code_rule_dsl::facts::vtab::ProbeCursor;
    let store = ContentStore::open(&temp("holds-each")).unwrap();
    let (_, node) = sources(&store, documents().into_iter().take(4).collect()).unwrap().into_iter().find(|(name, _)| *name == "node").unwrap();
    let n = node.len();
    assert!(n > 50, "the documents have nodes");
    let mut ids: Vec<i64> = (0..n).map(|r| node.value(r, 1)).collect();
    // Ids of no node: past a document's nodes, in no document, negative.
    ids.extend([ids[0] + (1 << 20), 77i64 << 32, -1, ids[n / 2] | 0x3_ffff]);
    let mut r = 11u64;
    for i in (1..ids.len()).rev() {
        r = r.wrapping_mul(6364136223846793005).wrapping_add(1);
        ids.swap(i, (r >> 33) as usize % (i + 1));
    }
    let kinds: BTreeSet<i64> = (0..n).map(|r| node.value(r, 2)).collect();
    let mut tried = 0;
    for want in kinds.iter().copied().take(6).map(Some).chain([None, Some(-5)]) {
        let col = if want.is_some() { 2 } else { 1 };
        let (mut cursor, mut probes) = (ProbeCursor::default(), ProbeCursor::default());
        for chunk in ids.chunks(97) {
            let reads: &[usize] = if want.is_some() { &[2] } else { &[] };
            let (mut vals, mut found) = (vec![9i64; chunk.len() * reads.len()], vec![9u8; chunk.len()]);
            assert!(node.read_own_batch(1, chunk, reads, &mut vals, &mut found, &mut cursor), "the node view reads its rows in a batch");
            assert!(found.iter().all(|&f| f < 2), "the node view answers every id");
            let got: Vec<i64> = (0..chunk.len()).map(|j| i64::from(found[j] == 1 && want.is_none_or(|w| vals[j] == w))).collect();
            let expect: Vec<i64> = chunk
                .iter()
                .map(|&v| {
                    let mut hit = false;
                    assert!(node.lookup_read_at(1, v, &[col], &mut probes, &mut |_, g| hit |= want.is_none_or(|w| g[0] == w)), "the node view probes");
                    i64::from(hit)
                })
                .collect();
            assert_eq!(got, expect, "kind {want:?}");
            tried += got.iter().filter(|&&v| v == 1).count();
        }
    }
    assert!(tried > n, "{tried}");
    assert!(!node.read_own_batch(2, &ids[..4], &[], &mut [], &mut [0; 4], &mut ProbeCursor::default()), "by a column not its own: refused");
}

/// Decision 0431 step 6: a dialect whose embeddings are all the parse's (`programs_are_the_parse`: none reads the
/// scope) has a file's derived documents as its whole record of programs, so a writer that has only those (the
/// workspace's publication) records their count with the tape. HTML's scripts and styles are the parse's: the facts'
/// programs are exactly the parse's derived documents. Python's embedding by call argument reads the scope
/// (decision 0470), so its derived documents are not all its programs, and its count is left to the engine's record.
#[test]
fn a_dialect_whose_embeddings_are_the_parse_s_has_its_derived_documents_as_its_programs() {
    let grammar = |label: &str| crate::code_rule_dsl::tape::Grammar::embedded(dialect_by_label(label).unwrap()).unwrap();
    assert!(core::programs_are_the_parse(&grammar("html")), "HTML embeds by its structure alone");
    assert!(!core::programs_are_the_parse(&grammar("python")), "Python embeds by call argument, which reads the scope");
    let source = "<html><body><script>let a = 1;</script><style>p { color: red }</style></body></html>\n";
    let file = FileInput::new("p.html".to_owned(), "html".to_owned(), Arc::new(source.to_owned().into()), None, None, "core").unwrap();
    let (Built::Facts(facts), _) = core::build_with_tape(&file, false).unwrap() else { panic!("p.html did not parse") };
    let parsed = crate::code_rule_dsl::tape::TapeImage::parse(&grammar("html"), source, &|| false).unwrap().unwrap();
    let programs = facts.programs.as_ref().expect("the facts know their programs");
    assert!(!parsed.derived.is_empty(), "the page's script and style are programs");
    assert_eq!(programs.len(), parsed.derived.len(), "the facts' programs are the parse's derived documents");
}

/// How far the numbering's `select` walks over real documents (every Python file under `WALK_DIRS`, `:`-separated):
/// for each node and token number, the groups it steps past its sample's (`select_walk`). Each number once: the walks
/// are the layout's. A measurement. (Its walk of `number_of`'s slot table went with the definition numbering,
/// d51f7862d0.)
#[test]
#[ignore]
fn how_far_the_numberings_select_walks() {
    let dirs = std::env::var("WALK_DIRS").expect("WALK_DIRS");
    let mut files: Vec<PathBuf> = Vec::new();
    for dir in dirs.split(':') {
        let mut stack = vec![PathBuf::from(dir)];
        while let Some(d) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&d) else { continue };
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "py") {
                    files.push(p);
                }
            }
        }
    }
    files.sort();
    assert!(!files.is_empty(), "no Python file under {dirs}");
    let mut walks = [[0u64; 10]; 2];
    let (mut docs, mut positions) = (0usize, 0u64);
    for path in &files {
        let Ok(src) = std::fs::read_to_string(path) else { continue };
        let Ok(file) = FileInput::new(path.display().to_string(), "python".to_owned(), Arc::new(src.into()), None, None, "core") else { continue };
        let Ok(Built::Facts(facts)) = core::build(&file) else { continue };
        let facts = Arc::new(facts);
        let dialect = Dialect::new(core::facts_tag(&facts)).unwrap();
        let p = Projected::new(1, Arc::clone(&facts), Some(&dialect), Shape::Core, false, None);
        let d = p.ranks().numbering();
        docs += 1;
        positions += u64::from(d.groups.len as u32) * 64;
        // SAFETY: the projection's live descriptor; every number below its item's count.
        unsafe {
            for item in 0..2u32 {
                for r in 0..d.count[item as usize] {
                    walks[item as usize][(d.select_walk(item, r) as usize).min(9)] += 1;
                }
            }
        }
    }
    let share = |h: &[u64; 10]| { let t: u64 = h.iter().sum(); h.iter().map(|&c| format!("{:.1}%", 100.0 * c as f64 / t.max(1) as f64)).collect::<Vec<_>>().join(" ") };
    let mean = |h: &[u64; 10]| { let t: u64 = h.iter().sum(); h.iter().enumerate().map(|(i, &c)| i as f64 * c as f64).sum::<f64>() / t.max(1) as f64 };
    eprintln!("{docs} documents, {positions} tape positions; nodes {}, tokens {}", walks[0].iter().sum::<u64>(), walks[1].iter().sum::<u64>());
    eprintln!("select's groups past the sample's, 0..=8 and 9+ (nodes):  {} (mean {:.2})", share(&walks[0]), mean(&walks[0]));
    eprintln!("select's groups past the sample's, 0..=8 and 9+ (tokens): {} (mean {:.2})", share(&walks[1]), mean(&walks[1]));
}
