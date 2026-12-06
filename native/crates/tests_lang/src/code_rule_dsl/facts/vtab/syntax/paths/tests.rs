//! Node paths' tables and codes (decision 0722).

use crate::code_rule_dsl::language::{Family, GrammarDialect, base, tape_tag};

/// Every name a family's node path tables hold is a kind or field of one of its grammars: a table written for another
/// version of a grammar fails here, not as paths made longer by escapes.
#[test]
fn every_name_in_a_familys_path_tables_is_one_of_its_grammars() {
    let mut families: Vec<(Family, Vec<GrammarDialect>)> = Vec::new();
    for &d in GrammarDialect::all() {
        if tape_tag(d).is_none() {
            continue;
        }
        match families.iter_mut().find(|(f, _)| *f == Family::of(d)) {
            Some((_, ds)) => ds.push(d),
            None => families.push((Family::of(d), vec![d])),
        }
    }
    let mut wrong = Vec::new();
    for (family, dialects) in &families {
        let tables = base(*family).path_tables();
        let kind = |k: &str| dialects.iter().any(|d| d.kinds().kind_id(k) != 0);
        let field = |f: &str| f.is_empty() || dialects.iter().any(|d| d.kinds().field_id(f).is_some());
        for p in tables.parents {
            if !kind(p.kind) {
                wrong.push(format!("{family:?}: parent {}", p.kind));
            }
            for s in p.slots {
                if !field(s.field) {
                    wrong.push(format!("{family:?}: {}'s field {}", p.kind, s.field));
                }
                if !s.grouped && !s.kinds.is_empty() {
                    wrong.push(format!("{family:?}: {}.{} lists kinds but is not kind-grouped", p.kind, s.field));
                }
                wrong.extend(s.kinds.iter().filter(|k| !kind(k)).map(|k| format!("{family:?}: {}.{}'s kind {k}", p.kind, s.field)));
            }
        }
        wrong.extend(tables.lists.iter().filter(|k| !kind(k)).map(|k| format!("{family:?}: list {k}")));
        wrong.extend(tables.labels.iter().filter(|(n, _)| !n.strip_prefix('.').map_or_else(|| kind(n), field)).map(|(n, _)| format!("{family:?}: label of {n}")));
    }
    assert!(wrong.is_empty(), "names no grammar of the family has:\n{}", wrong.join("\n"));
}

use super::{Atoms, DocPaths, is_path_child};
use crate::code_rule_dsl::facts::core::{self, Built, Facts};
use crate::code_rule_dsl::facts::vtab::syntax::{Dialect, Projected, Shape};
use crate::code_rule_dsl::model::FileInput;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// A test's interning.
#[derive(Default)]
struct Interned(Mutex<(Vec<String>, HashMap<String, u32>)>);

impl Atoms for Interned {
    fn atom(&self, text: &str) -> u32 {
        let mut t = self.0.lock().unwrap();
        if let Some(&a) = t.1.get(text) {
            return a;
        }
        let a = t.0.len() as u32;
        t.0.push(text.to_owned());
        t.1.insert(text.to_owned(), a);
        a
    }
    fn text(&self, atom: u32) -> Option<String> {
        self.0.lock().unwrap().0.get(atom as usize).cloned()
    }
}

fn facts(label: &str, path: &str, source: &str) -> Arc<Facts> {
    let file = FileInput::new(path.to_owned(), label.to_owned(), Arc::new(source.to_owned().into()), None, None, "core").unwrap();
    let Ok(Built::Facts(facts)) = core::build(&file) else { panic!("{label}: no facts") };
    Arc::new(facts)
}

/// Each path child's word, by tape node, after checking that it decodes back to it.
fn round_trip(label: &str, path: &str, source: &str, atoms: &Interned) -> (Arc<Facts>, HashMap<u32, u64>, usize) {
    round_trip_some(label, path, source, atoms, false)
}

/// `round_trip`, where `widest` of the widest parent's children only its first, middle and last and the nodes below
/// them: a path costs its parents' children (`step_to`), so every child of a list of `n` is `n` squared.
fn round_trip_some(label: &str, path: &str, source: &str, atoms: &Interned, widest: bool) -> (Arc<Facts>, HashMap<u32, u64>, usize) {
    let facts = facts(label, path, source);
    let dialect = Dialect::new(core::facts_tag(&facts)).unwrap();
    let p = Projected::new(1, Arc::clone(&facts), Some(&dialect), Shape::Core, false, None);
    let paths = DocPaths::new(&p, &dialect, path).expect("ids by definition");
    let f = p.f();
    // The widest parent's children, and those of them taken.
    let mut kids: HashMap<u32, Vec<u32>> = HashMap::new();
    for x in 0..f.len() as u32 {
        if let Some(q) = f.parent(x) {
            kids.entry(q).or_default().push(x);
        }
    }
    let wide = kids.iter().max_by_key(|(_, k)| k.len()).map(|(&q, k)| (q, k.clone()));
    let taken = |x: u32| {
        let Some((q, k)) = wide.as_ref().filter(|_| widest) else { return true };
        let mut up = x;
        while let Some(parent) = f.parent(up) {
            if parent == *q {
                return [k[0], k[k.len() / 2], k[k.len() - 1]].contains(&up);
            }
            up = parent;
        }
        true
    };
    let mut words = HashMap::new();
    let mut anchored = 0;
    for x in (0..f.len() as u32).filter(|&x| taken(x)) {
        // Only the root and nodes on path children all the way up: the paths' tree.
        let mut up = x;
        let mut reached = true;
        while let Some(q) = f.parent(up) {
            if !is_path_child(f, up) {
                reached = false;
                break;
            }
            up = q;
        }
        if !reached {
            continue;
        }
        let word = paths.encode(&p, &dialect, atoms, x).unwrap_or_else(|| panic!("{label}: no path for node {x} ({})", dialect.name(f, x)));
        anchored += usize::from(atoms.text((word >> 32) as u32).unwrap().contains("\t@"));
        assert_eq!(paths.decode(&p, &dialect, atoms, word), Some(x), "{label}: node {x} ({}) from its path", dialect.name(f, x));
        words.insert(x, word);
    }
    let mut distinct: Vec<u64> = words.values().copied().collect();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(distinct.len(), words.len(), "{label}: a word a node");
    (facts, words, anchored)
}

/// Every node the paths reach, in each language, decodes from its path to itself, and no two share a word; a deep
/// tree and a long list are placed under anchors and still fit their words (of the long list, its first, middle and
/// last elements: each path costs its parents' children, so all 70,000 would cost 70,000 squared).
#[test]
fn a_node_path_decodes_to_its_node_in_every_language() {
    // 300 parentheses are one only-child run: its steps fit a word (gamma(300)), no anchor.
    let deep = format!("x = {}1{}\n", "(".repeat(300), ")".repeat(300));
    // 300 sums each nested in the right of the one above: each level its own steps, so anchors.
    let sums = format!("x = {}1{}\n", "(1 + ".repeat(300), ")".repeat(300));
    let long = format!("y = [{}]\n", (0..70_000).map(|i| i.to_string()).collect::<Vec<_>>().join(", "));
    let cases: &[(&str, &str, &str)] = &[
        ("python", "pkg/a.py", "import os\nclass C:\n    x = 1\n    def m(self, a, b=2):\n        if a:\n            return b\n        elif b:\n            pass\n        else:\n            raise E()\n        # note\n        return [i for i in a]\n"),
        ("python", "pkg/deep.py", &deep),
        ("python", "pkg/sums.py", &sums),
        ("python", "pkg/long.py", &long),
        ("typescript", "src/a.ts", "export function A(x: number): string { if (x) { return `${x}`; } return ''; }\nexport class Z { f() { return 1; } }\n"),
        ("rust", "src/a.rs", "impl S { fn a(&self) -> u32 { match self.x { 1 => 2, _ => 3 } } }\nmod m { pub fn g() -> u32 { 1 } }\n"),
        ("php", "a.php", "<?php\nfunction f($a) { if ($a) { return 1; } else { return 2; } }\nclass K { public function m() { echo 'x'; } }\n"),
        ("c", "a.c", "int f(int a) { if (a) { return 1; } return 0; }\nstruct S { int x; };\n"),
        ("go", "a.go", "package main\nfunc f(a int) int { if a > 0 { return 1 }; return 0 }\n"),
        ("java", "A.java", "class A { int f(int a) { if (a > 0) { return 1; } return 0; } }\n"),
        ("sql", "a.sql", "SELECT a, b FROM t WHERE a = 1;\nCREATE TABLE u (x INT);\n"),
        ("json", "a.json", "{\"a\": [1, 2, {\"b\": null}], \"c\": \"d\"}\n"),
    ];
    let atoms = Interned::default();
    for &(label, path, source) in cases {
        let (_, words, anchored) = round_trip_some(label, path, source, &atoms, path.contains("long"));
        assert!(words.len() > 5, "{label}: {} paths", words.len());
        if path.contains("sums") || path.contains("long") {
            assert!(anchored > 0, "{label} {path}: anchors placed");
        } else {
            assert_eq!(anchored, 0, "{label} {path}: no anchor where every path fits its word");
        }
    }
}

/// Each step read from the tape (TS-001: format 17's E list, its held places, a node and its next sibling) is the
/// step counted among its parent's children (`Steps::of`, what a path is decoded by), in each language, and so is
/// each step read from the list made in the facts (`EOrds::of`, for a tape without one). A Python tape holds its
/// writer's list. Of a 70,000-element list too: no step counts its siblings.
#[test]
fn each_step_from_the_tapes_list_is_the_step_counted_among_its_siblings() {
    let long = format!("y = [{}]\n", (0..70_000).map(|i| i.to_string()).collect::<Vec<_>>().join(", "));
    let cases: &[(&str, &str, &str)] = &[
        ("python", "pkg/a.py", "import os\nclass C:\n    x = 1\n    y: int = 2\n    def m(self, a, b=2, *c, d, **e):\n        if a:\n            return b\n        elif b:\n            pass\n        else:\n            raise E()\n        # note\n        for i in a:\n            x = 1\n            y = 2\n        @dec\n        def g(): pass\n        class D: pass\n        return [i for i in a if i if not i]\n"),
        ("python", "pkg/long.py", &long),
        ("typescript", "src/a.ts", "export function A(x: number): string { if (x) { return `${x}`; } return ''; }\nexport class Z { f() { return 1; } g() {} }\n"),
        ("rust", "src/a.rs", "impl S { fn a(&self) -> u32 { match self.x { 1 => 2, _ => 3 } } }\nmod m { pub fn g() -> u32 { 1 } }\n"),
        ("php", "a.php", "<?php\nfunction f($a) { if ($a) { return 1; } else { return 2; } }\nclass K { public function m() { echo 'x'; } }\n"),
        ("c", "a.c", "int f(int a) { if (a) { return 1; } return 0; }\nstruct S { int x; };\nvoid g(const volatile int a, const char *b);\n"),
        ("swift", "a.swift", "struct P {\n    let a = 1, b = 2\n    var c: Int = 3\n    private static let d = 4\n}\n"),
        ("go", "a.go", "package main\nfunc f(a int) int { if a > 0 { return 1 }; return 0 }\n"),
        ("java", "A.java", "class A { int f(int a) { if (a > 0) { return 1; } return 0; } }\n"),
        ("sql", "a.sql", "SELECT a, b FROM t WHERE a = 1;\nCREATE TABLE u (x INT);\n"),
        ("json", "a.json", "{\"a\": [1, 2, {\"b\": null}], \"c\": \"d\"}\n"),
    ];
    for &(label, path, source) in cases {
        let facts = facts(label, path, source);
        let dialect = Dialect::new(core::facts_tag(&facts)).unwrap();
        let p = Projected::new(1, Arc::clone(&facts), Some(&dialect), Shape::Core, false, None);
        let tape = DocPaths::new(&p, &dialect, path).expect("ids by definition");
        let made = DocPaths::new(&p, &dialect, path).unwrap().with_made_eords(&p, &dialect);
        if label == "python" {
            assert!(tape.eords(&p, &dialect).is_tape(), "{label} {path}: the tape holds its writer's E list");
        }
        for (how, paths) in [("tape", &tape), ("made", &made)] {
            let (bad, n) = super::steps_unlike_counted(&p, &dialect, paths.eords(&p, &dialect));
            assert!(n > 5, "{label} {path}: {n} steps");
            let f = p.f();
            let plan = super::e_plan(core::facts_tag(&facts)).unwrap();
            let lang = rerail_tape_format::f16::lang(core::facts_tag(&facts)).unwrap();
            let named = |c: u32| lang.named_codes().get(c as usize / 64).is_some_and(|w| w >> (c % 64) & 1 != 0);
            let shown: Vec<String> = bad.iter().take(8).map(|&x| {
                let q = f.parent(x).unwrap();
                let pe = lang.table().entry(f.tape_code(q));
                format!("{x} {} in {} field {} place {} tape {:?} made {:?}; plan slot {:?} (parent tape kind {} dialect code {}), named {}", dialect.name(f, x), dialect.name(f, q), f.field(x), f.place(x), tape.eords(&p, &dialect).ordinal_of(f, x), made.eords(&p, &dialect).ordinal_of(f, x), plan.slot(pe.kind, f.field(x)), pe.kind, dialect.path_parent(f, q).is_some(), named(f.tape_code(x)))
            }).collect();
            assert!(bad.is_empty(), "{label} {path} ({how}): {} of {n} steps not the counted one:\n{}", bad.len(), shown.join("\n"));
        }
    }
}

/// A document's granules cut a granule at a time (`granules::granule_cut`: no node's id table) are the id table's
/// cut (`number_keyed`): the same starts, ends, parents and keys, from the tape's granule list (TS-002), in every
/// grammar.
#[test]
fn a_documents_granules_cut_alone_are_the_tables() {
    use crate::code_rule_dsl::facts::vtab::syntax::granules;
    let cases: &[(&str, &str, &str)] = &[
        ("python", "pkg/a.py", "import os\nX = 1\nclass C:\n    x = 1\n    @dec\n    def m(self):\n        def inner(): pass\n        return 1\n    class D:\n        def n(self): pass\n@other\ndef f(): pass\nprint(f())\nprint(f())\n"),
        ("typescript", "src/a.ts", "export function A(x: number): string { return `${x}`; }\nexport class Z { f() { return 1; } g() {} }\nconst App = () => 1;\nexport const B = 2;\n"),
        ("rust", "src/a.rs", "impl S { fn a(&self) -> u32 { 1 } }\nimpl T for S { fn b(&self) {} }\nmod m { pub fn g() -> u32 { 1 } }\nuse a::b;\n"),
        ("php", "a.php", "<?php\nfunction f($a) { return 1; }\nclass K { public $p = 1; public function m() { echo 'x'; } }\n"),
        ("c", "a.c", "int f(int a) { return 0; }\nstruct S { int x; };\nint g;\n"),
        ("go", "a.go", "package main\nimport \"fmt\"\nfunc f(a int) int { return 0 }\ntype T struct{}\nfunc (t T) M() {}\n"),
        ("java", "A.java", "class A { int x; int f(int a) { return 0; } class B { void g() {} } }\n"),
        ("sql", "a.sql", "SELECT a FROM t;\nCREATE TABLE u (x INT);\nCREATE VIEW v AS SELECT 1;\n"),
        ("json", "a.json", "{\"a\": [1, 2, {\"b\": null}], \"c\": \"d\"}\n"),
        ("swift", "a.swift", "struct P {\n    let a = 1, b = 2\n    func m() {}\n}\nclass Q { func n() {} }\n"),
    ];
    for &(label, path, source) in cases {
        let facts = facts(label, path, source);
        let dialect = Dialect::new(core::facts_tag(&facts)).unwrap();
        let p = Projected::new(1, Arc::clone(&facts), Some(&dialect), Shape::Core, false, None);
        let want = granules::table_cut(&p, &dialect);
        assert!(want.0.granules() > 1 || label == "json", "{label}: {} granules", want.0.granules());
        assert!(p.f().held_g_len().is_some(), "{label} {path}: the tape holds its writer's granule list");
        let got = granules::granule_cut(&p, &dialect).expect("the tape's list, no fold");
        assert_eq!(got, want, "{label} {path}");
    }
}

/// A granule's key names it by its kind's rules (`granules::name`): a wrapper by what it wraps, a definition by its
/// name, `impl T for U`, a SQL statement by its object, an import by its text with its spaces made one, a declaration
/// by what it binds, a nameless one by its text's digest. Pinned, each language's keys as they were spelled.
#[test]
fn granule_keys_name_each_kind_by_its_rules() {
    use crate::code_rule_dsl::facts::vtab::syntax::granules;
    let cases: [(&str, &str, &str); 6] = [
        ("python", "a.py", "import os,   sys\n@dec\ndef f():\n    pass\nclass C:\n    x = 1\n    def m(self):\n        pass\nprint(1)\n"),
        ("javascript", "a.js", "export function g() {}\nconst a = 1, b = 2;\nclass K { f = 1; #p = 2; m() {} }\nx.y = 3;\n"),
        ("typescript", "a.ts", "export const z = 1;\ninterface I { a: number }\ntype T = string;\n"),
        ("rust", "a.rs", "use std::io;\nimpl Display for Foo { fn fmt(&self) {} }\nstruct S;\nfn main() { let x = 1; }\n"),
        ("php", "a.php", "<?php\nclass P { public $v = 1; function q() {} }\n"),
        ("sql", "a.sql", "CREATE TABLE   t (a int);\nCREATE VIEW v AS SELECT 1;\n"),
    ];
    let mut got = Vec::new();
    for (label, path, source) in cases {
        let facts = facts(label, path, source);
        let dialect = Dialect::new(core::facts_tag(&facts)).unwrap();
        let p = Projected::new(1, Arc::clone(&facts), Some(&dialect), Shape::Core, false, None);
        let (_, keys) = granules::table_cut(&p, &dialect);
        got.extend(keys.iter().map(|k| format!("{label}\t{k}")));
    }
    let want: &[&str] = &[
        "python\t",
        "python\t/import_statement:import os, sys#0",
        "python\t/decorated_definition:f#0",
        "python\t/class_definition:C#0",
        "python\t/class_definition:C#0/expression_statement:x#0",
        "python\t/class_definition:C#0/function_definition:m#0",
        "python\t/expression_statement:d287bb7f9d15abdc#0",
        "javascript\t",
        "javascript\t/export_statement:g#0",
        "javascript\t/lexical_declaration:b,a#0",
        "javascript\t/class_declaration:K#0",
        "javascript\t/class_declaration:K#0/field_definition:f#0",
        "javascript\t/class_declaration:K#0/field_definition:#p#0",
        "javascript\t/class_declaration:K#0/method_definition:m#0",
        "javascript\t/expression_statement:addffcf3f1e2f09d#0",
        "typescript\t",
        "typescript\t/export_statement:z#0",
        "typescript\t/interface_declaration:I#0",
        "typescript\t/type_alias_declaration:T#0",
        "rust\t",
        "rust\t/use_declaration:use std::io;#0",
        "rust\t/impl_item:Display for Foo#0",
        "rust\t/impl_item:Display for Foo#0/function_item:fmt#0",
        "rust\t/struct_item:S#0",
        "rust\t/function_item:main#0",
        "php\t",
        "php\t/php_tag:fe5bcb54c56e0b9f#0",
        "php\t/class_declaration:P#0",
        "php\t/class_declaration:P#0/property_declaration:$v#0",
        "php\t/class_declaration:P#0/method_declaration:q#0",
        "sql\t",
        "sql\t/statement:t#0",
        "sql\t/statement:v#0",
    ];
    assert_eq!(got, want);
}

/// A path's anchors are of its own chain (decision 0722 §5, amended): a path in a deep granule is made from its own
/// chain alone, and a shallow node beside the deep ones keeps the granule's start as its base, whatever anchors
/// the deep nodes below their common ancestors need. The granule's walk placed anchors from every node of it, so an
/// edit deep in a granule moved its shallow nodes' paths, and the walk read the whole granule for one path (2.2 s of
/// the dead-code program's run on `all`).
#[test]
fn a_path_in_a_deep_granule_makes_its_own_chains_steps_alone() {
    let sums = format!("x = {}1{}\n", "(1 + ".repeat(300), ")".repeat(300));
    let facts = facts("python", "pkg/sums.py", &sums);
    let dialect = Dialect::new(core::facts_tag(&facts)).unwrap();
    let p = Projected::new(1, Arc::clone(&facts), Some(&dialect), Shape::Core, false, None);
    let paths = DocPaths::new(&p, &dialect, "pkg/sums.py").unwrap();
    let f = p.f();
    // The deepest node the paths reach: the innermost `1`.
    let reached = |x: u32| {
        let mut up = x;
        while let Some(q) = f.parent(up) {
            if !is_path_child(f, up) {
                return None;
            }
            up = q;
        }
        Some(x)
    };
    let depth = |x: u32| std::iter::successors(Some(x), |&y| f.parent(y)).count();
    let x = (0..f.len() as u32).filter_map(reached).max_by_key(|&x| depth(x)).unwrap();
    let atoms = Interned::default();
    let word = paths.encode(&p, &dialect, &atoms, x).unwrap();
    assert!(atoms.text((word >> 32) as u32).unwrap().contains("\t@"), "the deep node's path is under anchors");
    assert_eq!(paths.decode(&p, &dialect, &atoms, word), Some(x));
    // The assignment's target, `x`, in the same granule: its base is the granule's start, no anchor.
    let target = (0..f.len() as u32).filter_map(reached).find(|&y| f.text(y) == "x").unwrap();
    let shallow = paths.encode(&p, &dialect, &atoms, target).unwrap();
    assert!(!atoms.text((shallow >> 32) as u32).unwrap().contains("\t@"), "a shallow node's path has no anchor");
    assert_eq!(paths.decode(&p, &dialect, &atoms, shallow), Some(target));
}

#[test]
fn an_edit_in_one_function_leaves_another_functions_paths() {
    let before = "def f(a):\n    x = a\n    return x\n\ndef g(b):\n    if b:\n        return b(1, 2)\n    return 0\n";
    let after = "def f(a):\n    print(a)\n    x = a + 1\n    return x\n\ndef h():\n    pass\n\ndef g(b):\n    if b:\n        return b(1, 2)\n    return 0\n";
    let atoms = Interned::default();
    let (fa, wa, _) = round_trip("python", "m.py", before, &atoms);
    let (fb, wb, _) = round_trip("python", "m.py", after, &atoms);
    let in_g = |facts: &Facts, words: &HashMap<u32, u64>| {
        let g_at = facts.source.find("def g").unwrap() as u32;
        facts.alone(|f| {
            let mut out: Vec<(u64, String)> = words.iter().filter(|&(&x, _)| f.span(x).0 >= g_at).map(|(&x, &w)| (w, f.text(x).to_owned())).collect();
            out.sort();
            out
        })
    };
    let (ga, gb) = (in_g(&fa, &wa), in_g(&fb, &wb));
    assert!(ga.len() > 8, "g's paths: {}", ga.len());
    assert_eq!(ga, gb, "g's paths after an edit to f and a function added");
}

/// A small file's paths fit their words with no anchor: its steps are coded by its language's tables, none escaped.
#[test]
fn a_small_files_paths_need_no_anchor() {
    let source = "def f(x):\n    return g(x, 1)\n\nclass C:\n    def m(self):\n        return g(2)\n";
    let atoms = Interned::default();
    let (facts, words, anchored) = round_trip("python", "a.py", source, &atoms);
    if anchored > 0 {
        let dialect = Dialect::new(core::facts_tag(&facts)).unwrap();
        let p = Projected::new(1, Arc::clone(&facts), Some(&dialect), Shape::Core, false, None);
        let f = p.f();
        let mut lines = Vec::new();
        for (&x, &w) in &words {
            if let Some(q) = f.parent(x) {
                lines.push(format!("{} > {}: low bits {:x}, base {:?}", dialect.name(f, q), dialect.name(f, x), w as u32, atoms.text((w >> 32) as u32)));
            }
        }
        lines.sort();
        panic!("{anchored} paths under anchors:\n{}", lines.join("\n"));
    }
}

/// A path is spelled (decision 0722 §4) by its file, its units (a granule's name; `#k` only where siblings of its
/// parent share it) and its steps (a field's label, else a kind's; `#k` only where siblings are spelled alike).
#[test]
fn a_path_is_spelled_by_its_units_and_labelled_steps() {
    let source = "class C:\n    def m(self):\n        if a:\n            return 1\n        return 2\n\ndef f():\n    pass\n\ndef f():\n    pass\n";
    let facts = facts("python", "pkg/mod.py", source);
    let dialect = Dialect::new(core::facts_tag(&facts)).unwrap();
    let p = Projected::new(1, Arc::clone(&facts), Some(&dialect), Shape::Core, false, None);
    let paths = DocPaths::new(&p, &dialect, "pkg/mod.py").unwrap();
    let f = p.f();
    let mut spelled: Vec<String> = (0..f.len() as u32).filter(|&x| f.named(x)).filter_map(|x| paths.spell(&p, &dialect, x)).collect();
    spelled.sort();
    for want in [
        "pkg/mod.py::C.m",
        "pkg/mod.py::C.m/body.if",
        "pkg/mod.py::C.m/body.if.cond",
        "pkg/mod.py::C.m/body.if.then.return",
        "pkg/mod.py::C.m/body.return",
        "pkg/mod.py::C.m/params",
        "pkg/mod.py::f#0",
        "pkg/mod.py::f#1",
    ] {
        assert!(spelled.iter().any(|s| s == want), "{want} among {spelled:#?}");
    }
    assert!(!spelled.iter().any(|s| s.contains("::C#") || s.contains("m#")), "one C and one m: no ordinal {spelled:#?}");
}

/// Measured, not checked (decision 0722 §2, what a step costs; run by hand): over the `.py` files under
/// `RERAIL_MEASURE_PATHS` (the first `RERAIL_MEASURE_FILES`, 2,000 unless set; `RERAIL_MEASURE_LANG` and
/// `RERAIL_MEASURE_EXT` for another language's, python and py unless set), every path node's path as `encode`
/// makes it (E, its steps from its parents' children, nothing kept but its bases), against the reads a step by its
/// place would take (A: each chain node's field, place and kind); and, a step at a time, where E's ordinal is not the
/// place the tape holds (what a column of E's ordinals would hold).
#[test]
#[ignore]
fn measure_e_steps() {
    use std::hint::black_box;
    use std::time::Instant;
    let Ok(root) = std::env::var("RERAIL_MEASURE_PATHS") else { return };
    let limit: usize = std::env::var("RERAIL_MEASURE_FILES").ok().and_then(|v| v.parse().ok()).unwrap_or(2000);
    let lang = std::env::var("RERAIL_MEASURE_LANG").unwrap_or_else(|_| "python".to_owned());
    let ext = std::env::var("RERAIL_MEASURE_EXT").unwrap_or_else(|_| "py".to_owned());
    let mut files = Vec::new();
    let mut todo = vec![std::path::PathBuf::from(&root)];
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                todo.push(p);
            } else if p.extension().is_some_and(|x| *x == *ext) {
                files.push(p);
            }
        }
    }
    files.sort();
    files.truncate(limit);
    let atoms = Interned::default();
    #[derive(Default)]
    struct Tally {
        files: usize,
        nodes: u64,
        steps: u64,
        ns_doc: u128,
        ns_e: u128,
        ns_a: u128,
        ns_place: u128,
        ns_field: u128,
        ns_parent: u128,
        siblings_e: u64,
        // Steps: in a kind-grouped slot; whose ordinal E codes (grouped, or a slot holding more than one child); whose
        // E ordinal is not the held place; by E ordinal 0, under 16, under 256, more.
        grouped: u64,
        coded: u64,
        differ: u64,
        differ_grouped: u64,
        ord_buckets: [u64; 4],
        // A parent of more than 100 path children: steps under one, and the nanoseconds of E's paths below one.
        wide_steps: u64,
        // Steps whose parent has a child in a field its table lacks (or no table): all, and those whose own slot the
        // table lists (their slot's width is the parent's fact, not their own).
        escaped: u64,
        escaped_listed: u64,
        no_table: u64,
        // "Its slot holds more than one child" read from the node alone (its ordinal in its field is over 0, or its next
        // path sibling is in its field): wrong against the count of the slot's children.
        held_wrong: u64,
        // The files whose tapes hold the writer's E list; E from a list made here (no tape's): its words against the
        // tape's, its time, the pass that makes the list (the writer's work), and the list's entries.
        tape_lists: u64,
        ns_tape: u128,
        ns_eords: u128,
        word_differs: u64,
        entries: u64,
        escaped_parents: u64,
        // The tapes' bytes and their E lists' (16 bytes, two starts arrays of a u32 a 1,024 nodes and one, 8 bytes an
        // entry); the steps that search the list (each coded step: no bit says which have an entry) and their time,
        // against the held place read at the same steps.
        tape_bytes: u64,
        list_bytes: u64,
        // Steps from the tape's list that are not the step counted among their siblings (`steps_unlike_counted`).
        unlike: u64,
        // The granule cut: the id table's (`table_cut`), a granule at a time from the walk and from the tape's list,
        // their times; the files whose tape holds the list; the cuts not the table's.
        ns_cut_table: u128,
        ns_writer_e: u128,
        ns_writer_both: u128,
        writer_nodes: u64,
        ns_cut_tape: u128,
        g_lists: u64,
        cut_unlike: u64,
        granules: u64,
        searched: u64,
        ns_search: u128,
        ns_search_place: u128,
    }
    let mut t = Tally::default();
    let mut worst: Vec<(u128, String, u64)> = Vec::new();
    for path in &files {
        let Ok(source) = std::fs::read_to_string(path) else { continue };
        let rel = path.strip_prefix(&root).unwrap().to_string_lossy().into_owned();
        let file = FileInput::new(rel.clone(), lang.clone(), Arc::new(source.into()), None, None, "core").unwrap();
        let Ok(Built::Facts(facts)) = core::build(&file) else { continue };
        let facts = Arc::new(facts);
        let dialect = Dialect::new(core::facts_tag(&facts)).unwrap();
        let p = Projected::new(1, Arc::clone(&facts), Some(&dialect), Shape::Core, false, None);
        {
            use crate::code_rule_dsl::facts::vtab::syntax::granules;
            let start = Instant::now();
            let want = black_box(granules::table_cut(&p, &dialect));
            t.ns_cut_table += start.elapsed().as_nanos();
            t.granules += want.0.granules() as u64;
            let start = Instant::now();
            let tape = black_box(granules::granule_cut(&p, &dialect));
            t.ns_cut_tape += start.elapsed().as_nanos();
            t.g_lists += u64::from(p.f().held_g_len().is_some());
            // The writer's pass over the stored home: the E list alone, and with the granule list.
            if let Some((home, lang)) = facts.tape.as_ref().and_then(|d| d.in_place().ok()).zip(rerail_tape_format::f16::lang(core::facts_tag(&facts))) {
                use rerail_tape_format::f16::g17;
                // As the writer sees it: before the lists, its header naming none.
                let stored = home.0[g17::home_end(home.0).next_multiple_of(8)..].to_vec();
                let mut home = home.0[..g17::home_end(home.0)].to_vec();
                home[g17::E_AT..g17::E_AT + 4].fill(0);
                let home = &home[..];
                let at = home.len().next_multiple_of(8);
                let start = Instant::now();
                let alone = black_box(g17::e_list_alone(home, lang, at));
                let mid = Instant::now();
                let both = black_box(g17::e_list(home, lang, at));
                assert!(alone.is_ok() && both.is_ok(), "{rel}: the writer's pass over its home: {:?}", alone.as_ref().err());
                assert_eq!(both.as_ref().ok().cloned().flatten().as_deref(), Some(&stored[..]), "{rel}: the pass makes the lists stored");
                {
                    t.ns_writer_e += (mid - start).as_nanos();
                    t.ns_writer_both += mid.elapsed().as_nanos();
                    t.writer_nodes += p.f().len() as u64;
                }
            }
            for got in [tape].into_iter().flatten() {
                if got != want {
                    t.cut_unlike += 1;
                    if t.cut_unlike <= 3 {
                        eprintln!("cut differs: {rel}: {} granules against {}", got.0.granules(), want.0.granules());
                    }
                }
            }
        }
        let start = Instant::now();
        let Some(paths) = DocPaths::new(&p, &dialect, &rel) else { continue };
        let _ = black_box(p.path_table(&dialect));
        t.ns_doc += start.elapsed().as_nanos();
        t.files += 1;
        let f = p.f();
        let table = p.path_table(&dialect).unwrap();
        // The path nodes: the root's, and nodes on path children all the way to a granule's start.
        let nodes: Vec<u32> = (0..f.len() as u32).filter(|&x| table.granule_of(x).is_some() && {
            let st = table.start_up(table.granule_of(x).unwrap()).0;
            let mut c = x;
            let mut ok = true;
            while c != st {
                if !is_path_child(f, c) { ok = false; break; }
                match f.parent(c) { Some(q) => c = q, None => { ok = false; break; } }
            }
            ok
        }).collect();
        // E from the tape's list.
        t.tape_lists += u64::from(paths.eords(&p, &dialect).is_tape());
        let start = Instant::now();
        let mut sink = 0u64;
        for &x in &nodes {
            sink = sink.wrapping_add(paths.encode(&p, &dialect, &atoms, x).unwrap_or(0));
        }
        let ns_e = start.elapsed().as_nanos();
        t.ns_e += ns_e;
        // The same nodes, their steps read from a list made here.
        let start = Instant::now();
        let fast = DocPaths::new(&p, &dialect, &rel).unwrap().with_made_eords(&p, &dialect);
        t.ns_eords += start.elapsed().as_nanos();
        let (entries, esc) = fast.eords(&p, &dialect).sizes();
        t.entries += entries as u64;
        t.escaped_parents += esc as u64;
        t.tape_bytes += facts.tape_bytes() as u64;
        t.list_bytes += (16 + 2 * 4 * (f.len().div_ceil(1024) + 1) + 8 * (entries + esc)) as u64;
        // The list's searches: each coded step's ordinal, against its place alone.
        let eo = paths.eords(&p, &dialect);
        let (bad, _) = super::steps_unlike_counted(&p, &dialect, eo);
        if t.unlike == 0 && !bad.is_empty() {
            eprintln!("unlike counted: {rel} {:?}", bad.iter().take(5).map(|&x| (x, dialect.name(f, x), f.parent(x).map(|q| dialect.name(f, q)), f.field(x))).collect::<Vec<_>>());
        }
        t.unlike += bad.len() as u64;
        let coded: Vec<u32> = nodes.iter().copied().filter(|&c| f.parent(c).is_some_and(|q| {
            let pc = dialect.path_parent(f, q);
            let grouped = pc.and_then(|pc| pc.slot(f.field(c)).map(|s| pc.slots[s].grouped)).unwrap_or(false);
            let mut same = 0;
            path_children_of(f, q, |_, fd| same += u32::from(fd == f.field(c)));
            grouped || same > 1
        })).collect();
        t.searched += coded.len() as u64;
        let start = Instant::now();
        for &c in &coded {
            sink = sink.wrapping_add(u64::from(eo.ordinal_of(f, c).0));
        }
        t.ns_search += start.elapsed().as_nanos();
        let start = Instant::now();
        for &c in &coded {
            sink = sink.wrapping_add(u64::from(f.place(c)));
        }
        t.ns_search_place += start.elapsed().as_nanos();
        let start = Instant::now();
        let words: Vec<Option<u64>> = nodes.iter().map(|&x| fast.encode(&p, &dialect, &atoms, x)).collect();
        t.ns_tape += start.elapsed().as_nanos();
        for (&x, w) in nodes.iter().zip(&words) {
            let want = paths.encode(&p, &dialect, &atoms, x);
            if *w != want {
                t.word_differs += 1;
                if t.word_differs <= 5 {
                    eprintln!("word differs: {rel} node {x} ({}): {w:?} against {want:?}", dialect.name(f, x));
                }
            }
        }
        // A's reads, down the same chains.
        let start = Instant::now();
        for &x in &nodes {
            let st = table.start_up(table.granule_of(x).unwrap()).0;
            let mut c = x;
            while c != st {
                let q = f.parent(c).unwrap();
                let slot = dialect.path_parent(f, q).and_then(|pc| pc.slot(f.field(c)));
                sink = sink.wrapping_add(u64::from(f.place(c))).wrapping_add(slot.unwrap_or(99) as u64).wrapping_add(dialect.name(f, c).len() as u64);
                c = q;
            }
        }
        t.ns_a += start.elapsed().as_nanos();
        // The bare reads, a node each.
        let start = Instant::now();
        for &x in &nodes {
            sink = sink.wrapping_add(u64::from(f.place(x)));
        }
        t.ns_place += start.elapsed().as_nanos();
        let start = Instant::now();
        for &x in &nodes {
            sink = sink.wrapping_add(u64::from(f.field(x)));
        }
        t.ns_field += start.elapsed().as_nanos();
        let start = Instant::now();
        for &x in &nodes {
            sink = sink.wrapping_add(u64::from(f.parent(x).unwrap_or(0)));
        }
        t.ns_parent += start.elapsed().as_nanos();
        black_box(sink);
        t.nodes += nodes.len() as u64;
        worst.push((ns_e, rel.clone(), nodes.len() as u64));
        // The steps, a node a step (its step from its parent).
        for &c in &nodes {
            let Some(q) = f.parent(c) else { continue };
            if table.granule_of(c).map(|g| table.start_up(g).0) == Some(c) {
                continue;
            }
            t.steps += 1;
            let (field, kind) = (f.field(c), dialect.name(f, c));
            let pc = dialect.path_parent(f, q);
            let grouped = pc.and_then(|pc| pc.slot(field).map(|s| pc.slots[s].grouped)).unwrap_or(false);
            let (mut kids, mut held, mut ord, mut ord_kind, mut past) = (0u64, 0u32, 0u32, 0u32, false);
            let mut escaped = pc.is_none();
            t.no_table += u64::from(pc.is_none());
            path_children_of(f, q, |x, fd| {
                kids += 1;
                escaped |= pc.is_some_and(|pc| pc.slot(fd).is_none());
                past |= x == c;
                if fd == field {
                    held += 1;
                    if !past {
                        ord += 1;
                        ord_kind += u32::from(dialect.name(f, x) == kind);
                    }
                }
            });
            if escaped {
                t.escaped += 1;
                t.escaped_listed += u64::from(pc.is_some_and(|pc| pc.slot(field).is_some()));
            }
            // The next path sibling, by subtree ends: one read where it is the next child.
            let (end, mut n) = (f.subtree_end(q), f.subtree_end(c));
            while n < end && !is_path_child(f, n) {
                n = f.subtree_end(n);
            }
            let next_same = n < end && f.field(n) == field;
            t.held_wrong += u64::from((ord > 0 || next_same) != (held > 1));
            // E reads its parent's children twice for this step, and again for each node below it on a chain.
            t.siblings_e += 2 * kids;
            if kids > 100 {
                t.wide_steps += 1;
            }
            let e = if grouped { Some(ord_kind) } else if held > 1 { Some(ord) } else { None };
            t.grouped += u64::from(grouped);
            if let Some(e) = e {
                t.coded += 1;
                t.ord_buckets[match e { 0 => 0, 1..16 => 1, 16..256 => 2, _ => 3 }] += 1;
                if e != f.place(c) {
                    t.differ += 1;
                    t.differ_grouped += u64::from(grouped);
                }
            }
        }
    }
    worst.sort_by_key(|a| std::cmp::Reverse(a.0));
    let per = |ns: u128, n: u64| ns as f64 / n.max(1) as f64;
    eprintln!("files {}  path nodes {}  steps {}", t.files, t.nodes, t.steps);
    eprintln!("doc setup    {:>8.1} ms total, {:>8.1} us a file", t.ns_doc as f64 / 1e6, per(t.ns_doc, t.files as u64) / 1e3);
    eprintln!("E encode     {:>8.1} ms total, {:>8.1} ns a node  (files whose tape holds the list: {})", t.ns_e as f64 / 1e6, per(t.ns_e, t.nodes), t.tape_lists);
    eprintln!("E (list made) {:>8.1} ms total, {:>8.1} ns a node  (words differing: {})", t.ns_tape as f64 / 1e6, per(t.ns_tape, t.nodes), t.word_differs);
    eprintln!("list made    {:>8.1} ms total, {:>8.1} ns a node of the files'; entries {} ({:.2}% of path nodes), escaped parents {}", t.ns_eords as f64 / 1e6, per(t.ns_eords, t.nodes), t.entries, 100.0 * t.entries as f64 / t.nodes.max(1) as f64, t.escaped_parents);
    eprintln!("steps from the list not the counted step: {}", t.unlike);
    eprintln!("writer's pass: the E list alone {:.2} ns a node, with the granule list {:.2} ns a node ({} nodes)", per(t.ns_writer_e, t.writer_nodes), per(t.ns_writer_both, t.writer_nodes), t.writer_nodes);
    eprintln!("granule cut: the table's {:.1} us a file, from the tape's list {:.1} us (files with one {}); cuts not the table's {}; granules {} (a list of {} bytes, {:.2}% of the tapes')", per(t.ns_cut_table, t.files as u64) / 1e3, per(t.ns_cut_tape, t.files as u64) / 1e3, t.g_lists, t.cut_unlike, t.granules, 8 * t.granules, 800.0 * t.granules as f64 / t.tape_bytes.max(1) as f64);
    eprintln!("tape bytes {}  E list bytes {} ({:.2}%)", t.tape_bytes, t.list_bytes, 100.0 * t.list_bytes as f64 / t.tape_bytes.max(1) as f64);
    eprintln!("steps searching the list {} ({:.1}% of steps): {:.1} ns a search, the place alone {:.1} ns", t.searched, 100.0 * t.searched as f64 / t.steps.max(1) as f64, per(t.ns_search, t.searched), per(t.ns_search_place, t.searched));
    eprintln!("A reads      {:>8.1} ms total, {:>8.1} ns a node", t.ns_a as f64 / 1e6, per(t.ns_a, t.nodes));
    eprintln!("a read alone: place {:.1} ns, field {:.1} ns, parent {:.1} ns", per(t.ns_place, t.nodes), per(t.ns_field, t.nodes), per(t.ns_parent, t.nodes));
    eprintln!("E siblings read a step (its own step only) {:.1}", t.siblings_e as f64 / t.steps.max(1) as f64);
    eprintln!("steps under a parent of >100 path children {} ({:.2}%)", t.wide_steps, 100.0 * t.wide_steps as f64 / t.steps.max(1) as f64);
    eprintln!("steps in a kind-grouped slot {} ({:.1}%); with an E ordinal {} ({:.1}%)", t.grouped, 100.0 * t.grouped as f64 / t.steps.max(1) as f64, t.coded, 100.0 * t.coded as f64 / t.steps.max(1) as f64);
    eprintln!("E ordinal not the held place {} ({:.1}% of steps; {} of them grouped)", t.differ, 100.0 * t.differ as f64 / t.steps.max(1) as f64, t.differ_grouped);
    eprintln!("steps under an escaped parent {} ({:.2}%; {} of them in a listed slot; {} under a parent with no table)", t.escaped, 100.0 * t.escaped as f64 / t.steps.max(1) as f64, t.escaped_listed, t.no_table);
    eprintln!("more than one in its slot, read from the node and its next sibling: wrong for {} steps", t.held_wrong);
    eprintln!("E ordinals: 0 {}, 1-15 {}, 16-255 {}, 256+ {}", t.ord_buckets[0], t.ord_buckets[1], t.ord_buckets[2], t.ord_buckets[3]);
    for (ns, file, n) in worst.iter().take(5) {
        eprintln!("worst E: {:>8.1} ms  {:>7} nodes  {:>8.1} ns a node  {file}", *ns as f64 / 1e6, n, per(*ns, *n));
    }
}

/// `paths::path_children`, as the measure reads it.
fn path_children_of(f: crate::code_rule_dsl::facts::core::FactsIn<'_>, q: u32, each: impl FnMut(u32, u16)) {
    super::path_children(f, q, each)
}
