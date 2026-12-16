//! `reference_edge` and `reference_open` (`python/references.rerail`, decision 0483) against W's reference graph on the
//! replay's fixtures: for every event of the policies that read the graph (`internal-dead-code`'s relational
//! `references`, `imperative-private-functions`' `calls { graph: references }`), the corpus runner's rows under the
//! converter's `.references` setting equal the graph W's evaluation of the policy installs (`eval::stateless_calls`)
//! for the event's files and scope.

use super::{Adjust, Failure, convert, events, rule_file, write_files};
use crate::code_rule_dsl::calls::{self, contracts};
use crate::code_rule_dsl::test_support::CAPABILITIES;
use crate::code_rule_dsl::typing::file_local::Binding;
use crate::code_rule_dsl::{eval, model::Metrics};
use serde_json::{Value as Json, json};
use std::collections::{BTreeMap, BTreeSet};

/// The checks whose policies read the reference graph.
const CHECKS: [&str; 2] = ["internal_dead_code", "imperative_private_functions"];

/// An edge as (source path, start, end, target path, start, end), and a definition as (path, start, end).
type Edge = (String, u32, u32, String, u32, u32);
type Def = (String, u32, u32);

/// What one side gives: the edges with their labels, and the open definitions.
#[derive(Debug, Default, PartialEq)]
struct Graph {
    edges: BTreeSet<(Edge, String)>,
    open: BTreeSet<Def>,
}

impl Graph {
    fn pairs(&self) -> BTreeSet<Edge> {
        self.edges.iter().map(|(e, _)| e.clone()).collect()
    }
}

fn edge(e: &calls::closure::ReferenceEdge) -> Edge {
    (e.path.to_string(), e.source.start, e.source.end, e.target_path.to_string(), e.target.start, e.target.end)
}

/// W's graph for the policy `document` over the Python `files`: its key, its `reference_rows` edges, and the graph
/// itself read as the corpus runner reads it (`labelled_reference_rows`, `reference_open`).
fn w(document: &Json, files: &[(String, String)]) -> (contracts::Key, BTreeSet<Edge>, Graph) {
    let compiled = crate::code_rule_dsl::rule_api::compile(&document.to_string(), "json", CAPABILITIES).unwrap_or_else(|e| panic!("{}", e.reason));
    let rule = &compiled.inner;
    let keys: BTreeSet<contracts::Key> = rule.clauses.iter().filter_map(|c| c.kind.calls_query()).flat_map(|q| q.calls()).filter(|t| t.through.references).map(|t| t.through.links).collect();
    assert_eq!(keys.len(), 1, "{}: one reference graph", document["id"]);
    let key = *keys.first().unwrap();
    let snapshot = json!({"files": files.iter().map(|(path, source)| json!({"path": path, "language": "python", "source": source})).collect::<Vec<_>>()});
    let (snapshot, _) = eval::parse_snapshot(&snapshot.to_string(), false).unwrap_or_else(|e| panic!("{}", e.reason));
    let mut metrics = Metrics::default();
    let _slot = eval::stateless_calls(rule, &snapshot, &rule.clauses, &mut metrics).unwrap_or_else(|e| panic!("{}", e.reason)).expect("the policy's terms install a graph");
    let rows = calls::reference_rows(key).expect("W linked the policy's key").edges.iter().map(edge).collect();
    let graph = calls::with_reference_graph(key, |g| Graph {
        edges: g.labelled_reference_rows().iter().map(|(e, via)| (edge(e), (*via).to_owned())).collect(),
        open: g.reference_open().into_iter().map(|(path, def)| (path.to_string(), def.start, def.end)).collect(),
    })
    .unwrap();
    (key, rows, graph)
}

/// The corpus runner's graph over the files under `dir` under the `.references` setting `setting`.
fn ours(dir: &std::path::Path, setting: &str) -> Graph {
    ours_at(dir, &dir.join(".out"), setting)
}

fn ours_at(dir: &std::path::Path, out: &std::path::Path, setting: &str) -> Graph {
    let program = format!(
        "{setting}
.language python
.scope include \"**/*.py\", \"**/*.pyi\"
#include \"python/references.rerail\"
// The graph is by symbol (decision 0677): each definition placed on its node by reference_def, in its file's rows; an
// edge joins two files' definitions, so it is the cross part's (decision 0729 rule 3).
.decl def_at(d: doc, s: symbol, p: symbol, ss: number, se: number)
def_at(d, s, p, ss, se) :- reference_def(sn, s), node(d, sn, _, ss, se), doc(d, p, _).
.decl edge(sp: symbol, ss: number, se: number, tp: symbol, ts: number, te: number, via: symbol) cross_file
edge(sp, ss, se, tp, ts, te, v) :- reference_edge(s, t, v), def_at(_, s, sp, ss, se), def_at(_, t, tp, ts, te).
.decl open(p: symbol, s: number, e: number)
open(p, s, e) :- reference_open(k), reference_def(n, k), node(d, n, _, s, e), doc(d, p, _).
.output edge, open
"
    );
    crate::code_rule_dsl::logic::plan::corpus::run(&program, dir, None, out, "program", Binding::Cpu, 1 << 18).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    let outputs = crate::code_rule_dsl::logic::plan::output::Outputs::open(out).unwrap();
    let text = |r: &crate::code_rule_dsl::logic::plan::output::Row<'_>, c: usize| r.get(c).to_string();
    let num = |r: &crate::code_rule_dsl::logic::plan::output::Row<'_>, c: usize| u32::try_from(r.get(c).int().expect("a number")).unwrap();
    Graph {
        edges: outputs.rows("edge").iter().map(|r| ((text(r, 0), num(r, 1), num(r, 2), text(r, 3), num(r, 4), num(r, 5)), text(r, 6))).collect(),
        open: outputs.rows("open").iter().map(|r| (text(r, 0), num(r, 1), num(r, 2))).collect(),
    }
}

/// What the comparisons saw: runs, W's edges, open definitions and labels.
#[derive(Default)]
struct Seen {
    compared: usize,
    edges: usize,
    open: usize,
    vias: BTreeMap<String, usize>,
    failures: Vec<String>,
}

/// `rule` run as `adjust` configures it over `files` in `dir`: the converter's `.references` setting names W's key and
/// scope, and the corpus runner's rows are W's graph's (`w`). A difference is a failure in `seen`, named `what`;
/// `None` where the run's rule cannot be configured so.
fn compare(rule: &std::path::Path, adjust: &Adjust, files: &[(String, String)], dir: &std::path::Path, what: &str, seen: &mut Seen) -> Option<()> {
    let converted = match convert(rule, adjust) {
        Ok(c) => c,
        Err(Failure::Config(_)) => return None,
        Err(e) => panic!("{what}: {e}"),
    };
    let setting = converted.program.lines().find(|l| l.starts_with(".references ")).unwrap_or_else(|| panic!("{what}: no .references setting")).to_owned();
    let config: Json = serde_json::from_str(&setting[".references ".len()..]).unwrap();
    // The policy as W runs it: edited as the converter edits it, over the run's scope.
    let mut document: Json = serde_json::from_str(&std::fs::read_to_string(rule).unwrap()).unwrap();
    if let Some(edit) = &adjust.policy {
        edit(&mut document).unwrap();
    }
    if let Some((include, exclude)) = &adjust.scope {
        document["scope"] = json!({"include": include, "exclude": exclude});
    }
    assert_eq!(config["scope"]["include"], document["scope"]["include"], "{what}: the setting's scope");
    assert_eq!(config["scope"]["exclude"], document["scope"]["exclude"].as_array().map_or(json!([]), |e| json!(e)), "{what}: the setting's scope");
    let files: Vec<(String, String)> = files.iter().filter(|(p, _)| p.ends_with(".py")).cloned().collect();
    let _ = std::fs::remove_dir_all(dir);
    write_files(dir, files.iter().map(|(p, s)| (p.as_str(), s.as_str())));
    let got = ours(dir, &setting);
    let _ = std::fs::remove_dir_all(dir);
    let (rows, want) = if config["scope"]["include"].as_array().is_some_and(Vec::is_empty) {
        (BTreeSet::new(), Graph::default())
    } else {
        let (key, rows, want) = w(&document, &files);
        let ours = contracts::compile(config.get("siblingLinks"), config.get("constructorFields"), "/references", usize::MAX).unwrap();
        assert_eq!(ours, key, "{what}: the setting's key is W's");
        assert_eq!(want.pairs(), rows, "{what}: W's labelled rows are its reference rows");
        (rows, want)
    };
    seen.compared += 1;
    seen.edges += rows.len();
    seen.open += want.open.len();
    for (_, via) in &want.edges {
        *seen.vias.entry(via.clone()).or_default() += 1;
    }
    if got.pairs() != rows || got != want {
        let missing: Vec<_> = want.edges.difference(&got.edges).take(5).collect();
        let extra: Vec<_> = got.edges.difference(&want.edges).take(5).collect();
        let open_missing: Vec<_> = want.open.difference(&got.open).take(5).collect();
        let open_extra: Vec<_> = got.open.difference(&want.open).take(5).collect();
        seen.failures.push(format!("{what}: edges missing {missing:?} extra {extra:?}; open missing {open_missing:?} extra {open_extra:?}"));
    }
    Some(())
}

/// Shard `shard` of `shards` of every event of the two policies: the corpus runner's `reference_edge` rows (with their
/// labels) and `reference_open` rows are W's graph's for the event's files and scope; the labelled rows' pairs are W's
/// `reference_rows`, which its relational stages read. Sharded so the runner's cores check the events in parallel.
fn reference_edge_is_ws_reference_graph_on_the_fixtures_shard(shard: usize, shards: usize) {
    crate::test_watchdog::allow(std::time::Duration::from_secs(1500));
    let root = crate::code_rule_dsl::fixtures::temp().with_extension(format!("references-{shard}"));
    let mut seen = Seen::default();
    let mut skipped = 0;
    for (_, (k, event)) in events().into_iter().enumerate().filter(|(_, e)| CHECKS.contains(&e.check.as_str())).enumerate().filter(|(idx, _)| idx % shards == shard) {
        let rule = rule_file(&event.check).expect("the policy's file");
        let what = format!("{} {}", event.check, event.test);
        let compared = event.adjust.as_ref().ok().and_then(|adjust| compare(&rule, adjust, &event.files, &root.join(format!("e{k}")), &what, &mut seen));
        skipped += usize::from(compared.is_none());
    }
    let _ = std::fs::remove_dir_all(&root);
    println!("shard {shard}/{shards}: compared {} events ({skipped} not configurable): {} edges, {} open definitions; edges by via {:?}", seen.compared, seen.edges, seen.open, seen.vias);
    assert!(seen.compared > 0 && seen.edges > 0, "shard {shard}/{shards}: the fixtures exercise the graph");
    assert!(seen.failures.is_empty(), "{} events differ from W:\n{}", seen.failures.len(), seen.failures.join("\n"));
}

macro_rules! reference_fixture_shards {
    ($($name:ident: $k:expr),* $(,)?) => {
        const REFERENCE_FIXTURE_SHARDS: usize = [$(stringify!($name)),*].len();
        const _: () = {
            let mut seen = [false; REFERENCE_FIXTURE_SHARDS];
            $(
                assert!($k < REFERENCE_FIXTURE_SHARDS && !seen[$k], "shard indices must cover 0..N uniquely");
                seen[$k] = true;
            )*
        };
        $(
            #[test]
            #[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md)"]
            fn $name() { reference_edge_is_ws_reference_graph_on_the_fixtures_shard($k, REFERENCE_FIXTURE_SHARDS); }
        )*
    };
}

reference_fixture_shards! {
    reference_edge_is_ws_reference_graph_on_the_fixtures_0: 0,
    reference_edge_is_ws_reference_graph_on_the_fixtures_1: 1,
    reference_edge_is_ws_reference_graph_on_the_fixtures_2: 2,
    reference_edge_is_ws_reference_graph_on_the_fixtures_3: 3,
}

/// A package exercising every way an edge is made and a definition is open: re-exports through `__init__`, a bare
/// name and a class's own, `self`, `cls`, `super()`, a constructor field (`_conn` from parameter `conn: Conn`), a
/// parameter's declared type, both sibling links, a star import, a module member no definition gives, and a file
/// that does not parse.
pub(super) const PACKAGE: [(&str, &str); 8] = [
    ("pkg/__init__.py", "from .base import Base\nfrom .store import Store\n__all__ = [\"Base\", \"Store\"]\n"),
    ("pkg/conn.py", "class Conn:\n    def execute(self, q):\n        return q\n\n    def close(self):\n        pass\n"),
    ("pkg/base.py", "class Base:\n    def setup(self):\n        return self.prepare()\n\n    def prepare(self):\n        return 1\n"),
    (
        "pkg/store.py",
        r#"from pkg.base import Base
from pkg.conn import Conn
from . import conn as conn_mod


def legacy_sync(f):
    return f


def legacy_async(f):
    return f


class Store(Base):
    def __init__(self, conn: Conn):
        self._conn = conn

    def run(self, q):
        return self._conn.execute(q)

    def use(self, c: Conn):
        c.close()
        return super().setup()

    @legacy_sync
    def fetch(self):
        return 1

    def fetch_lazy(self):
        return 2

    @legacy_async
    def load_async(self):
        return 3

    def load_lazy(self):
        return helper()

    @classmethod
    def make(cls):
        return cls(None).run("x")

    def again(self):
        return fetch_lazy


def helper():
    return conn_mod.Conn()


def unused():
    return Store.make()
"#,
    ),
    ("pkg/star.py", "from pkg.store import *\n\n\ndef h():\n    return helper()\n\n\ndef k():\n    return missing()\n"),
    ("pkg/dyn.py", "import pkg.conn\n\n\ndef d(name):\n    return pkg.conn.nothing_here(name)\n\n\ndef e():\n    return pkg.base.Base().setup()\n"),
    ("pkg/broken.py", "def f(:\n    pass\n\n\ndef g():\n    return helper()\n"),
    ("app.py", "from pkg import Store\nfrom pkg.store import helper as aid\n\n\ndef main():\n    aid()\n    return Store(None).run(\"q\")\n"),
];

/// W's calls oracle project (`fixtures/python/calls/project`) and `PACKAGE`, under each policy over every file: the
/// corpus runner's rows are W's graph's, and between them every label but `late` and an open definition occur.
#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md)"]
fn reference_edge_is_ws_reference_graph_on_projects() {
    let project = std::path::PathBuf::from(crate::code_rule_dsl::fixtures::fixtures_dir!()).join("python/calls/project");
    let mut oracle = Vec::new();
    let mut pending = vec![project.clone()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|e| e == "py") {
                oracle.push((path.strip_prefix(&project).unwrap().to_string_lossy().into_owned(), std::fs::read_to_string(&path).unwrap()));
            }
        }
    }
    let package: Vec<(String, String)> = PACKAGE.iter().map(|(p, s)| ((*p).to_owned(), (*s).to_owned())).collect();
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("reference-projects");
    let mut seen = Seen::default();
    for check in CHECKS {
        let rule = rule_file(check).expect("the policy's file");
        for (name, files) in [("oracle-project", &oracle), ("package", &package)] {
            let adjust = Adjust { scope: Some((vec!["**".to_owned()], Vec::new())), ..Adjust::default() };
            compare(&rule, &adjust, files, &root.join(format!("{check}-{name}")), &format!("{check} {name}"), &mut seen).expect("configurable");
        }
    }
    println!("compared {} runs: {} edges, {} open definitions; edges by via {:?}", seen.compared, seen.edges, seen.open, seen.vias);
    assert!(seen.failures.is_empty(), "{} runs differ from W:\n{}", seen.failures.len(), seen.failures.join("\n"));
    for via in ["name", "bare", "unqualified", "self", "super", "field", "param_type", "sibling"] {
        assert!(seen.vias.contains_key(via), "no edge {via}: {:?}", seen.vias);
    }
    assert!(seen.open > 0, "no open definition");
}

#[test]
#[ignore = "data-layer packs disabled (packs/data-layer/DISABLED.md)"]
fn reference_edge_matches_the_eager_graph_after_git_cache_reuse() {
    use crate::code_rule_dsl::logic::plan::corpus::with_tape_cache_path;
    use crate::content_store::{ContentStore, analysis_scope::AnalysisRun};
    use crate::git_workspace::snapshot::Snapshot;

    let root = tempfile::tempdir().unwrap();
    let repo = root.path().join("repo");
    write_files(&repo, PACKAGE);
    let git = |args: &[&str]| {
        let output = std::process::Command::new("git")
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com", "-c", "commit.gpgSign=false"])
            .args(args).current_dir(&repo).output().unwrap();
        assert!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    };
    git(&["init", "-q"]);
    for (path, _) in PACKAGE {
        git(&["add", "--", path]);
    }
    git(&["commit", "-qm", "reference fixtures"]);
    let program = convert(&rule_file(CHECKS[0]).unwrap(), &Adjust {
        scope: Some((vec!["**".to_owned()], Vec::new())),
        ..Adjust::default()
    }).unwrap_or_else(|failure| panic!("{failure}")).program;
    let setting = program.lines().find(|line| line.starts_with(".references ")).unwrap();
    let store = root.path().join("retained.sqlite");
    let graph_at = |id: &str| {
        let snapshot = Snapshot::scoped(&repo, "HEAD", "links").unwrap();
        let mut analysis = AnalysisRun::begin(ContentStore::open(&store).unwrap(), "named:links", id).unwrap();
        let graph = with_tape_cache_path(&store, Some((snapshot.root().to_owned(), analysis.owner.clone())), || ours_at(snapshot.root(), &root.path().join(id), setting));
        analysis.finish(true).unwrap();
        graph
    };
    let before = ours(&repo, setting);
    assert!(before.edges.iter().any(|(_, via)| via == "param_type"));
    assert!(!before.open.is_empty());
    assert_eq!(graph_at("cold"), before);
    assert_eq!(graph_at("warm"), before);
    let conn = repo.join("pkg/conn.py");
    let changed = std::fs::read_to_string(&conn).unwrap().replace("def close", "def shutdown");
    std::fs::write(conn, changed).unwrap();
    git(&["add", "--", "pkg/conn.py"]);
    git(&["commit", "-qm", "remove a method binding"]);
    let after = ours(&repo, setting);
    assert_ne!(after, before);
    assert_eq!(graph_at("edited"), after);
    rerail_accel::upkeep::retire_files_under(root.path());
}

/// A definition as the graph names it: its symbol (`python/references-defs.rerail`'s rf_sym, decision 0677).
type At = String;

/// The graph a program of `head` (its settings) makes over the files under `dir` with `python/references.rerail`,
/// `reference_edge` and `reference_open` output as they are, by symbol: no join locates their definitions, so the
/// run is the graph's alone.
fn bare_graph(head: &str, dir: &std::path::Path, out: &std::path::Path) -> (BTreeSet<(At, At, String)>, BTreeSet<At>) {
    let program = format!("{head}\n#include \"python/references.rerail\"\n.output reference_edge, reference_open\n");
    crate::code_rule_dsl::logic::plan::corpus::run(&program, dir, None, out, "program", Binding::Cpu, 1 << 18).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    let outputs = crate::code_rule_dsl::logic::plan::output::Outputs::open(out).unwrap();
    let at = |r: &crate::code_rule_dsl::logic::plan::output::Row<'_>, c: usize| r.get(c).to_string();
    (
        outputs.rows("reference_edge").iter().map(|r| (at(r, 0), at(r, 1), r.get(2).to_string())).collect(),
        outputs.rows("reference_open").iter().map(|r| at(r, 0)).collect(),
    )
}

/// The rules' reference graph (`python/references.rerail`) on a small package: definitions include two of one name in
/// a file (`#0`, `#1`), a method, a subclass's `super()`, and a nested function, and every edge names `path:qn#k`
/// symbols without carrying a node into the cross-file part (decision 0677).
#[test]
fn the_rules_make_the_reference_graph_by_symbol() {
    let dir = tempfile::tempdir().unwrap();
    let files = [
        ("pkg/__init__.py", ""),
        (
            "pkg/a.py",
            "def helper():\n    return 1\n\n\nclass Base:\n    def run(self):\n        return self.step()\n\n    def step(self):\n        return helper()\n\n\ndef helper():\n    return 2\n",
        ),
        (
            "pkg/b.py",
            "from pkg.a import Base, helper\n\n\nclass Child(Base):\n    def step(self):\n        return super().step()\n\n\ndef main():\n    return helper() + Child().run()\n\n\ndef outer():\n    def inner():\n        return main()\n\n    return inner\n",
        ),
    ];
    for (path, text) in files {
        let at = dir.path().join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    let head = ".language python\n.scope include \"**/*.py\"";
    let outs = tempfile::tempdir().unwrap();
    let (rules_edges, _rules_open) = bare_graph(head, dir.path(), &outs.path().join("rules"));
    assert!(rules_edges.len() >= 6, "too few edges: {rules_edges:?}");
    assert!(rules_edges.iter().any(|(s, d, via)| s == "pkg/b.py:pkg.b.Child.step#0" && d == "pkg/a.py:pkg.a.Base.step#0" && via == "super"), "missing super().step() edge: {rules_edges:?}");
    assert!(rules_edges.iter().any(|(s, d, _)| s == "pkg/b.py:pkg.b.outer#0" && d == "pkg/b.py:pkg.b.outer.<locals>.inner#0"), "missing nested function edge: {rules_edges:?}");
    assert!(rules_edges.iter().any(|(s, d, via)| s == "pkg/a.py:pkg.a.Base.run#0" && d == "pkg/a.py:pkg.a.Base.step#0" && via == "self"), "missing self.step() edge: {rules_edges:?}");
    assert!(rules_edges.iter().any(|(_, d, _)| d == "pkg/a.py:pkg.a.helper#1"), "missing disambiguated #1 helper edge: {rules_edges:?}");
    let paths: BTreeSet<&str> = files.iter().map(|(p, _)| *p).collect();
    for s in rules_edges.iter().flat_map(|(a, b, _)| [a, b]) {
        let (path, rest) = s.split_once(':').unwrap_or_else(|| panic!("a symbol is path:qn#k: {s}"));
        assert!(paths.contains(path) && rest.rsplit_once('#').is_some_and(|(_, k)| k.parse::<usize>().is_ok()), "a symbol is path:qn#k: {s}");
    }
}

/// The program's `.references` setting reaches the rules' graph: a sibling link (a method decorated `legacy_sync`
/// refers to its class's `_lazy` method) and constructor fields (`self._conn` is `__init__`'s `conn`, so
/// `self._conn.commit()` is `Conn.commit`).
#[test]
fn the_references_setting_reaches_the_rules_graph() {
    let dir = tempfile::tempdir().unwrap();
    let files = [
        ("pkg/__init__.py", ""),
        (
            "pkg/a.py",
            "def legacy_sync(f):\n    return f\n\n\nclass Conn:\n    def commit(self):\n        return 1\n\n\nclass Store:\n    def __init__(self, conn: Conn):\n        self._conn = conn\n\n    def save(self):\n        return self._conn.commit()\n\n    @legacy_sync\n    def fetch(self):\n        return 1\n\n    def fetch_lazy(self):\n        return 2\n",
        ),
    ];
    for (path, text) in files {
        let at = dir.path().join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    let head = concat!(
        ".language python\n.scope include \"**/*.py\"\n",
        ".references {\"siblingLinks\": [{\"decorator\": \"legacy_sync$\", \"name\": {\"replace\": \"$\", \"by\": \"_lazy\"}}], ",
        "\"constructorFields\": {\"fieldToParameter\": {\"replace\": \"^_\", \"by\": \"\"}}}",
    );
    let outs = tempfile::tempdir().unwrap();
    let (rules_edges, _rules_open) = bare_graph(head, dir.path(), &outs.path().join("rules"));
    assert!(
        rules_edges.iter().any(|(s, d, via)| s == "pkg/a.py:pkg.a.Store.fetch#0" && d == "pkg/a.py:pkg.a.Store.fetch_lazy#0" && via == "sibling"),
        "missing sibling edge: {rules_edges:?}"
    );
    assert!(
        rules_edges.iter().any(|(s, d, via)| s == "pkg/a.py:pkg.a.Store.save#0" && d == "pkg/a.py:pkg.a.Conn.commit#0" && via == "field"),
        "missing constructor field edge: {rules_edges:?}"
    );
}

/// The rules' reference graph (`python/references.rerail`) made twice in one process, on one directory: the second
/// run's edges and open definitions are identical to the first's.
#[test]
fn reference_graph_made_again_in_one_process_is_the_same() {
    let dir = tempfile::tempdir().unwrap();
    let files = [
        ("pkg/__init__.py", ""),
        ("pkg/a.py", "def helper():\n    return 1\n\n\nclass Base:\n    def run(self):\n        return helper()\n"),
        ("pkg/b.py", "from pkg.a import Base, helper\n\n\ndef main():\n    return helper() + Base().run()\n"),
    ];
    for (path, text) in files {
        let at = dir.path().join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    let head = ".language python\n.scope include \"**/*.py\"";
    let outs = tempfile::tempdir().unwrap();
    let first = bare_graph(head, dir.path(), &outs.path().join("first"));
    let second = bare_graph(head, dir.path(), &outs.path().join("second"));
    assert!(first.0.len() >= 3, "too few edges: {:?}", first.0);
    assert_eq!(first, second);
}

/// The reference graph's cones (decision 0766), as a run reports them (`RERAIL_CONES_REPORT`) on a small package: scopes.rerail is a module cone whose exits are what the rest reads of it (`look`,
/// `binding`, `asg`, ...), its other relations read only inside it. `RERAIL_CONES_KEEP` names a file the report is
/// copied to, for a report's attribution of samples.
#[test]
fn the_dead_code_programs_cones_hold_scopes_as_one_module() {
    let dir = tempfile::tempdir().unwrap();
    for (path, text) in [("pkg/__init__.py", ""), ("pkg/a.py", "def helper():\n    return 1\n\n\nclass Base:\n    def run(self):\n        return helper()\n")] {
        let at = dir.path().join("src").join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    // The reference graph alone, under `internal_dead_code`'s policy (`bare_graph`'s program): the program whose cones
    // these are, scopes, names and references.
    let program = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("../../src/code_rule_dsl/logic/programs/data_layer/internal_dead_code.rerail");
    let idc = std::fs::read_to_string(&program).unwrap_or_else(|e| panic!("{}: {e}", program.display()));
    let policy = idc.lines().find(|l| l.starts_with(".policy")).expect("internal_dead_code's .policy line");
    let text = format!("{policy}\n#include \"python/references.rerail\"\n.output reference_edge, reference_open\n");
    let report = dir.path().join("cones.tsv");
    let _report = crate::code_rule_dsl::logic::plan::corpus::switches::set(&[("RERAIL_CONES_REPORT", report.to_str().unwrap())]);
    crate::code_rule_dsl::logic::plan::corpus::run(&text, &dir.path().join("src"), None, &dir.path().join("out"), "program", Binding::Cpu, 1 << 18).unwrap();
    let table = std::fs::read_to_string(&report).unwrap();
    if let Ok(to) = std::env::var("RERAIL_CONES_KEEP") {
        std::fs::write(&to, &table).unwrap();
    }
    // The run's own program: the first table whose outputs are the graph.
    let own = table.split("# program: ").find(|t| t.starts_with("reference_edge reference_open\n")).unwrap_or_else(|| panic!("no table of the run's program:\n{table}"));
    let scopes: Vec<&str> = own
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|c| c.len() >= 10 && c[1] == "Module" && c[8].split(' ').any(|e| e == "look"))
        .map(|c| c[8])
        .collect();
    let [exits] = scopes[..] else { panic!("one module cone exits by `look`, not {scopes:?}:\n{own}") };
    for e in ["look", "binding", "asg"] {
        assert!(exits.split(' ').any(|x| x == e), "scopes' exits: {exits}");
    }
    eprintln!("scopes' exits: {exits}");
}

/// The cone baseline lab's capture (`RERAIL_CONE_CAPTURE`) of the reference graph's run, its rules' path: the
/// program's cones, rules, facts and names, the rows of `look` (scopes' exit) as the run made them, and each node text
/// a join read as the text it read. A text no later step reads (`UNREAD_OUT`) or one held as text alone (`TEXT_OUT`)
/// has no atom for its value: it was captured as "", so the lab's rules matched an identifier of no name.
#[test]
fn a_cone_capture_holds_the_runs_exits_and_texts() {
    let dir = tempfile::tempdir().unwrap();
    for (path, text) in [("pkg/__init__.py", ""), ("pkg/a.py", "def helper(n):\n    return [x for x in range(n)]\n\n\nclass Base:\n    def run(self, item: Item):\n        return helper(item.count)\n")] {
        // Under `internal_dead_code`'s scope (`data_layer/`).
        let at = dir.path().join("src/data_layer").join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    let program = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("../../src/code_rule_dsl/logic/programs/data_layer/internal_dead_code.rerail");
    let idc = std::fs::read_to_string(&program).unwrap_or_else(|e| panic!("{}: {e}", program.display()));
    let policy = idc.lines().find(|l| l.starts_with(".policy")).expect("internal_dead_code's .policy line");
    let text = format!("{policy}\n#include \"python/references.rerail\"\n.output reference_edge, reference_open\n");
    let capture = dir.path().join("capture");
    let _switches = crate::code_rule_dsl::logic::plan::corpus::switches::set(&[("RERAIL_CONE_CAPTURE", capture.to_str().unwrap()), ("RERAIL_CONES", "rules")]);
    crate::code_rule_dsl::logic::plan::corpus::run(&text, &dir.path().join("src"), None, &dir.path().join("out"), "program", Binding::Cpu, 1 << 18).unwrap();
    // The run that made `look`: a phase's, with a folder of its own.
    let runs: Vec<std::path::PathBuf> = std::fs::read_dir(&capture).unwrap().map(|e| e.unwrap().path()).collect();
    let run = runs.iter().find(|r| r.join("rows/look_rr_dk.tsv").exists()).unwrap_or_else(|| {
        let held: Vec<String> = runs
            .iter()
            .map(|r| {
                let files: Vec<String> = std::fs::read_dir(r.join("rows")).map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|f| f.contains("look") || f.starts_with("rf_")).take(8).collect()).unwrap_or_default();
                format!("{}: {files:?}", r.display())
            })
            .collect();
        panic!("no run holds look:\n{}", held.join("\n"))
    });
    for file in ["cones.tsv", "rules.tsv", "facts.tsv", "names.tsv"] {
        let t = std::fs::read_to_string(run.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
        assert!(t.starts_with("# program: "), "{file} names its program first: {}", t.lines().next().unwrap_or(""));
    }
    let look = std::fs::read_to_string(run.join("rows/look_rr_dk.tsv")).unwrap();
    assert!(look.lines().count() > 1, "look's rows: {look}");
    // Each node text read, by the text it read.
    let symbols: std::collections::HashMap<i64, String> = std::fs::read_to_string(run.join("symbols.tsv"))
        .unwrap()
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .filter_map(|(id, t)| Some((id.parse().ok()?, t.to_owned())))
        .collect();
    let reads = std::fs::read_to_string(run.join("rows/fn.rr_node_text_any.tsv")).unwrap();
    let texts: Vec<(i64, i64)> = reads.lines().skip(1).filter_map(|l| l.split_once('\t')).map(|(n, v)| (n.parse().unwrap(), v.parse().unwrap())).collect();
    // An identifier's text is never empty (a module's may be: `__init__.py`'s).
    let identifier: std::collections::HashSet<String> = std::fs::read_to_string(run.join("names.tsv"))
        .unwrap()
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|c| c.len() >= 3 && c[0] == "identifier" && c[2] != "-")
        .map(|c| c[2].to_owned())
        .collect();
    let nodes = std::fs::read_to_string(run.join("rows/main.node.tsv")).unwrap();
    let identifiers: std::collections::HashSet<i64> = nodes.lines().skip(1).map(|l| l.split('\t').collect::<Vec<_>>()).filter(|c| identifier.contains(c[2])).map(|c| c[1].parse().unwrap()).collect();
    let read: Vec<&(i64, i64)> = texts.iter().filter(|(n, _)| identifiers.contains(n)).collect();
    assert!(!read.is_empty(), "no identifier's text read");
    let empty: Vec<&&(i64, i64)> = read.iter().filter(|(_, v)| symbols.get(v).is_none_or(String::is_empty)).collect();
    assert!(empty.is_empty(), "identifiers' texts read as no text (node, value), of {}: {empty:?}", read.len());
}

/// A cone made by its executor (decision 0766): `fn_name` over `fn_node`, made by a toy executor (the tape's field
/// text) whose key is the cone's. The run reads `fn_name` as its form's rows, `fn_node` (and the core's `kind`, read
/// by it alone) is not made, no rule of it left, and the outputs are the rules' run's (`RERAIL_CONES=rules`).
#[test]
fn a_cone_of_an_executors_relations_is_made_by_the_executor() {
    use crate::code_rule_dsl::facts::vtab::syntax::{cones as exec, forms};
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct FnNames {
        relations: &'static [(&'static str, u64)],
        runs: AtomicUsize,
    }
    impl exec::Executor for FnNames {
        fn name(&self) -> &'static str {
            "test.fn_names"
        }
        fn version(&self) -> u32 {
            1
        }
        fn relations(&self) -> &'static [(&'static str, u64)] {
            self.relations
        }
        fn exits(&self) -> &'static [(&'static str, &'static [&'static str])] {
            &[("fn_name", &["node", "sym"])]
        }
        fn reads(&self) -> &'static [&'static str] {
            &[]
        }
        fn run(&self, call: &exec::ExecCall<'_>) -> Result<std::sync::Arc<dyn std::any::Any + Send + Sync>, String> {
            self.runs.fetch_add(1, Ordering::Relaxed);
            let field_text = forms::form("tape.field_text").ok_or("no tape.field_text")?;
            let args = ["function_definition", "/", "name"];
            let sub = forms::FormCall { batch: call.batch(), keys: None, reads: &[], args: &args, texts: call.call.texts };
            let mut rows = forms::FormRows::new(2);
            field_text.rows(&sub, 0, &mut rows)?;
            Ok(std::sync::Arc::new(std::sync::Mutex::new(Some(rows))))
        }
        fn rows(&self, _batch: &crate::code_rule_dsl::facts::vtab::syntax::Batch, value: &(dyn std::any::Any + Send + Sync), _exit: usize, out: &mut forms::FormRows) -> Result<(), String> {
            let made = value.downcast_ref::<std::sync::Mutex<Option<forms::FormRows>>>().ok_or("a value of another executor")?;
            let rows = made.lock().unwrap().take().ok_or("fn_name read twice")?;
            *out = rows;
            Ok(())
        }
    }
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("src/pkg")).unwrap();
    std::fs::write(dir.path().join("src/pkg/a.py"), "def helper():\n    return 1\n\n\nclass Base:\n    def run(self):\n        return helper()\n").unwrap();
    let program = concat!(
        ".language python\n.scope include \"**/*.py\"\n",
        ".decl fn_node(n: node)\nfn_node(n) :- kind(n, \"function_definition\").\n",
        ".decl fn_name(n: node, s: symbol)\nfn_name(n, s) :- fn_node(n), field(n, \"name\", c), text(c, s).\n",
        ".decl named(s: symbol)\n.output named\nnamed(s) :- fn_name(_, s).\n",
    );
    // The cone's relations and their digests, as the program holds them.
    let v = crate::code_rule_dsl::logic::plan::corpus::combine_texts(&[program]).unwrap();
    let about = crate::code_rule_dsl::logic::program_image::About::of(&v);
    let g = crate::code_rule_dsl::logic::program_image::cones::Graph::of(&v, &about, &|_| false, &|_| None).unwrap();
    let cone = g.cone_of(&[g.rel("fn_name").unwrap()]).unwrap();
    // fn_node, fn_name, and what only they read of the core (its `kind`, derived from `node`).
    let held: BTreeSet<String> = cone.relations.iter().map(|r| g.name(*r).to_owned()).collect();
    assert!(held.contains("fn_node") && held.contains("fn_name"), "{held:?}");
    let relations: Vec<(&'static str, u64)> = cone.relations.iter().map(|r| (&*Box::leak(g.name(*r).to_owned().into_boxed_str()), g.digest(*r))).collect();
    let e: &'static FnNames = Box::leak(Box::new(FnNames { relations: Box::leak(relations.into_boxed_slice()), runs: AtomicUsize::new(0) }));
    exec::register(e);
    let (swapped, what) = crate::code_rule_dsl::logic::plan::corpus::swap_cones(&v).unwrap().expect("the cone is swapped");
    assert_eq!(what[0].rows, ["fn_name"]);
    assert_eq!(what[0].dropped.iter().cloned().collect::<BTreeSet<_>>(), held.iter().filter(|r| *r != "fn_name").cloned().collect::<BTreeSet<_>>());
    assert!(swapped.rules().all(|r| swapped.rel_name(r.head().rel()) != "fn_node"), "fn_node keeps no rule");
    let named = |out: &std::path::Path| {
        crate::code_rule_dsl::logic::plan::corpus::run(program, &dir.path().join("src"), None, out, "program", Binding::Cpu, 1 << 18).unwrap();
        let outputs = crate::code_rule_dsl::logic::plan::output::Outputs::open(out).unwrap();
        outputs.rows("named").iter().map(|r| r.get(0).to_string()).collect::<BTreeSet<_>>()
    };
    let by_executor = named(&dir.path().join("out-exec"));
    assert!(e.runs.load(Ordering::Relaxed) > 0, "the executor ran");
    let by_rules = {
        let _rules = crate::code_rule_dsl::logic::plan::corpus::switches::set(&[("RERAIL_CONES", "rules")]);
        named(&dir.path().join("out-rules"))
    };
    assert_eq!(by_executor, by_rules);
    assert_eq!(by_rules, ["helper".to_owned(), "run".to_owned()].into_iter().collect());
}

/// `python.scopes` (decision 0766, P1) makes python/scopes' cone in the reference graph's program: under
/// `internal_dead_code`'s policy (its scope's `data_layer/`), with the cone's exits output too (they are its exits
/// already, so the cone and its key are the program's), on files with each case the rules tell apart, every exit's rows
/// and the reference graph by the executor equal the rules' (`RERAIL_CONES=rules`), and the executor's cone has its key
/// (no report of it).
#[test]
fn the_scopes_executor_makes_its_cones_exits_and_the_graph() {
    let dir = tempfile::tempdir().unwrap();
    let files = [
        ("pkg/__init__.py", ""),
        (
            "pkg/a.py",
            r#"import os
import os.path
import numpy as np
from typing import Optional
from . import sibling
from .sub import thing as other
from .. import up
counter = 0
def bump():
    global counter
    print(counter)
    counter = counter + 1
    return counter
def later():
    print(total)
    global total
    total = 1
def outer():
    x = 1
    def inner():
        nonlocal x
        x = x + 1
        return x
    return inner
class C:
    f = len
    f = f
    name = __qualname__
    def m(self, a, b: int = 1, *args, c, **kw):
        return f, C, self.f, a, b, args, c, kw
    g = m
def comp(xs):
    ys = [y for y in xs if y]
    zs = [[a for a in y] for y in ys]
    w = [(t := v) for v in xs]
    d = {k: v for k, v in xs}
    return ys, zs, w, t, d
lam = lambda q, r=os.sep: q + r
def tp[T](v: T) -> T:
    return v
class K[U]:
    def get(self, u: U) -> U:
        return u
type Alias[V: int = int] = list[V]
def imp():
    import json
    from os import path as p
    return json, p
def ann(v: "Optional[C]", *, k: int = 0) -> "K[int]":
    return v
def typed(*xs: int, **kw: str):
    return xs, kw
try:
    pass
except ValueError as e:
    print(e)
for i, j in []:
    print(i, j)
with open("x") as fh:
    print(fh)
match counter:
    case [first, *rest]:
        print(first, rest)
    case {"k": val, **others}:
        print(val, others)
    case C(f=fv) as whole:
        print(fv, whole)
    case os.sep:
        pass
    case aa | bb:
        pass
a1, (b1, c1) = 1, (2, 3)
counter += 1
del lam
if counter:
    del a1
def later_del():
    z = 1
    del z
"#,
        ),
        ("pkg/b.py", "from pkg.a import C, bump\n\n\nclass D(C):\n    def m(self):\n        return super().m()\n\n\ndef main():\n    return bump() + D().m()\n"),
        (
            "pkg/e.py",
            r#"from pkg.b import D
from pkg import a as amod
class E(D, metaclass=type):
    size: int = 0
    label: "list[str]"
    def __init__(self, a, /, b: int = 1, *, c: str = "", **kw):
        self.size = a
        self.size.bit_length()
    def use(self, other: D):
        other.m()
        return missing(self.size), amod.bump()
def top():
    return E(1).use(D())
"#,
        ),
        ("pkg/broken.py", "def fine():\n    return 1\ndef broken(:\n    pass\n"),
    ];
    for (path, text) in files {
        let at = dir.path().join("src/data_layer").join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    let idc = std::fs::read_to_string(std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("../../src/code_rule_dsl/logic/programs/data_layer/internal_dead_code.rerail")).unwrap();
    let policy = idc.lines().find(|l| l.starts_with(".policy")).unwrap();
    let exits: &[(&str, &[&str])] = &[
        ("nameref", &["node", "symbol"]),
        ("param", &["node", "symbol", "number"]),
        ("param_list", &["node", "node"]),
        ("defn", &["node", "symbol", "node"]),
        ("asg", &["node", "symbol", "node", "node"]),
        ("tp_ref", &["node", "symbol"]),
        ("bind_only", &["node"]),
        ("look", &["node", "symbol", "node"]),
        ("binding", &["node", "symbol", "node", "symbol"]),
        ("del_site", &["node", "node", "node"]),
        ("del_unbinds", &["node", "node"]),
        // python/imports', made by python.scopes.
        ("impmod", &["node", "symbol"]),
        ("import_alias", &["node", "node", "symbol", "symbol", "symbol"]),
        // Additional python/scopes & python/imports exits read by packs (django, python-317).
        ("aug_target", &["node"]),
        ("bound_in", &["node", "symbol"]),
        ("decl", &["node", "symbol", "node"]),
        ("first_for", &["node", "node"]),
        ("ibind", &["node", "symbol", "symbol"]),
        ("modnode", &["doc", "node"]),
        ("module_text", &["node", "symbol"]),
        ("otgt", &["node", "symbol"]),
        ("rasg", &["node", "symbol", "node", "node"]),
        ("tgt", &["node"]),
        ("tscope", &["node", "node"]),
        ("walk", &["node", "symbol", "node"]),
        ("reference_def", &["node", "symbol"]),
        // python.refs' (P3).
        ("rf_ref_sym", &["doc", "symbol", "symbol", "symbol", "symbol", "symbol"]),
        ("rf_unq_sym", &["doc", "symbol", "symbol", "symbol", "symbol", "symbol"]),
        ("rf_sib_sym", &["doc", "symbol", "symbol"]),
        ("rf_named_sym", &["doc", "symbol", "symbol"]),
        ("rf_named_fn", &["doc", "symbol", "symbol"]),
        ("rf_named_class", &["doc", "symbol", "symbol", "symbol"]),
        ("rf_class_own", &["doc", "symbol", "symbol"]),
        ("rf_class_name", &["doc", "symbol"]),
        ("rf_nonclass_name", &["doc", "symbol"]),
        ("rf_class_named", &["doc", "symbol", "symbol", "symbol"]),
        ("rf_imported", &["doc", "symbol", "symbol", "symbol"]),
        ("rf_base", &["doc", "symbol", "number", "symbol", "symbol"]),
        ("rf_any_named", &["doc", "symbol"]),
        ("rf_member_import", &["doc", "symbol", "symbol"]),
        ("rf_member_key", &["doc", "symbol"]),
        ("rf_alias_target", &["doc", "symbol", "symbol"]),
        ("rf_aliased", &["doc", "symbol"]),
        ("rf_binder", &["doc", "symbol"]),
        ("rf_module_name", &["doc", "symbol"]),
        ("rf_field_key", &["doc", "symbol"]),
        ("rf_field_decl", &["doc", "symbol", "symbol", "symbol"]),
        ("rf_init_param", &["doc", "symbol", "symbol", "symbol"]),
        ("rf_init_named", &["doc", "symbol", "symbol"]),
        ("rf_declared", &["doc", "symbol", "symbol", "symbol"]),
        ("rf_bare_declared", &["doc", "symbol", "symbol"]),
        ("rf_doc_name", &["doc", "symbol"]),
        ("rf_opaque", &["doc", "symbol"]),
        ("rf_sym_open", &["doc", "symbol"]),
        ("rf_file_open", &["doc"]),
        // Made by rules from python.refs' exits, across files, and read by it (staged).
        ("rf_module_alias", &["doc", "symbol"]),
        ("reference_edge", &["symbol", "symbol", "symbol"]),
        ("reference_open", &["symbol"]),
    ];
    // Each exit copied to a relation of the test's own (`o_look(…) :- look(…)`), output: a reader more of a relation the
    // cone's exit already, so the cone is the dead-code program's (an output named as the annotation context exports,
    // `look`, would make its instance live).
    let mut program = format!("{policy}\n#include \"python/references.rerail\"\n");
    for &(n, types) in exits {
        let vars: Vec<String> = (0..types.len()).map(|i| format!("v{i}")).collect();
        let cols: Vec<String> = types.iter().enumerate().map(|(i, t)| format!("v{i}: {t}")).collect();
        let qual = if matches!(n, "rf_alias_target" | "rf_aliased" | "rf_binder" | "rf_module_alias" | "reference_edge" | "reference_open") {
            " cross_file"
        } else {
            ""
        };
        program.push_str(&format!(".decl o_{n}({}){qual}\no_{n}({}) :- {n}({}).\n.output o_{n}\n", cols.join(", "), vars.join(", "), vars.join(", ")));
    }
    let run = |out: &std::path::Path| -> BTreeMap<&str, BTreeSet<Vec<String>>> {
        // Chunks of a file or so each: an exit across files made in each chunk, over its files alone, differs.
        crate::code_rule_dsl::logic::plan::corpus::run(&program, &dir.path().join("src"), None, out, "program", Binding::Cpu, 64).unwrap();
        let outputs = crate::code_rule_dsl::logic::plan::output::Outputs::open(out).unwrap();
        exits.iter().map(|&(n, t)| (n, outputs.rows(&format!("o_{n}")).iter().map(|r| (0..t.len()).map(|c| r.get(c).to_string()).collect()).collect())).collect()
    };
    let runs = || crate::code_rule_dsl::logic::plan::corpus::cone_vm::exec::CONE_VM_RUNS.load(std::sync::atomic::Ordering::Relaxed);
    let before = runs();
    let by_executor = run(&dir.path().join("out-exec"));
    assert!(runs() > before, "cone_vm did not run: the swap did not compile and take the per-file cone");
    let by_rules = {
        let _rules = crate::code_rule_dsl::logic::plan::corpus::switches::set(&[("RERAIL_CONES", "rules")]);
        run(&dir.path().join("out-rules"))
    };
    let mut wrong = String::new();
    for &(n, _) in exits {
        let (e, r) = (&by_executor[n], &by_rules[n]);
        if r.is_empty() && !matches!(n, "tp_ref" | "reference_open" | "rf_sib_sym" | "rf_init_param" | "rf_init_named") {
            wrong.push_str(&format!("{n}: no rows by the rules\n"));
        }
        if e != r {
            wrong.push_str(&format!("{n}: executor only {:?}\n  rules only {:?}\n", e.difference(r).take(12).collect::<Vec<_>>(), r.difference(e).take(12).collect::<Vec<_>>()));
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
}

#[test]
fn cone_vm_virtual_span_cmp_is_or_within_scope_and_keyed_walk_match_rules() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("src");
    std::fs::create_dir_all(src.join("in_scope")).unwrap();
    std::fs::create_dir_all(src.join("out_scope")).unwrap();
    // Adjacent tokens (`g` immediately followed by `(1)`) guarantee `end(a) == start(b)` boundary rows for `e <= s`,
    // nested calls/identifiers exercise `is_or_in(c, c)` and `is_or_in(c, anc)`, and sequential calls exercise both
    // `hook_before` / `!hook_before` and the recursive shapes that must bail out of keyed walk when referencing
    // virtual step/guard relations.
    std::fs::write(
        src.join("in_scope/a.rs"),
        "fn f() {\n    let a = g(1);\n    let b = h(a);\n    let c = k(b);\n    let _ = c;\n}\n",
    )
    .unwrap();
    std::fs::write(
        src.join("out_scope/b.rs"),
        "fn z() {\n    let x = m(2);\n    let y = n(x);\n    let _ = y;\n}\n",
    )
    .unwrap();

    let program = r#"
.policy "cone-vm-virtual-parity" revision 1
.description "parity test for virtual span_cmp, is_or_within, scope_not fast path, and keyed_walk"
.language rust
.mode steer
.scope include "in_scope/**/*.rs"
.decl node(d: doc, n: node, k: symbol, s: number, e: number)
.decl doc(d: doc, p: symbol, l: symbol)
.decl kind(n: node, k: symbol)
.decl within(n: node, a: node)
.decl line(n: node, l: number)
.decl col(n: node, c: number)
.decl docof(n: node, d: doc)
.input node, doc, kind, within, line, col, docof

.decl hook_before(x: node, n: node)
hook_before(x, n) :- node(d, x, _, _, e), node(d, n, _, s, _), e <= s, sd = @doc(x), !rr_scope_not(sd).

.decl node_end_pos(n: node, e: number)
node_end_pos(n, e) :- node(_, n, _, _, e), sd = @doc(n), !rr_scope_not(sd).

.decl is_or_in(c: node, e: node)
is_or_in(c, c) :- kind(c, _), d = @doc(c), !rr_scope_not(d).
is_or_in(c, e) :- within(c, e), d = @doc(c), !rr_scope_not(d).

.decl call_node(n: node)
call_node(n) :- kind(n, "call_expression"), d = @doc(n), !rr_scope_not(d).

.decl fn_node(n: node)
fn_node(n) :- kind(n, "function_item"), d = @doc(n), !rr_scope_not(d).

.decl id_node(n: node)
id_node(n) :- kind(n, "identifier"), d = @doc(n), !rr_scope_not(d).

.decl args_node(n: node)
args_node(n) :- kind(n, "arguments"), d = @doc(n), !rr_scope_not(d).

.decl touch_before(a: node, b: node, e: number)
touch_before(a, b, e) :-
    id_node(a), args_node(b), hook_before(a, b), !hook_before(b, a),
    node_end_pos(a, e), node(d, b, _, s, _), e = s, !rr_scope_not(d).

.decl call_order(a: node, b: node)
call_order(a, b) :- call_node(a), call_node(b), hook_before(a, b), !hook_before(b, a).

.decl call_in_fn(c: node, e: node)
call_in_fn(c, e) :- call_node(c), is_or_in(c, e), call_node(e).
call_in_fn(c, e) :- call_node(c), is_or_in(c, e), fn_node(e).

.decl reach_step(m: node, e: node)
reach_step(m, m) :- call_node(m).
reach_step(m, e) :- reach_step(m, c), is_or_in(c, e).

.decl call_pair(a: node, b: node)
call_pair(a, b) :- call_node(a), call_node(b), a != b.

.decl reach_guard(m: node, n: node)
reach_guard(m, m) :- call_node(m).
reach_guard(m, n) :- reach_guard(m, c), call_pair(c, n), hook_before(c, n), !hook_before(n, c).

.decl o_touch(p: symbol, s1: number, e1: number, s2: number, e2: number)
o_touch(p, s1, e1, s2, e2) :- touch_before(a, b, _), node(d, a, _, s1, e1), node(d, b, _, s2, e2), doc(d, p, _).
.decl o_order(p: symbol, s1: number, s2: number)
o_order(p, s1, s2) :- call_order(a, b), node(d, a, _, s1, _), node(d, b, _, s2, _), doc(d, p, _).
.decl o_in_fn(p: symbol, s1: number, s2: number)
o_in_fn(p, s1, s2) :- call_in_fn(c, e), node(d, c, _, s1, _), node(d, e, _, s2, _), doc(d, p, _).
.decl o_reach_step(p: symbol, s1: number, s2: number)
o_reach_step(p, s1, s2) :- reach_step(m, e), node(d, m, _, s1, _), node(d, e, _, s2, _), doc(d, p, _).
.decl o_reach_guard(p: symbol, s1: number, s2: number)
o_reach_guard(p, s1, s2) :- reach_guard(m, n), node(d, m, _, s1, _), node(d, n, _, s2, _), doc(d, p, _).
.violation dummy_hit(at: node) code "dummy" "dummy"
dummy_hit(n) :- call_node(n).
.output o_touch, o_order, o_in_fn, o_reach_step, o_reach_guard
"#;

    let outs = ["o_touch", "o_order", "o_in_fn", "o_reach_step", "o_reach_guard"];
    let widths = [5usize, 3, 3, 3, 3];
    let run = |out: &std::path::Path| -> BTreeMap<&str, BTreeSet<Vec<String>>> {
        crate::code_rule_dsl::logic::plan::corpus::run(program, &src, None, out, "program", Binding::Cpu, 64).unwrap();
        let outputs = crate::code_rule_dsl::logic::plan::output::Outputs::open(out).unwrap();
        outs.iter()
            .zip(widths)
            .map(|(&n, w)| {
                (
                    n,
                    outputs
                        .rows(n)
                        .iter()
                        .map(|r| (0..w).map(|c| r.get(c).to_string()).collect())
                        .collect(),
                )
            })
            .collect()
    };

    // Verify that `hook_before`, `node_end_pos`, and `is_or_in` are actually virtualized into VM ops for this program
    // and that `reach_step` / `reach_guard` bail out of keyed walk to `StratumPlan::Recursive`.
    {
        use crate::code_rule_dsl::logic::plan::corpus::cone_vm::{
            compile::{compile_cone, discover_per_file_cones},
            ir::{Op, StratumPlan},
        };
        use crate::code_rule_dsl::logic::program_image::{About, analyses};
        let v = crate::code_rule_dsl::logic::rr::parse_version(program).expect("parse parity program");
        let about = About::of(&v);
        let strata = analyses::strata(&v, &about).expect("strata");
        let cones = discover_per_file_cones(&v, &about, &strata, &BTreeSet::new());
        assert!(!cones.is_empty(), "expected cone_vm to discover a per-file cone");
        let mut materialized: BTreeSet<String> = BTreeSet::new();
        let mut recursive_rels: BTreeSet<String> = BTreeSet::new();
        let mut has_pos_span_cmp = false;
        let mut has_neg_span_cmp = false;
        let mut has_node_end = false;
        let mut has_is_or_within = false;
        for c in &cones {
            let compiled = compile_cone(&v, &strata, c).expect("compile cone");
            for sp in &compiled.strata {
                let mut inspect_ops = |ops: &[Op]| {
                    for op in ops {
                        match op {
                            Op::NodeSpanCmp { neg: false, a_end: true, b_end: false, .. } => has_pos_span_cmp = true,
                            Op::NodeSpanCmp { neg: true, a_end: true, b_end: false, .. } => has_neg_span_cmp = true,
                            Op::NodeStart { is_end: true, .. } | Op::ScanNodeStart { is_end: true, .. } => {
                                has_node_end = true;
                            }
                            Op::CheckIsOrWithin { .. }
                            | Op::IsOrWithinAncestors { .. }
                            | Op::IsOrWithinDescendants { .. } => has_is_or_within = true,
                            _ => {}
                        }
                    }
                };
                match sp {
                    StratumPlan::NonRecursive { rules, .. } => {
                        for r in rules {
                            materialized.insert(compiled.rels[r.head_rel].name.clone());
                            inspect_ops(&r.ops);
                        }
                    }
                    StratumPlan::Recursive { heads, seed_rules, rec_rules } => {
                        for &rid in heads {
                            let name = compiled.rels[rid].name.clone();
                            materialized.insert(name.clone());
                            recursive_rels.insert(name);
                        }
                        for r in seed_rules.iter().chain(rec_rules.iter()) {
                            inspect_ops(&r.ops);
                        }
                    }
                    StratumPlan::KeyedWalk(kw) => {
                        materialized.insert(compiled.rels[kw.walk_rel].name.clone());
                    }
                }
            }
        }
        for vrel in ["hook_before", "node_end_pos", "is_or_in"] {
            assert!(!materialized.contains(vrel), "{vrel} must be virtualized, not materialized: {materialized:?}");
        }
        assert!(has_pos_span_cmp, "expected positive Op::NodeSpanCmp");
        assert!(has_neg_span_cmp, "expected negated Op::NodeSpanCmp");
        assert!(has_node_end, "expected Op::NodeStart/ScanNodeStart with is_end=true");
        assert!(has_is_or_within, "expected virtualized IsOrWithin op");
        assert!(
            recursive_rels.contains("reach_step") && recursive_rels.contains("reach_guard"),
            "reach_step and reach_guard must bail out of keyed walk into Recursive: {recursive_rels:?}"
        );
    }

    let runs = || crate::code_rule_dsl::logic::plan::corpus::cone_vm::exec::CONE_VM_RUNS.load(std::sync::atomic::Ordering::Relaxed);
    let before = runs();
    let by_vm = run(&dir.path().join("out-vm"));
    assert!(runs() > before, "cone_vm did not execute for virtual parity test");
    let by_rules = {
        let _rules = crate::code_rule_dsl::logic::plan::corpus::switches::set(&[("RERAIL_CONES", "rules")]);
        run(&dir.path().join("out-rules"))
    };

    for &n in &outs {
        assert!(!by_rules[n].is_empty(), "{n} should produce rows on in_scope/a.rs");
        assert!(
            by_vm[n].iter().all(|row| !row[0].contains("out_scope")),
            "{n} must exclude out_scope/b.rs via rr_scope_not: {:?}",
            by_vm[n]
        );
        assert_eq!(by_vm[n], by_rules[n], "cone_vm rows diverged from materialized rules for {n}");
    }
    // Reflexive `is_or_in(c, c)` and multi-hop `reach_step` / `reach_guard` rows must all be present.
    assert!(by_vm["o_in_fn"].iter().any(|r| r[1] == r[2]), "expected reflexive is_or_in(c, c) row: {:?}", by_vm["o_in_fn"]);
    assert!(by_vm["o_reach_step"].iter().any(|r| r[1] != r[2]), "expected non-seed reach_step rows: {:?}", by_vm["o_reach_step"]);
    assert!(by_vm["o_reach_guard"].iter().any(|r| r[1] != r[2]), "expected non-seed reach_guard rows: {:?}", by_vm["o_reach_guard"]);
}
