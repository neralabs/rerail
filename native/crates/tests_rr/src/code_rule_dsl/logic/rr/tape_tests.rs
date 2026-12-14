//! `.rerail` tapes (decision 0061): the tree the parser builds, its errors, and its tape.

use rerail_blocks::vector::Vector;
use super::tape::{FIELD_NAMES, KIND_NAMES, Node};
use super::*;
use crate::code_rule_dsl::language::GrammarDialect;

/// The tree as decision 0061 draws it: one line per node, indented by depth, `field: kind`, a leaf's text after it,
/// anonymous tokens quoted.
fn render(src: &str, nodes: &[Node]) -> String {
    let mut depth = vec![0usize; nodes.len()];
    let mut out = String::new();
    for (i, node) in nodes.iter().enumerate() {
        depth[i] = node.parent.map_or(0, |p| depth[p as usize] + 1);
        let leaf = nodes.get(i + 1).is_none_or(|next| next.parent != Some(i as u32));
        let text = &src[node.start as usize..node.end as usize];
        let kind = if node.is_error() { "ERROR" } else { KIND_NAMES[usize::from(node.kind)] };
        let field = if node.field == 0 { String::new() } else { format!("{}: ", FIELD_NAMES[usize::from(node.field)]) };
        let line = if node.kind >= tape::FIRST_ANONYMOUS && !node.is_error() {
            format!("{field}{kind:?}")
        } else if leaf {
            format!("{field}{kind} {text}")
        } else {
            format!("{field}{kind}")
        };
        out.push_str(&format!("{}{line}\n", "  ".repeat(depth[i])));
    }
    out
}

/// Decision 0061's example, on a named-only tape (decision 0161): the tokens the grammar implies (`decl`, `(`, `,`, `:`,
/// `:-`, `!`, `)`, the clause's `.`) are left out (`docs/parser-generators/32-named-only-rr-tapes.md`). The
/// declaration's `.` is stored: its modifiers may hold a `.`.
#[test]
fn the_decisions_example_has_the_decisions_tree() {
    let src = "// Calls of eval.\n.decl bad(n: node)\nbad(c) :- kind(c, \"call\"), !safe(c).\n";
    let expected = r#"source_file
  comment // Calls of eval.
  declaration
    "."
    name: identifier bad
    columns: column_list
      column: column
        name: identifier n
        type: type
          name: identifier node
  clause
    head: head
      relation: identifier bad
      arguments: argument_list
        argument: variable c
    body: conjunction
      literal: atom
        relation: identifier kind
        arguments: argument_list
          argument: variable c
          argument: string "call"
      literal: negation
        operand: atom
          relation: identifier safe
          arguments: argument_list
            argument: variable c
"#;
    assert_eq!(render(src, &rerail_rr_syntax::engine_tape(src)), expected);
}

#[test]
fn terms_bodies_and_directives_read_as_the_decision_names_them() {
    let src = r#"#include "core.rerail"
.input a, b(IO=json, filename="x")
.type T <: symbol
.violation V(at: node) code {c} in "E[0-9]+" "message"
  fix safe rewrite "Use x"
  suppress noqa "E501", "E502" over {n}
.mode block
r(x, y) :- (a(x) ; b(x)), y = -1, z = -x, n ~ `eval($X)`, w = count : { c(_) }, s = join v by i sep "," : { d(v, i) }, q = @f(x) + 2 * 3.
"#;
    let tree = render(src, &rerail_rr_syntax::engine_tape(src));
    for line in [
        // Implied tokens are left out; `.input`, `safe`, `count`, `join` and the operators are stored.
        "include\n    path: string \"core.rerail\"",
        "io_directive\n    \".input\"\n    relation: io_relation\n      name: identifier a",
        "relation: io_relation\n      name: identifier b\n      parameters: raw_text IO=json, filename=\"x\"",
        "type_declaration\n    name: identifier T\n    definition: raw_text <: symbol",
        "code: code_column\n      column: identifier c\n      codes: string \"E[0-9]+\"",
        "fix: fix_line\n      \"fix\"\n      \"safe\"\n      relation: identifier rewrite\n      description: string \"Use x\"",
        "suppress: suppress_line\n      tool: identifier noqa\n      rule: string \"E501\"\n      rule: string \"E502\"\n      over: identifier n",
        "setting\n    \".\"\n    name: identifier mode\n    argument: identifier block",
        "literal: group\n        body: disjunction\n          alternative: conjunction",
        "right: number -1",
        "right: unary_expression\n          operand: variable x",
        "literal: pattern_match\n        subject: variable n\n        pattern: code_literal `eval($X)`",
        // An aggregate's `:` is stored (`by (k) : {` holds it beside the stored `)`).
        "right: aggregate\n          \":\"\n          body: conjunction",
        "right: aggregate\n          operator: \"join\"\n          value: variable v\n          \"by\"\n          key: variable i\n          \"sep\"\n          separator: string \",\"\n          \":\"",
        "right: binary_expression\n          left: functor_call\n            function: identifier f",
        "right: binary_expression\n            left: number 2\n            operator: \"*\"\n            right: number 3",
    ] {
        assert!(tree.contains(line), "{line}\nnot in\n{tree}");
    }
}

/// A bad statement is one ERROR leaf, and the statements after it are read.
#[test]
fn a_bad_statement_is_one_error_and_parsing_resumes() {
    let src = ".decl a(x: number)\na(1) :- b(.\n.decl c(x: number)\nc(2).\nd(,) .\ne(3).\n";
    let nodes = rerail_rr_syntax::engine_tape(src);
    let errors: Vec<&str> = nodes.iter().filter(|n| n.is_error()).map(|n| &src[n.start as usize..n.end as usize]).collect();
    assert_eq!(errors, ["a(1) :- b(.", "d(,) ."]);
    let statements: Vec<&str> = nodes.iter().filter(|n| n.parent == Some(0)).map(|n| KIND_NAMES.get(usize::from(n.kind)).copied().unwrap_or("ERROR")).collect();
    assert_eq!(statements, ["declaration", "ERROR", "declaration", "clause", "ERROR", "clause"]);
    // The file's error is the one running it gives.
    let (line, message) = syntax_error(src).expect("an error");
    assert_eq!(line, 2);
    assert!(message.starts_with("line 2: expected a term"), "{message}");
    // An unterminated string runs to the end of the file.
    let src = "a(1).\nb(\"x).\nc(2).\n";
    let nodes = rerail_rr_syntax::engine_tape(src);
    let last = nodes.iter().rev().find(|n| n.parent == Some(0)).unwrap();
    assert!(last.is_error() && last.end as usize == src.len(), "{}", render(src, &nodes));
    assert_eq!(syntax_error(src).unwrap().1, "unterminated string at line 2");
}

/// Every `.rerail` file in the repository tapes. Its tape has an ERROR exactly when running it fails to parse, every
/// node's span holds its children's, and the leaves and comments cover every byte but whitespace and the tokens the
/// grammar implies, once (a named-only tape, decision 0161).
#[test]
fn every_rule_file_tapes_and_its_leaves_cover_it() {
    let root = crate::source_tree::native().join("../docs/rule-syntax");
    let mut files = Vec::new();
    let mut pending = vec![root];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|e| e == "rerail") {
                files.push(path);
            }
        }
    }
    assert!(files.len() > 100, "{} files", files.len());
    let mut refused = 0;
    for path in &files {
        let src = std::fs::read_to_string(path).unwrap();
        let nodes = rerail_rr_syntax::engine_tape(&src);
        let parses = syntax::Parser::new(&src).and_then(|mut p| p.statements()).is_ok();
        let errors = nodes.iter().any(Node::is_error);
        assert_eq!(errors, !parses, "{}", path.display());
        refused += usize::from(!parses);
        let mut covered = vec![0u8; src.len()];
        for (i, node) in nodes.iter().enumerate() {
            if let Some(p) = node.parent {
                let parent = &nodes[p as usize];
                assert!(parent.start <= node.start && node.end <= parent.end, "{}: node {i} outside its parent", path.display());
            }
            let leaf = nodes.get(i + 1).is_none_or(|next| next.parent != Some(i as u32));
            if leaf && i != 0 {
                for b in &mut covered[node.start as usize..node.end as usize] {
                    *b += 1;
                }
            }
        }
        // A run of uncovered bytes is an implied token (`.decl` as `.` and `decl`).
        const IMPLIED: &[&str] = &[
            "(", ")", ",", ":", ":-", "=>", ".", ";", "!", "@", "~", "-", "{", "}", "<", ">", "->", "#include", "decl", "edit",
            "functor", "type", "lattice", "pragma", "violation", "policy", "code", "tag", "in", "fix", "suppress", "over",
            "options", "count", "test", "fixtures", "uses", "end", "at",
        ];
        let mut at = 0;
        while at < src.len() {
            let byte = src.as_bytes()[at];
            assert!(covered[at] <= 1, "{}: byte {at} ({:?}) covered {} times", path.display(), byte as char, covered[at]);
            if covered[at] == 1 || byte.is_ascii_whitespace() {
                at += 1;
                continue;
            }
            let run = src[at..].bytes().take_while(|&b| !b.is_ascii_whitespace()).count();
            let run = (0..run).take_while(|&k| covered[at + k] == 0).count();
            let text = &src[at..at + run];
            let mut rest = text;
            while !rest.is_empty() {
                let Some(token) = IMPLIED.iter().filter(|t| rest.starts_with(**t)).max_by_key(|t| t.len()) else {
                    panic!("{}: byte {at}: {text:?} is no implied token", path.display());
                };
                rest = &rest[token.len()..];
            }
            at += run;
        }
    }
    assert!(refused < files.len() / 10, "{refused} of {} files do not parse", files.len());
}

/// A `.rerail` file's tape encodes through the tape format, its kinds and fields read back by the `rr` catalog.
#[test]
fn an_rr_tape_encodes_and_reads_its_kinds_back() {
    let kinds = GrammarDialect::Rr.kinds();
    assert_eq!(kinds.kind_id("clause"), tape::Kind::Clause as u16);
    assert_eq!(kinds.kind_name(tape::Kind::Turnstile as u16), Some(":-"));
    assert!(kinds.kind_is_named(tape::Kind::Comment as u16) && !kinds.kind_is_named(tape::FIRST_ANONYMOUS));
    assert_eq!(kinds.field_id("relation"), Some(tape::Field::Relation as u16));
    let grammar = crate::code_rule_dsl::tape::Grammar::new(GrammarDialect::Rr).expect("grammar");
    let src = "// c\n.decl a(x: number)\na(1).\nb(.\n";
    let image = crate::code_rule_dsl::tape::TapeImage::parse(&grammar, src, &|| false).expect("parsed").expect("encoded");
    let bytes = image.primary.to_bytes().expect("bytes");
    assert!(!bytes.is_empty());
}

/// A corpus run with `.language rr` reads the repository's `.rerail` files as documents: here the pack rule that flags
/// an input read from outside the repository (`packs/rr/rr-input-outside-repository.rerail`).
#[test]
fn a_rule_about_rules_runs_over_rule_files() {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("rr-on-rr");
    std::fs::create_dir_all(root.join("rules")).unwrap();
    std::fs::write(root.join("rules/a.rerail"), ".decl f(x: symbol)\n.input f(IO=file, filename=\"/etc/passwd\")\n").unwrap();
    std::fs::write(root.join("rules/b.rerail"), ".decl g(x: symbol)\n.input g(IO=file, filename=\"g.csv\")\n").unwrap();
    std::fs::write(root.join("rules/c.rerail"), ".decl h(x: symbol)\n.input h(IO=file, filename=\"../up.csv\")\n").unwrap();
    std::fs::write(root.join("x.py"), "print(1)\n").unwrap();
    let rule = crate::source_tree::native().join("../docs/rule-syntax/packs/rr/rr-input-outside-repository.rerail");
    let report = crate::code_rule_dsl::tools::run_rr(&rule, &root, &root.join("out"), &serde_json::Value::Null).unwrap();
    let mut found: Vec<(String, i64)> = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| (d["file"].as_str().or(d["path"].as_str()).unwrap_or("").to_owned(), d["line"].as_i64().or(d["start"]["line"].as_i64()).unwrap_or(-1)))
        .collect();
    found.sort();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(found.len(), 2, "{report:#}");
    assert!(found[0].0.ends_with("a.rerail") && found[1].0.ends_with("c.rerail"), "{found:?}");
}

/// `packs/ukl/ukl-join-one-candidate-walk.rerail` (decision 0672) holds the join program's kernel to one candidate walk
/// a body, each walker reached from one site: its own cases (a stage body of its own, a second walk, a walker called
/// twice; the kernel's shape), then the kernel itself, `join_stages.uglykl`'s expansion read as C, with nothing to
/// report.
#[test]
fn the_join_kernel_walks_its_candidates_in_one_body() {
    let rule = crate::source_tree::native().join("../docs/rule-syntax/packs/ukl/ukl-join-one-candidate-walk.rerail");
    let work = crate::code_rule_dsl::fixtures::temp().with_extension("ukl-one-walk");
    let tests = super::testing::tests(&rule).unwrap();
    assert_eq!(tests.len(), 2, "its cases");
    for (k, t) in tests.iter().enumerate() {
        let failures = super::testing::run(&rule, t, &work.join(format!("w{k}"))).unwrap().failures;
        assert!(failures.is_empty(), "{}: {failures:#?}", t.name);
    }
    let kernel = crate::source_tree::native().join("crates/device_metal/src/code_rule_dsl/transducer/packed");
    assert!(kernel.join("join_stages.uglykl").is_file());
    let report = crate::code_rule_dsl::tools::run_rr(&rule, &kernel, &work.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&work);
    let found = report["diagnostics"].as_array().unwrap();
    assert!(found.is_empty(), "join_stages.uglykl: {report:#}");
    // It read the kernel: its one file, and its expansion (the library's headers and the kernel), parsed.
    assert_eq!(report["files"].as_u64(), Some(1), "{report:#}");
    assert!(report["nodes"].as_u64().is_some_and(|n| n > 10_000), "{report:#}");
}

/// `packs/ukl/ukl-sweep-one-walk.rerail` holds the batch runtime's sweep to one walk: it reads the kernel's `sweep`
/// build (the expansion with `RERAIL_SWEEP`, which the kernel embeds as a program at its `UKL_BUILD` line), where
/// `label_sweep` is. Its own cases (two walks; one), then the runtime itself, with nothing to report.
#[test]
fn the_label_sweep_walks_once_in_its_build() {
    let rule = crate::source_tree::native().join("../docs/rule-syntax/packs/ukl/ukl-sweep-one-walk.rerail");
    let work = crate::code_rule_dsl::fixtures::temp().with_extension("ukl-sweep-one-walk");
    let tests = super::testing::tests(&rule).unwrap();
    assert_eq!(tests.len(), 2, "its cases");
    for (k, t) in tests.iter().enumerate() {
        let failures = super::testing::run(&rule, t, &work.join(format!("w{k}"))).unwrap().failures;
        assert!(failures.is_empty(), "{}: {failures:#?}", t.name);
    }
    let kernel = crate::source_tree::native().join("src/code_rule_dsl/transducer/packed");
    assert!(kernel.join("batch_runtime.uglykl").is_file());
    let report = crate::code_rule_dsl::tools::run_rr(&rule, &kernel, &work.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&work);
    let found = report["diagnostics"].as_array().unwrap();
    assert!(found.is_empty(), "batch_runtime.uglykl: {report:#}");
    assert_eq!(report["files"].as_u64(), Some(1), "{report:#}");
}

/// UglyKL is a language of its own (`languages/uglykl.json`), its expansion read with C's parser: a `c` rule reads
/// `.c` files alone, an `uglykl` rule `.uglykl` files alone (their expansions, the context `expanded`, decision 0597),
/// though the two files hold the same function. The kernel's own function stands at its line, the library header's
/// (`<ukl/backend.h>`'s inline functions, in the expansion too) at its `#include`.
#[test]
fn uglykl_and_c_rules_read_their_own_files_alone() {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("uglykl-not-c");
    std::fs::create_dir_all(&root).unwrap();
    let body = "#include <ukl/backend.h>\nUKL_INLINE uint32_t twice(uint32_t x) { return x + x; }\n";
    std::fs::write(root.join("k.uglykl"), body).unwrap();
    std::fs::write(root.join("k.c"), body).unwrap();
    for (language, file) in [("c", "k.c"), ("uglykl", "k.uglykl")] {
        let rule = root.join(format!("{language}.rerail"));
        // The kernel's functions are its expansion's: the context's, its finding the kernel's.
        let reads = if language == "c" {
            "f(n) :- kind(n, \"function_definition\").\n"
        } else {
            ".decl fn_in(at: node)\nfn_in(n) :- kind(n, \"function_definition\").\n.decl root(p: node, d: number)\nroot(p, d) :- kind(r, \"pp\"), parsed(r, \"uglykl-expanded\", p), docof(p, d).\n.context expanded of uglykl roots root exports fn_in\n.from expanded fn_in\nf(n) :- fn_in(n).\n"
        };
        std::fs::write(&rule, format!(".policy \"fns-{language}\" revision 1\n.description \"Function definitions.\"\n.language {language}\n.mode log\n.violation f(at: node) code \"F1\" \"a function\"\n{reads}")).unwrap();
        let report = crate::code_rule_dsl::tools::run_rr(&rule, &root, &root.join(format!("out-{language}")), &serde_json::Value::Null).unwrap();
        let found: Vec<(String, i64)> = report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| (d["file"].as_str().or(d["path"].as_str()).unwrap_or("").to_owned(), d["line"].as_i64().or(d["start"]["line"].as_i64()).unwrap_or(-1)))
            .collect();
        assert!(found.iter().all(|(f, _)| f.ends_with(file)), "{language} read {found:?}");
        assert_eq!(found.iter().filter(|(_, l)| *l == 2).count(), 1, "{language}: the function, at its line: {found:?}");
        let header = found.iter().filter(|(_, l)| *l == 1).count();
        assert!(if language == "c" { header == 0 && found.len() == 1 } else { header > 0 && header + 1 == found.len() }, "{language}: {found:?}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// `packs/rr/rr-substr-sql-numbering.rerail` flags an `@substr` written with SQL's numbering: a start of 1 (RR102), a
/// start of `@length(h) + 1` or `@add(@length(h), 1)` (RR103), two arguments (RR104); a start of 0 or of `@length(h)`
/// is fine.
#[test]
fn a_substr_with_sql_numbering_is_found() {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("rr-substr");
    std::fs::create_dir_all(&root).unwrap();
    let lines = [
        "a(n) :- b(n), @substr(n, 1, 1) != \"_\".",
        "a(n) :- b(n), @substr(n, 0, 1) != \"_\".",
        "c(t, q) :- d(t, h), q = @substr(t, @length(h) + 1, @length(t)).",
        "c(t, q) :- d(t, h), q = @substr(t, @add(@length(h), 1), @length(t)).",
        "c(t, q) :- d(t, h), q = @substr(t, @length(h), @length(t)).",
        "e(p, q) :- f(p), q = @substr(p, 5).",
    ];
    let src = format!(".decl a(n: symbol)\n.decl b(n: symbol)\n.decl c(t: symbol, q: symbol)\n.decl d(t: symbol, h: symbol)\n.decl e(p: symbol, q: symbol)\n.decl f(p: symbol)\n{}\n", lines.join("\n"));
    std::fs::write(root.join("a.rerail"), &src).unwrap();
    let rule = crate::source_tree::native().join("../docs/rule-syntax/packs/rr/rr-substr-sql-numbering.rerail");
    let report = crate::code_rule_dsl::tools::run_rr(&rule, &root, &root.join("out"), &serde_json::Value::Null).unwrap();
    let mut found: Vec<(i64, String)> = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| (d["line"].as_i64().or(d["start"]["line"].as_i64()).unwrap_or(-1), d["code"].as_str().or(d["rule"].as_str()).unwrap_or("").to_owned()))
        .collect();
    found.sort();
    let _ = std::fs::remove_dir_all(&root);
    let want: Vec<(i64, String)> = [(7, "RR102"), (9, "RR103"), (10, "RR103"), (12, "RR104")].iter().map(|(l, c)| (*l, (*c).to_owned())).collect();
    assert_eq!(found, want, "{report:#}");
}

/// A rule's performance is checked with rules over its file (`packs/rr/rr-strlen-of-a-text.rerail`): a text made only
/// for `strlen` is `@text_len`'s. A clause whose text another literal or its head reads too is not reported.
#[test]
fn a_text_made_only_for_strlen_is_found_in_a_rule_file() {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("rr-strlen-of-a-text");
    std::fs::create_dir_all(&root).unwrap();
    let rules = [
        ".decl w1(n: node, k: number)",
        "w1(n, k) :- line(n), text(n, t), k = strlen(t).",
        ".decl w2(n: node, k: number)",
        "w2(n, k) :- line(n), k = @text_len(n).",
        ".decl w3(n: node, t: symbol, k: number)",
        "w3(n, t, k) :- line(n), text(n, t), k = strlen(t).",
        ".decl w4(n: node)",
        "w4(n) :- line(n), text(n, t), match(\"#.*\", t), strlen(t) > 3.",
        ".decl w5(n: node)",
        "w5(n) :- line(n), text(n, t), strlen(t) > 3, strlen(t) < 9.",
        ".decl w6(a: node, b: node)",
        "w6(a, b) :- line(a), line(b), text(a, t), text(b, t), strlen(t) > 3.",
        ".decl w7(n: node, k: number)",
        "w7(n, k) :- line(n), text(n, t), k = strlen(t) - 1.",
    ];
    std::fs::write(root.join("a.rerail"), rules.join("\n") + "\n").unwrap();
    let rule = crate::source_tree::native().join("../docs/rule-syntax/packs/rr/rr-strlen-of-a-text.rerail");
    let report = crate::code_rule_dsl::tools::run_rr(&rule, &root, &root.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let mut lines: Vec<i64> = report["diagnostics"].as_array().unwrap().iter().map(|d| d["line"].as_i64().or(d["start"]["line"].as_i64()).unwrap_or(-1)).collect();
    lines.sort();
    assert_eq!(lines, [2, 10, 14], "w1, w5 and w7: {report:#}");
}

/// A regex over a file's whole text is found in a rule file (`packs/rr/rr-whole-file-regex.rerail`): RR105, a regex
/// over a root node's text made a string (2), over a root found through a relation (5), over a whole text handed on
/// through one (8); RR106, dead code's dynamic imports as they were (11, a matcher on `module` and a capturing regex
/// beside it). Fine: `match_all` over `source` (9, spans read in place), a module regex that captures nothing (12, the
/// cheapest test of a mention), a regex over a call's own text (13), a matcher on calls with a regex (14) and one on
/// modules whose regex is a child's (15).
#[test]
fn a_regex_over_a_whole_file_is_found_in_a_rule_file() {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("rr-whole-file-regex");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let rules = [
        ".decl w1(d: doc)",
        "w1(d) :- node(d, n, \"module\", _, _), text(n, t), @rx_matches(t, \"import_module\") = 1.",
        ".decl root(d: doc, n: node)",
        "root(d, n) :- node(d, n, \"module\", _, _).",
        "w2(d) :- root(d, n), text(n, s), @rx_matches(s, \"filter_query_results\") = 1.",
        ".decl module_text(d: doc, t: symbol)",
        "module_text(d, t) :- root(d, n), text(n, t).",
        "w3(d, m) :- module_text(d, t), m = @rx_extract(t, \"import (\\\\w+)\", 1).",
        "w4(d, x) :- source(d, sp), match_all(\"(?<x>import_module)\", sp).",
        ".decl w5(d: doc, e: symbol)",
        "w5(d, e) :- ast(d, x, {\"language\": \"python\", \"rule\": {\"all\": [{\"kind\": \"module\"}, {\"regex\": \"(?P<ENTRY>\\\\bimport_module\\\\(\\\\s*['\\\\\\\"][^'\\\\\\\"]+)\"}]}}, ENTRY: e), docof(x, d).",
        "w6(d) :- ast(d, x, {\"language\": \"python\", \"rule\": {\"regex\": \"a\\\\\\\"b\", \"kind\": \"module\"}}), docof(x, d).",
        "w7(c) :- kind(c, \"call\"), text(c, t), @rx_matches(t, \"^import_module\\\\(\") = 1.",
        "w8(c) :- ast(_, c, {\"language\": \"python\", \"rule\": {\"kind\": \"call\", \"regex\": \"^import_module\"}}).",
        "w9(m) :- ast(_, m, {\"language\": \"python\", \"rule\": {\"kind\": \"module\", \"has\": {\"kind\": \"identifier\", \"regex\": \"^x$\"}}}).",
    ];
    std::fs::write(root.join("a.rerail"), rules.join("\n") + "\n").unwrap();
    let rule = crate::source_tree::native().join("../docs/rule-syntax/packs/rr/rr-whole-file-regex.rerail");
    let report = crate::code_rule_dsl::tools::run_rr(&rule, &root, &root.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let mut found: Vec<(i64, String)> = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| (d["line"].as_i64().or(d["start"]["line"].as_i64()).unwrap_or(-1), d["code"].as_str().or(d["rule"].as_str()).unwrap_or("").to_owned()))
        .collect();
    found.sort();
    let want: Vec<(i64, String)> = [(2, "RR105"), (5, "RR105"), (8, "RR105"), (11, "RR106")].iter().map(|(l, c)| (*l, (*c).to_owned())).collect();
    assert_eq!(found, want, "{report:#}");
}

/// Over the data-layer programs as shipped there is none: their tests of a module's text are module matchers, and dead
/// code's dynamic imports are read from the syntax (949f5759ca). A program that made a module's text a string again
/// (`legacy_execution_surfaces`' rules did) is found.
#[test]
fn the_data_layer_programs_have_no_regexes_over_whole_files() {
    let tree = crate::source_tree::native().join("src/code_rule_dsl/logic/programs/data_layer");
    let rule = crate::source_tree::native().join("../docs/rule-syntax/packs/rr/rr-whole-file-regex.rerail");
    let out = crate::code_rule_dsl::fixtures::temp().with_extension("rr-whole-file-regex-shipped");
    let report = crate::code_rule_dsl::tools::run_rr(&rule, &tree, &out, &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    let files: Vec<String> = report["diagnostics"].as_array().unwrap().iter().map(|d| d["file"].as_str().or(d["path"].as_str()).unwrap_or("").to_owned()).collect();
    assert!(files.is_empty(), "{report:#}");
}

/// A relation reached only through part of a name its recursion binds is found in a rule file
/// (`packs/rr/rr-join-by-part-of-a-name.rerail`, RR107): python/names' `res` as it was, each new prefix `c` scanning
/// every definition, and every symbol for each new prefix `k0` (2, at both); a recursion reaching names by `prefix(cat(c, "."), p)` (6). Not reported: the definitions keyed
/// by their prefix (4); a split no recursion drives (8); both parts read, so the name is made (10); a few asks each
/// pairing once with the aliases (12); a prefix joined by a variable too (14).
#[test]
fn a_relation_reached_through_part_of_a_name_is_found_in_a_rule_file() {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("rr-join-by-part-of-a-name");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let rules = [
        ".decl res(k: symbol, q: symbol)",
        "res(k, q) :- sym_at(_, _, k), split_dot(k, k0, a), res(k0, c), c != k0, defined(_, _, q), split_dot(q, c, a).",
        ".decl res2(k: symbol, q: symbol)",
        "res2(k, q) :- sym_at(_, _, k), split_dot(k, k0, a), res2(k0, c), c != k0, defined_in(c, a, q).",
        ".decl up(q: symbol, p: symbol)",
        "up(q, p) :- up(q, c), names(p), prefix(cat(c, \".\"), p).",
        ".decl typed(e: node, x: symbol)",
        "typed(e, x) :- pyi_sym(e, q), split_dot(q, m, x), typing_mod(m).",
        ".decl field_of(e: node)",
        "field_of(e) :- pyi_sym(e, q), split_dot(q, m, x), dj_module(m), dj_field(x).",
        ".decl seen(d: number, m: symbol)",
        "seen(d, m) :- ask(m), alias(i, q), prefix(cat(m, \".\"), q), docof(i, d).",
        ".decl up2(q: symbol, p: symbol)",
        "up2(q, p) :- up2(q, c), names(p, c), prefix(cat(c, \".\"), p).",
        ".decl sym_at(d: number, p: symbol, k: symbol)",
        ".decl defined(d: number, m: symbol, q: symbol)",
        ".decl defined_in(c: symbol, a: symbol, q: symbol)",
    ];
    std::fs::write(root.join("a.rerail"), rules.join("\n") + "\n").unwrap();
    let rule = crate::source_tree::native().join("../docs/rule-syntax/packs/rr/rr-join-by-part-of-a-name.rerail");
    let report = crate::code_rule_dsl::tools::run_rr(&rule, &root, &root.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let mut lines: Vec<i64> = report["diagnostics"].as_array().unwrap().iter().map(|d| d["line"].as_i64().or(d["start"]["line"].as_i64()).unwrap_or(-1)).collect();
    lines.sort();
    assert_eq!(lines, [2, 2, 6], "res (defined and sym_at) and up: {report:#}");
}

/// No shipped rule reaches a relation through part of a name its recursion binds: `rr-join-by-part-of-a-name` over
/// every rule file of the repository (python/names' `res` scanned every definition for each new prefix: 83 M rows of
/// PostHog's 11).
#[test]
fn no_shipped_rule_reaches_a_relation_through_part_of_a_name() {
    let tree = crate::source_tree::native().join("../docs/rule-syntax");
    let rule = tree.join("packs/rr/rr-join-by-part-of-a-name.rerail");
    let out = crate::code_rule_dsl::fixtures::temp().with_extension("rr-join-by-part-shipped");
    let report = crate::code_rule_dsl::tools::run_rr(&rule, &tree, &out, &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    let found: Vec<String> = report["diagnostics"].as_array().unwrap().iter().map(|d| format!("{}:{}", d["file"].as_str().or(d["path"].as_str()).unwrap_or(""), d["line"].as_i64().or(d["start"]["line"].as_i64()).unwrap_or(-1))).collect();
    assert!(found.is_empty(), "relations reached through part of a name; key them by the part: {found:#?}");
}

/// No shipped rule makes a text only to measure it: `rr-strlen-of-a-text` over every rule file of the repository.
#[test]
fn no_shipped_rule_makes_a_text_only_for_strlen() {
    let tree = crate::source_tree::native().join("../docs/rule-syntax");
    let rule = tree.join("packs/rr/rr-strlen-of-a-text.rerail");
    let out = crate::code_rule_dsl::fixtures::temp().with_extension("rr-strlen-shipped");
    let report = crate::code_rule_dsl::tools::run_rr(&rule, &tree, &out, &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    let found: Vec<String> = report["diagnostics"].as_array().unwrap().iter().map(|d| format!("{}:{}", d["file"].as_str().or(d["path"].as_str()).unwrap_or(""), d["line"].as_i64().or(d["start"]["line"].as_i64()).unwrap_or(-1))).collect();
    assert!(found.is_empty(), "texts made only for strlen; measure with @text_len: {found:#?}");
}

/// The shapes that hand a node to the cross-file part are found in a rule file (`packs/rr/rr-no-node-crosses-files.rerail`,
/// decision 0727), each beside its fix, which is not reported:
/// - RR301, a `cross_file` relation holding a node (line 1); a relation of names (3).
/// - RR302, a `@place` in a `.decl`'s node column (6); the place made in a `.violation`'s own head (8).
/// - RR303, a located clause reading an input that names no document, its head a node (14) or a document (18); an
///   input keyed by its document (16), a relation of names reading it alone (20).
/// - RR304, a relation of nodes recursing through one with no location that a rule fills from no file (32, the
///   `holds` of declarations read from every file); a recursion of one file's own facts (36-39).
#[test]
fn a_rule_handing_a_node_to_the_cross_part_is_found_in_a_rule_file() {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("rr-no-node-crosses-files");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let rules = [
        ".decl used_at(n: node, q: symbol) cross_file",
        "used_at(n, q) :- item(n, q).",
        ".decl used(q: symbol) cross_file",
        "used(q) :- item(n, q).",
        ".decl listed(c: node, at: node)",
        "listed(c, @place(f, 1)) :- file_of(c, f).",
        ".violation Listed(at: node) \"listed\"",
        "Listed(@place(f, 1)) :- file_of(c, f).",
        ".decl ignored(path: symbol)",
        ".input ignored",
        ".decl ignored_doc(d: number)",
        ".input ignored_doc",
        ".decl unpublished(n: node)",
        "unpublished(n) :- file_of(n, f), ignored(f).",
        ".decl unpublished_doc(n: node)",
        "unpublished_doc(n) :- item_doc(n, d), ignored_doc(d).",
        ".decl checked(d: number)",
        "checked(d) :- doc_path(d, f), !ignored(f).",
        ".decl names_ignored(f: symbol)",
        "names_ignored(f) :- ignored(f).",
        ".decl item(n: node, q: symbol)",
        ".decl file_of(n: node, f: symbol)",
        ".decl item_doc(n: node, d: number)",
        ".decl doc_path(d: number, f: symbol)",
        ".input item, file_of, item_doc, doc_path",
        ".decl declared_kind(rel: symbol, k: symbol)",
        ".input declared_kind",
        ".decl holds(rel: symbol, k: symbol)",
        "holds(rel, k) :- declared_kind(rel, k).",
        "holds(rel, k) :- head_of(c, rel), var_holds(c, k).",
        ".decl var_holds(c: node, k: symbol)",
        "var_holds(c, k) :- body_of(c, rel), holds(rel, k).",
        ".decl head_of(c: node, rel: symbol)",
        ".decl body_of(c: node, rel: symbol)",
        ".input head_of, body_of",
        ".decl own_holds(c: node, k: symbol)",
        "own_holds(c, k) :- body_of(c, rel), own_kind(rel, k).",
        ".decl own_kind(rel: symbol, k: symbol)",
        "own_kind(rel, k) :- head_of(c, rel), own_holds(c, k).",
    ];
    std::fs::write(root.join("a.rerail"), rules.join("\n") + "\n").unwrap();
    let rule = crate::source_tree::native().join("../docs/rule-syntax/packs/rr/rr-no-node-crosses-files.rerail");
    let report = crate::code_rule_dsl::tools::run_rr(&rule, &root, &root.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let mut found: Vec<(String, i64)> = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| (d["code"].as_str().unwrap_or("").to_owned(), d["line"].as_i64().or(d["start"]["line"].as_i64()).unwrap_or(-1)))
        .collect();
    found.sort();
    let want: Vec<(String, i64)> = [("RR301", 1), ("RR302", 6), ("RR303", 14), ("RR303", 18), ("RR304", 32)].iter().map(|(c, l)| ((*c).to_owned(), *l)).collect();
    assert_eq!(found, want, "{report:#}");
}

/// No shipped rule hands a node to the cross-file part in a shape `rr-no-node-crosses-files` finds (decision 0727).
#[test]
fn no_shipped_rule_hands_a_node_to_the_cross_part() {
    let tree = crate::source_tree::native().join("../docs/rule-syntax");
    let rule = tree.join("packs/rr/rr-no-node-crosses-files.rerail");
    let out = crate::code_rule_dsl::fixtures::temp().with_extension("rr-no-node-crosses-shipped");
    let report = crate::code_rule_dsl::tools::run_rr(&rule, &tree, &out, &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    let found: Vec<String> = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| format!("{} {}:{}", d["code"].as_str().unwrap_or(""), d["file"].as_str().or(d["path"].as_str()).unwrap_or(""), d["line"].as_i64().or(d["start"]["line"].as_i64()).unwrap_or(-1)))
        .collect();
    assert!(found.is_empty(), "nodes handed to the cross part: {found:#?}");
}

/// The text facts of a `.rerail` tape: `name` of identifiers and variables, `str` and `value` of strings, numbers and
/// backtick literals, `op` of anonymous tokens, `comment`, and `syntax_error` with the message running it gives.
#[test]
fn rule_files_have_text_facts() {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("rr-facts");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("a.rerail"), "// note\n.decl r(x: number)\nr(n) :- s(\"a\\nb\", -2, 0.5), n ~ `f($X)`, n <= 3.\n").unwrap();
    std::fs::write(root.join("bad.rerail"), ".decl q(x: number)\nq(1) :- .\n").unwrap();
    let rule = r#".language rr
.decl names(s: symbol)
names(s) :- node(_, n, k, _, _), name(n, s), k != "string".
.decl strs(k: symbol, v: symbol)
strs(k, v) :- node(_, n, k, _, _), str(n, v).
.decl values(k: symbol, v: symbol)
values(k, v) :- node(_, n, k, _, _), value(n, v).
.decl ops(k: symbol, o: symbol)
ops(k, o) :- node(_, n, k, _, _), op(n, o), k = "comparison".
.decl comments(s: symbol)
comments(s) :- node(_, n, "comment", _, _), comment(n, s).
.decl errors(l: number, m: symbol)
errors(l, m) :- syntax_error(_, l, m).
.output names, strs, values, ops, comments, errors
"#;
    let path = root.with_extension("rule.rerail");
    std::fs::write(&path, rule).unwrap();
    let program = print_version(&parse_file_version(&path).unwrap()).unwrap();
    let out = root.join("out");
    crate::code_rule_dsl::logic::plan::corpus::run(&program, &root, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let rows = |rel: &str| crate::code_rule_dsl::logic::plan::output::shown(&out, rel).unwrap_or_default();
    let (names, strs, values, ops, comments, errors) = (rows("names"), rows("strs"), rows("values"), rows("ops"), rows("comments"), rows("errors"));
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_file(&path);
    // `bad.rerail` is withheld: a file that does not parse gives its `syntax_error` row only.
    for name in ["r", "x", "number", "n", "s"] {
        assert!(names.iter().any(|row| row == &[name]), "name {name} in {names:?}");
    }
    assert!(strs.iter().any(|row| row[0] == "string" && (row[1] == "a\\nb" || row[1] == "\"a\\nb\"" || row[1].starts_with('a'))), "{strs:?}");
    assert!(strs.iter().any(|row| row == &["code_literal", "f($X)"]), "{strs:?}");
    assert!(values.iter().any(|row| row == &["number", "-2"]) && values.iter().any(|row| row == &["float", "0.5"]), "{values:?}");
    assert_eq!(ops, [["comparison", "<="]]);
    assert_eq!(comments, [["note"]]);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0][0], "2", "{errors:?}");
}

/// `op`'s names are the batch's vocabulary's (decision 0353 row 7): a text test of an operator, `glob("<*", o)`,
/// finds the operators of that name, read through the `op` view and its names in each document's entry.
#[test]
fn a_text_test_of_an_operator_finds_its_name() {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("op-glob");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("a.py"), "a = 1 < 2\nb = 3 >= 4\nc = 5 <= 6\n").unwrap();
    let rule = r#".language python
.decl ops(o: symbol)
ops(o) :- node(_, n, "comparison_operator", _, _), op(n, o), glob("<*", o).
.output ops
"#;
    let path = root.with_extension("rule.rerail");
    std::fs::write(&path, rule).unwrap();
    let program = print_version(&parse_file_version(&path).unwrap()).unwrap();
    let out = root.join("out");
    crate::code_rule_dsl::logic::plan::corpus::run(&program, &root, None, &out, "program", crate::code_rule_dsl::typing::file_local::Binding::Cpu, 1 << 18).unwrap();
    let mut ops = crate::code_rule_dsl::logic::plan::output::shown(&out, "ops").unwrap_or_default();
    ops.sort();
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_file(&path);
    assert_eq!(ops, [["<"], ["<="]]);
}

/// O105: a Python policy and an `rr` policy over one repository (`tools::run_policies`). Each reads its own
/// language's documents through the one store, and the findings of both come back together.
#[test]
fn python_and_rr_policies_run_over_one_repository() {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("rr-and-py");
    std::fs::create_dir_all(root.join("rules")).unwrap();
    std::fs::write(root.join("rules/a.rerail"), ".decl f(x: symbol)\n.input f(IO=file, filename=\"/etc/passwd\")\n").unwrap();
    std::fs::write(root.join("x.py"), "eval(\"1\")\nprint(2)\n").unwrap();
    let python = root.with_extension("py-policy.rerail");
    std::fs::write(
        &python,
        ".language python\n.violation eval_call(at: node) code \"PY1\" \"eval\"\neval_call(c) :- node(_, c, \"call\", _, _), field(c, \"function\", f), text(f, \"eval\").\n",
    )
    .unwrap();
    let rr = crate::source_tree::native().join("../docs/rule-syntax/packs/rr/rr-input-outside-repository.rerail");
    let report = crate::code_rule_dsl::tools::run_policies(&[python.clone(), rr], &root, &root.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_file(&python);
    let files: Vec<String> = report["diagnostics"].as_array().unwrap().iter().map(|d| d["file"].as_str().or(d["path"].as_str()).unwrap_or("").to_owned()).collect();
    assert_eq!(files.len(), 2, "{report:#}");
    assert!(files[0].ends_with("x.py") && files[1].ends_with("a.rerail"), "{files:?}");
}

/// O-batch-setup (decision 0168): a batch's policies of one language run as one pack (decisions 0051, 0089): their
/// libraries read, lowered, hidden and evaluated once, not once a policy. Each policy's findings are its own, in
/// its own `out/<k>`, and the same as its run alone; a policy of another language runs in its own group.
#[test]
fn a_batchs_policies_of_one_language_run_as_one_pack() {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("batch-pack");
    std::fs::create_dir_all(root.join("rules")).unwrap();
    std::fs::write(root.join("rules/a.rerail"), ".decl f(x: symbol)\n.input f(IO=file, filename=\"/etc/passwd\")\n").unwrap();
    std::fs::write(root.join("x.py"), "eval(\"1\")\nexec(\"2\")\nprint(3)\n").unwrap();
    let policy = |name: &str, callee: &str| {
        let path = root.with_extension(format!("{name}.rerail"));
        std::fs::write(
            &path,
            format!(
                ".policy \"t:{name}\" revision 1\n.language python\n#include \"python/calls.rerail\"\n\
                 .violation {name}_call(at: node) code \"{name}\" \"a call of {callee}\"\n\
                 {name}_call(c) :- node(_, c, \"call\", _, _), field(c, \"function\", f), text(f, \"{callee}\").\n"
            ),
        )
        .unwrap();
        path
    };
    let (a, b) = (policy("ev", "eval"), policy("ex", "exec"));
    // A policy with neither `.policy` nor `.language` reads the tree's grammar (Python here), so it joins the pack.
    let c = root.with_extension("pr.rerail");
    std::fs::write(
        &c,
        "#include \"python/calls.rerail\"\n.violation pr_call(at: node) code \"pr\" \"a call of print\"\n\
         pr_call(c) :- node(_, c, \"call\", _, _), field(c, \"function\", f), text(f, \"print\").\n",
    )
    .unwrap();
    let rr = crate::source_tree::native().join("../docs/rule-syntax/packs/rr/rr-input-outside-repository.rerail");
    let paths = [a.clone(), rr.clone(), b.clone(), c.clone()];
    let batch = crate::code_rule_dsl::tools::run_policies(&paths, &root, &root.join("out"), &serde_json::Value::Null).unwrap();
    let codes = |report: &serde_json::Value| -> Vec<String> {
        report["diagnostics"].as_array().unwrap().iter().map(|d| d["code"].as_str().unwrap_or("").to_owned()).collect()
    };
    let reports: Vec<serde_json::Value> = paths
        .iter()
        .enumerate()
        .map(|(k, p)| crate::code_rule_dsl::tools::run_policies(std::slice::from_ref(p), &root, &root.join(format!("alone{k}")), &serde_json::Value::Null).unwrap())
        .collect();
    let alone: Vec<Vec<String>> = reports.iter().map(codes).collect();
    // Each finding written in the member's own directory, as the CLI reports it (`tools::diagnostics`).
    let written = |k: usize| -> Vec<String> { crate::code_rule_dsl::tools::diagnostics(&root.join("out").join(k.to_string())).unwrap_or_default().iter().map(|d| d.to_string()).collect() };
    let (w0, w1, w2) = (written(0), written(1), written(2));
    let _ = std::fs::remove_dir_all(&root);
    for p in [&a, &b, &c] {
        let _ = std::fs::remove_file(p);
    }
    // The findings, in the order of the policies, each the policy's own run's.
    assert_eq!(codes(&batch), alone.concat(), "{batch:#}");
    assert_eq!(alone[0], ["ev"]);
    assert_eq!(alone[2], ["ex"]);
    assert_eq!(alone[3], ["pr"]);
    // The three policies of the Python tree were one run; the rr policy its own.
    let together: Vector<u64> = batch["runs"].as_array().unwrap().iter().map(|r| r["together"].as_u64().unwrap_or(0)).collect();
    // Under `RERAIL_BATCH_PACK=off` each runs alone, and this fails.
    assert_eq!(together, [3, 1, 3, 3], "{batch:#}");
    // Each policy's metadata, as its run alone gives it, less the `.global library` settings the reader writes for
    // each file a policy includes (decision 0091): the engine's, not the policy's.
    let own = |m: &serde_json::Value| -> serde_json::Value {
        let mut m = m.clone();
        if let Some(settings) = m["settings"].as_array_mut() {
            settings.retain(|s| s[0] != "global" || !s[1].as_str().is_some_and(|t| t.starts_with("library ")));
        }
        m
    };
    for (k, report) in reports.iter().enumerate() {
        assert_eq!(own(&batch["runs"][k]["metadata"]), own(&report["runs"][0]["metadata"]), "policy {k}");
    }
    // Each policy's findings in its own directory.
    let any = |w: &[String], s: &str| w.iter().any(|j| j.contains(s));
    assert!(any(&w0, "\"ev\"") && !any(&w0, "\"ex\""), "{w0:?}");
    assert!(any(&w2, "\"ex\"") && !any(&w2, "\"ev\""), "{w2:?}");
    assert!(any(&w1, "rules/a.rerail"), "{w1:?}");
}

/// A policy whose text does not read (an `#include` of no file) runs alone, with its error, and the batch's others
/// still pack (decision 0168): the batch's texts are read a text at a time when they do not read together. Read
/// together only, one such policy sent each of the Python pack's 537 policies to a run of its own.
#[test]
fn a_policy_whose_text_does_not_read_leaves_the_others_packed() {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("batch-pack-bad-text");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("x.py"), "eval(\"1\")\nexec(\"2\")\n").unwrap();
    let policy = |name: &str, head: &str, callee: &str| {
        let path = root.with_extension(format!("{name}.rerail"));
        std::fs::write(
            &path,
            format!(
                ".policy \"t:{name}\" revision 1\n.language python\n{head}\
                 .violation {name}_call(at: node) code \"{name}\" \"a call of {callee}\"\n\
                 {name}_call(c) :- node(_, c, \"call\", _, _), field(c, \"function\", f), text(f, \"{callee}\").\n"
            ),
        )
        .unwrap();
        path
    };
    let paths = [
        policy("ev", "#include \"python/calls.rerail\"\n", "eval"),
        policy("bad", "#include \"no-such-module.rerail\"\n", "eval"),
        policy("ex", "#include \"python/calls.rerail\"\n", "exec"),
    ];
    let batch = crate::code_rule_dsl::tools::run_policies(&paths, &root, &root.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    for p in &paths {
        let _ = std::fs::remove_file(p);
    }
    let runs = batch["runs"].as_array().unwrap();
    let together: Vec<u64> = runs.iter().map(|r| r["together"].as_u64().unwrap_or(0)).collect();
    assert_eq!(together, [2, 0, 2], "{batch:#}");
    assert!(runs[1]["error"].as_str().is_some_and(|e| e.contains("no-such-module.rerail")), "{batch:#}");
    let codes: Vec<&str> = batch["diagnostics"].as_array().unwrap().iter().map(|d| d["code"].as_str().unwrap_or("")).collect();
    assert_eq!(codes, ["ev", "ex"], "{batch:#}");
}

/// A policy's findings are its run alone's whatever else shares its pack (RUF060 beside C417; main's #923). `anns`
/// reads `list_like` in a string annotation, as a rule of the annotation context (decision 0597): its own instance,
/// over the annotations' trees. `cmps` reads `list_like` through `empty_literal` from the file: when the pack folded
/// the annotation's copy into `list_like`, beside `anns` it found the annotation's `1 in []` as well.
#[test]
fn a_policy_beside_one_that_reads_annotations_finds_what_it_finds_alone() {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("corun-annotations");
    let (src, rules) = (root.join("src"), root.join("rules"));
    std::fs::create_dir_all(&src).unwrap();
    std::fs::create_dir_all(&rules).unwrap();
    std::fs::write(src.join("x.py"), "a = 1 in []\nx: \"1 in []\" = 1\n").unwrap();
    // Both include the same library, which asks for the annotations' trees: they ask the same guests, one pack.
    let policy = |name: &str, body: &str| {
        let path = rules.join(format!("{name}.rerail"));
        std::fs::write(&path, format!(".policy \"t:{name}\" revision 1\n.language python\n#include \"python/ruff.rerail\"\n{body}\n")).unwrap();
        path
    };
    let cmps = policy("cmps", ".violation Cmp(at: node) code \"cmp\" \"in an empty list\"\nCmp(c) :- cmp(c, \"in\", _, r), empty_literal(r, _).");
    // A tape value's node is no file's (decision 0431 R9): `Ann` is placed at the string. An annotation's nodes are
    // the annotation context's to read (decision 0597): the policy adds an export to the library's context.
    let anns = policy(
        "anns",
        ".decl ann_list(s: node)\nann_list(s) :- ann_in(e, s), list_like(e, _).\n\
         .context annotation of python roots ann_tree exports ann_list\n.from annotation ann_list as lists\n\
         .violation Ann(at: node) code \"ann\" \"a list in an annotation\"\nAnn(s) :- lists(s).",
    );
    let found = |report: &serde_json::Value, policy: &str| -> Vec<(u64, String)> {
        let rows = report["diagnostics"].as_array().unwrap().iter().filter(|d| d["policy"] == policy);
        let mut found: Vec<(u64, String)> = rows.map(|d| (d["line"].as_u64().unwrap_or(0), d["code"].as_str().unwrap_or("").to_owned())).collect();
        found.sort();
        found
    };
    let run = |paths: &[PathBuf], out: &str| crate::code_rule_dsl::tools::run_policies(paths, &src, &root.join(out), &serde_json::Value::Null).unwrap();
    let (alone, beside) = (run(std::slice::from_ref(&cmps), "alone"), run(&[cmps, anns], "beside"));
    let _ = std::fs::remove_dir_all(&root);
    let together: Vec<u64> = beside["runs"].as_array().unwrap().iter().map(|r| r["together"].as_u64().unwrap_or(0)).collect();
    assert_eq!(together, [2, 2], "one pack: {beside:#}");
    assert_eq!(found(&beside, "t:anns"), [(2, "ann".to_owned())], "the annotation's list is read: {beside:#}");
    assert_eq!(found(&alone, "t:cmps"), [(1, "cmp".to_owned())], "{alone:#}");
    assert_eq!(found(&beside, "t:cmps"), found(&alone, "t:cmps"), "{beside:#}");
}

/// A batch's policies of a language of several dialects (`.language typescript`) run as one pack a dialect, as a
/// policy alone runs once a dialect (`tools::run_program`): each policy's findings are its run alone's, from every
/// dialect. A policy whose scope gives fewer dialects joins the pack too, in the runs of its dialects alone (decision
/// 0788): before, it ran in a pack of its own, and the libraries both included were derived twice over the same files.
#[test]
fn a_batchs_policies_of_several_dialects_run_as_one_pack_a_dialect() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("rrdialectpack");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.ts"), "let a = 1;\nf(a);\n").unwrap();
    std::fs::write(dir.join("b.js"), "\nlet b = 2;\ng(b);\n").unwrap();
    std::fs::write(dir.join("c.tsx"), "\n\nlet c = <p/>;\nh(c);\n").unwrap();
    let policy = |name: &str, scope: &str, body: &str| {
        let path = dir.join(format!("{name}.rerail"));
        std::fs::write(&path, format!(".policy \"t:{name}\" revision 1\n.language typescript\n.scope include \"{scope}\"\n{body}\n")).unwrap();
        path
    };
    let lets = policy("lets", "**/*", ".violation Let(at: node, name: symbol) code \"let\" \"{name}\"\nLet(d, x) :- kind(d, \"variable_declarator\"), field(d, \"name\", n), text(n, x).");
    let calls = policy("calls", "**/*", ".violation Call(at: node, name: symbol) code \"call\" \"{name}\"\nCall(c, x) :- kind(c, \"call_expression\"), field(c, \"function\", f), text(f, x).");
    let js = policy("js", "**/*.js", ".violation Js(at: node, name: symbol) code \"js\" \"{name}\"\nJs(d, x) :- kind(d, \"variable_declarator\"), field(d, \"name\", n), text(n, x).");
    let paths = [lets.clone(), js.clone(), calls.clone()];
    let batch = crate::code_rule_dsl::tools::run_policies(&paths, &dir, &dir.join("out"), &serde_json::Value::Null).unwrap();
    let found = |report: &serde_json::Value| -> Vec<(String, String)> {
        let mut found: Vec<(String, String)> = report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| (d["code"].as_str().unwrap_or("").to_owned(), d["message"].as_str().unwrap_or("").to_owned()))
            .collect();
        found.sort();
        found
    };
    let alone: Vec<serde_json::Value> = paths
        .iter()
        .enumerate()
        .map(|(k, p)| crate::code_rule_dsl::tools::run_policies(std::slice::from_ref(p), &dir, &dir.join(format!("alone{k}")), &serde_json::Value::Null).unwrap())
        .collect();
    let together: Vector<u64> = batch["runs"].as_array().unwrap().iter().map(|r| r["together"].as_u64().unwrap_or(0)).collect();
    // `calls`' findings in its own directory, every dialect's, as the CLI reports them (`tools::diagnostics`).
    let written: Vec<String> = crate::code_rule_dsl::tools::diagnostics(&dir.join("out/2")).unwrap_or_default().iter().map(|d| d.to_string()).collect();
    let _ = std::fs::remove_dir_all(&dir);
    let mut each: Vec<(String, String)> = alone.iter().flat_map(found).collect();
    each.sort();
    assert_eq!(found(&batch), each, "{batch:#}");
    let e = |c: &str, m: &str| (c.to_owned(), m.to_owned());
    assert_eq!(found(&alone[0]), [e("let", "a"), e("let", "b"), e("let", "c")]);
    assert_eq!(found(&alone[1]), [e("js", "b")]);
    assert_eq!(found(&alone[2]), [e("call", "f"), e("call", "g"), e("call", "h")]);
    // One pack: `lets` and `calls` in the three dialects' runs, `js` in JavaScript's alone.
    assert_eq!(together, [3, 3, 3], "{batch:#}");
    assert_eq!(written.len(), 3, "{written:?}");
    assert!(written.iter().all(|w| w.contains("\"call\"")), "{written:?}");
}

/// Policies whose library files declare one relation are never one pack, and each still runs in a pack (decision
/// 0788). `tsx/typescript-04` and `tsx/react-class` both declare `member_named`: a pack holding both was refused
/// ("declared by two library files of the run") and each of its policies ran alone, as policies of the typescript and
/// react packs did once they grouped across dialects. Here two policies include each file: two packs of two, each
/// policy's findings its run alone's.
#[test]
fn policies_whose_libraries_declare_one_relation_run_in_two_packs() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("rrlibclash");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.ts"), "f(1);\nlet a = 2;\n").unwrap();
    let policy = |name: &str, include: &str, body: &str| {
        let path = dir.join(format!("{name}.rerail"));
        std::fs::write(&path, format!(".policy \"t:{name}\" revision 1\n.language typescript\n#include \"tsx/{include}.rerail\"\n{body}\n")).unwrap();
        path
    };
    let calls = ".violation Call(at: node) code \"call\" \"a call\"\nCall(c) :- kind(c, \"call_expression\").";
    let lets = ".violation Let(at: node) code \"let\" \"a declarator\"\nLet(d) :- kind(d, \"variable_declarator\").";
    let paths = [policy("ts-calls", "typescript-04", calls), policy("react-calls", "react-class", calls), policy("ts-lets", "typescript-04", lets), policy("react-lets", "react-class", lets)];
    let run = |paths: &[std::path::PathBuf], out: &str| crate::code_rule_dsl::tools::run_policies(paths, &dir, &dir.join(out), &serde_json::Value::Null).unwrap();
    let batch = run(&paths, "out");
    let alone: Vec<serde_json::Value> = paths.iter().enumerate().map(|(k, p)| run(std::slice::from_ref(p), &format!("alone{k}"))).collect();
    let _ = std::fs::remove_dir_all(&dir);
    let found = |report: &serde_json::Value| -> Vec<(String, String)> {
        let mut found: Vec<(String, String)> = report["diagnostics"].as_array().unwrap().iter().map(|d| (d["policy"].as_str().unwrap_or("").to_owned(), d["code"].as_str().unwrap_or("").to_owned())).collect();
        found.sort();
        found
    };
    let mut each: Vec<(String, String)> = alone.iter().flat_map(found).collect();
    each.sort();
    assert_eq!(found(&batch), each, "{batch:#}");
    assert_eq!(each.len(), 4, "{each:?}");
    let together: Vec<u64> = batch["runs"].as_array().unwrap().iter().map(|r| r["together"].as_u64().unwrap_or(0)).collect();
    assert_eq!(together, [2, 2, 2, 2], "{batch:#}");
}

/// A policy that reads `within(n, a)` finds in a pack, in either order, what it finds alone. A pack's programs are
/// lowered in their libraries' scope (`rr::Text::lower_in`), which took the program's declaration of `within` out as
/// the library's; the library part, whose rules read no `within`, declared none, and the run panicked (`no declaration
/// of within`) where each policy alone ran.
#[test]
fn a_policy_that_reads_within_finds_in_a_pack_in_either_order_what_it_finds_alone() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("rrwithinpack");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.js"), "const f = (y) => y + z;\ndebugger;\nw;\n").unwrap();
    let policy = |name: &str, body: &str| {
        let path = dir.join(format!("{name}.rerail"));
        std::fs::write(&path, format!(".policy \"t:{name}\" revision 1\n.language javascript\n{body}\n")).unwrap();
        path
    };
    let under = policy("under", ".violation Under(at: node, name: symbol) code \"under\" \"{name}\"\nUnder(n, x) :- kind(n, \"identifier\"), within(n, a), kind(a, \"arrow_function\"), text(n, x).");
    let stops = policy("stops", ".violation Stop(at: node) code \"stop\" \"stop\"\nStop(n) :- kind(n, \"debugger_statement\").");
    let found = |report: &serde_json::Value| -> Vec<(String, String, u64)> {
        let mut found: Vec<(String, String, u64)> = report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| (d["code"].as_str().unwrap_or("").to_owned(), d["message"].as_str().unwrap_or("").to_owned(), d["line"].as_u64().unwrap_or(0)))
            .collect();
        found.sort();
        found
    };
    let run = |paths: &[std::path::PathBuf], out: &str| crate::code_rule_dsl::tools::run_policies(paths, &dir, &dir.join(out), &serde_json::Value::Null).unwrap_or_else(|e| panic!("{out}: {e}"));
    let mut alone: Vec<_> = [&under, &stops].into_iter().enumerate().flat_map(|(k, p)| found(&run(std::slice::from_ref(p), &format!("alone{k}")))).collect();
    alone.sort();
    let first = run(&[under.clone(), stops.clone()], "first");
    let second = run(&[stops.clone(), under.clone()], "second");
    let _ = std::fs::remove_dir_all(&dir);
    let e = |c: &str, m: &str, l: u64| (c.to_owned(), m.to_owned(), l);
    assert_eq!(alone, [e("stop", "stop", 2), e("under", "y", 1), e("under", "y", 1), e("under", "z", 1)]);
    assert_eq!(found(&first), alone, "{first:#}");
    assert_eq!(found(&second), alone, "{second:#}");
    let together = |report: &serde_json::Value| -> Vector<u64> { report["runs"].as_array().unwrap().iter().map(|r| r["together"].as_u64().unwrap_or(0)).collect() };
    assert_eq!(together(&first), [2, 2], "one pack: {first:#}");
    assert_eq!(together(&second), [2, 2], "one pack: {second:#}");
}

/// A pack's programs make one set of guests (decision 0055), and a rule that reaches a guest reads every one the run
/// made: `ruff-classes.rerail`'s `ann_input` asks for the annotation in `Literal["dict()"]`, and C408 found a `dict()`
/// call there once a policy that only includes that file ran beside it. A policy that asks for other guests runs in
/// its own pack (`rr::guest_asks`), and a policy that asks the same as C408 still shares its pack. In that pack, C408
/// finds what it finds alone: the file's call, and no call inside a string annotation, which its rules do not name
/// (decision 0165). Before, hiding cloned C408's own rules for the annotations' nodes that `builtin_at` holds beside a
/// library that reads them (O110), and the pack was refused (decision 0431 R9: a finding at a tape value's node).
#[test]
fn a_policy_reads_in_a_pack_only_the_guests_it_asks_for_alone() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("rrguestpack");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("c.py"),
        "from typing import List, Literal, cast\n\na: \"dict()\" = 1\nb: \"dict(\" \")\" = 1\nc: List[\"dict(a=2)\"] = []\nd: Literal[\"dict()\"] = 1\ne = cast(\"(dict)( )\", None)\nf = dict()\n",
    )
    .unwrap();
    let c408 = crate::source_tree::native().join("../packs/python/rules/ruff-c408-unnecessary-collection-call.rerail");
    let text = std::fs::read_to_string(&c408).unwrap();
    let twin = dir.join("twin.rerail");
    std::fs::write(&twin, text.replace("\"ruff-c408-unnecessary-collection-call\"", "\"t:c408-twin\"")).unwrap();
    let classes = dir.join("classes.rerail");
    std::fs::write(
        &classes,
        ".policy \"t:classes\" revision 1\n.language python\n.scope include \"**/*\"\n#include \"python/ruff-classes.rerail\"\n\
         .violation W(at: node) code \"W\" \"w\"\nW(n) :- kind(n, \"zzz_none\").\n",
    )
    .unwrap();
    let paths = [c408.clone(), classes.clone(), twin.clone()];
    let batch = crate::code_rule_dsl::tools::run_policies(&paths, &dir, &dir.join("out"), &serde_json::Value::Null).unwrap();
    let alone = crate::code_rule_dsl::tools::run_policies(std::slice::from_ref(&c408), &dir, &dir.join("alone"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let lines = |report: &serde_json::Value, policy: &str| -> Vector<u64> {
        let mut lines: Vector<u64> = report["diagnostics"].as_array().unwrap().iter().filter(|d| d["policy"] == policy).map(|d| d["line"].as_u64().unwrap_or(0)).collect();
        lines.sort_unstable();
        lines
    };
    let own = lines(&alone, "ruff-c408-unnecessary-collection-call");
    assert_eq!(own, [3, 4, 5, 7, 8], "C408 alone finds the file's call and its type-definition strings, not Literal: {alone:#}");
    assert_eq!(lines(&batch, "ruff-c408-unnecessary-collection-call"), own, "{batch:#}");
    assert_eq!(lines(&batch, "t:c408-twin"), own, "{batch:#}");
    // C408 and its twin ask the same and run as one pack; the policy that includes `ruff-classes.rerail` runs alone.
    let together: Vector<u64> = batch["runs"].as_array().unwrap().iter().map(|r| r["together"].as_u64().unwrap_or(0)).collect();
    assert_eq!(together, [2, 1, 2], "{batch:#}");
}

/// Decision 0597 step 3: ANN401 reads a quoted annotation's tree in the annotation context, and a string nested in
/// one (`'Node'` in `"Optional['Node']"`) is parsed too: it is a forward reference, not an invalid one, so no `Any`.
/// A quoted `Any` is.
#[test]
fn a_nested_quoted_annotation_is_its_code_and_no_any() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("ann401-nested");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("u.py"),
        "from typing import Any, List, Optional\nclass Node: ...\ndef f(n: \"Node\", m: \"Optional['Node']\" = None) -> \"List['int']\":\n    return []\ndef g(a: \"Any\") -> None:\n    pass\n",
    )
    .unwrap();
    let pack = crate::source_tree::native().join("../packs/python/rules/ruff-ann401-any-type.rerail");
    let report = crate::code_rule_dsl::tools::run_policies(std::slice::from_ref(&pack), &dir, &dir.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let mut lines: Vec<u64> = report["diagnostics"].as_array().unwrap().iter().map(|d| d["line"].as_u64().unwrap_or(0)).collect();
    lines.sort_unstable();
    assert_eq!(lines, [5], "only g's quoted Any: {report:#}");
}

/// O-pha000-kept-part: a reader whose body is only a negation of a demanded relation (`PHA000 :- !allow_status(
/// "plan_helpers", "valid")`) demands nothing, so the relation is built whole: computed only for its other readers'
/// keys, it held no row for this one, and the constant finding was reported though the status is valid. The run
/// from nothing kept (no K4, no kept part: the session tests' oracle, which demands) and the default run agree.
#[test]
fn a_reader_that_only_negates_a_demanded_relation_reads_it_whole() {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("negation-only-reader");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("x.py"), "x = 1\n").unwrap();
    let policy = crate::source_tree::native().join("../docs/rule-syntax/data-layer/plan-helpers-allowlist.rerail");
    let codes = |out: &str| -> Vec<String> {
        let report = crate::code_rule_dsl::tools::run_policies(std::slice::from_ref(&policy), &root, &root.join(out), &serde_json::Value::Null).unwrap();
        report["diagnostics"].as_array().unwrap().iter().map(|d| d["code"].as_str().unwrap_or("").to_owned()).collect()
    };
    let kept = codes("kept");
    // The oracle's switches, held from this run's start to its end (no other test's run reads them meanwhile).
    let switched = crate::code_rule_dsl::logic::plan::corpus::switches::set(&[("RERAIL_CROSS_K4", "off"), ("RERAIL_KEPT_PART", "off")]);
    let fresh = codes("fresh");
    drop(switched);
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(fresh, kept, "the run from nothing kept and the default run");
    assert!(!kept.iter().any(|c| c == "PHA000"), "the allowlist's status is valid: {kept:?}");
}

/// O-store-single-program: a policy whose kept inputs cannot be taken (`public-api-triples.rerail`: an export's rows kept
/// by another column than the memo attributes them by) is refused the kept route before its first wave, and every
/// run over one store gives the first one's findings. In one process this held before too: the fault was a later
/// process's, whose snapshot holds no memo entry of a path looked up before the first wave, so a hit read for its
/// outputs alone and decoded whole at the waves' end was "gone" (or, strict, a read inside the waves). The CLI's
/// batches over one store, strict, show that one; this test keeps the route's refusal from changing the findings.
#[test]
fn a_policy_refused_its_kept_inputs_runs_again_over_its_store() {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("kept-route-refused");
    std::fs::create_dir_all(root.join("_internal")).unwrap();
    std::fs::write(root.join("_internal/__init__.py"), "\"\"\"Internal helpers.\"\"\"\n\ndef get(o, name):\n    return getattr(o, name)\n").unwrap();
    let policy = crate::source_tree::native().join("../docs/rule-syntax/data-layer/public-api-triples.rerail");
    let run = |out: &str| -> Vec<String> {
        let report = crate::code_rule_dsl::tools::run_policies(std::slice::from_ref(&policy), &root, &root.join(out), &serde_json::Value::Null).unwrap_or_else(|e| panic!("run {out}: {e}"));
        let mut codes: Vec<String> = report["diagnostics"].as_array().unwrap().iter().map(|d| d.to_string()).collect();
        codes.sort();
        codes
    };
    let first = run("1");
    let (second, third) = (run("2"), run("3"));
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(second, first, "the second run over the store");
    assert_eq!(third, first, "the third run over the store");
}

/// Decision 0062: the statements lowering reads come off the tape. For every `.rerail` file in the repository they are
/// the parser's, statement for statement: the same kind, name and line, a block's statements too, and each clause
/// one the clause reads take (`clause::Reads::check_clause`), with the parser's heads. A file that does not parse
/// gives the parser's error. (The tape is no longer made into the parser's form to compare them whole: the lowering
/// reads the tape itself, and the print-back tests pin what it lowers.)
#[test]
fn statements_from_the_tape_are_the_parsers() {
    use super::clause::Reads;
    use super::from_tape::{RrFile, S, Statements, Stmt};
    use super::syntax::{Item, Statement};
    fn same(path: &Path, parsed: &[Statement], taped: &Statements) {
        assert_eq!(parsed.len(), taped.len(), "{}", path.display());
        for ((item, line), st) in parsed.iter().zip(taped) {
            let at = format!("{}:{line}", path.display());
            assert_eq!(*line, st.line(), "{at}");
            let what = st.read().unwrap_or_else(|e| panic!("{at}: {e:?}"));
            match (item, what) {
                (Item::Include(p), S::Include(t)) => assert_eq!(*p, t, "{at}"),
                (Item::Decl { name, .. }, S::Decl(t)) | (Item::Edit { name }, S::Edit(t)) | (Item::Functor { name }, S::Functor(t)) | (Item::Type { name }, S::Type(t)) | (Item::Lattice { name, .. }, S::Lattice(t)) | (Item::Violation { name, .. }, S::Violation(t)) => assert_eq!(name, t, "{at}"),
                (Item::Io { output, .. }, S::Io { output: t }) => assert_eq!(*output, t, "{at}"),
                (Item::Pragma(_), S::Pragma) | (Item::Policy(_), S::Policy) => {}
                (Item::Setting { key, text }, S::Setting { key: k, text: t }) => assert_eq!((key.as_str(), text.as_str()), (k, t), "{at}"),
                (Item::Clause { heads, .. }, S::Clause) => {
                    st.file().check_clause(st.node()).unwrap_or_else(|e| panic!("{at}: {e:?}"));
                    assert_eq!(heads.iter().map(|h| h.rel.as_str()).collect::<Vec<_>>(), st.heads(), "{at}");
                }
                (Item::Test { items, .. } | Item::Fixtures { items, .. }, S::Test | S::Fixtures) => {
                    let (t, n) = st.tape();
                    let (_, _, _, body) = t.block(n).unwrap();
                    same(path, items, &body.into_iter().map(|c| Stmt::at(st.file(), c)).collect::<Statements>());
                }
                (item, what) => panic!("{at}: parser {item:?}, tape {what:?}"),
            }
        }
    }
    // The rule library and packs, and the engine's own programs (typing's, and the pinned golden ones).
    let manifest = crate::source_tree::native();
    let mut pending = vec![manifest.join("../docs/rule-syntax"), manifest.join("src/code_rule_dsl/typing/programs"), manifest.join("src/code_rule_dsl/logic/plan/golden/programs")];
    pending.extend(crate::code_rule_dsl::test_support::translated_packs());
    let mut checked = 0;
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            if !path.extension().is_some_and(|e| e == "rerail") {
                continue;
            }
            let src = std::fs::read_to_string(&path).unwrap();
            let parsed = syntax::Parser::new(&src).and_then(|mut p| p.statements());
            match (parsed, RrFile::read(src.as_str())) {
                (Ok(parsed), Ok(file)) => same(&path, &parsed, &file.statements()),
                (Err(p), Err(t)) => assert_eq!(format!("{p:?}"), format!("{t:?}"), "{}", path.display()),
                (p, t) => panic!("{}: parser {:?}, tape {:?}", path.display(), p.map(|s| s.len()), t.map(|f| f.statements().len())),
            }
            checked += 1;
        }
    }
    assert!(checked > 100);
}

/// RUF013 finds an implicit Optional, and not an explicit one. PR #508's adfb49fac (t47): with Tim's ports of
/// decision 0201 §5 and §6, ruff-ruf013-implicit-optional found none of its 33 keys on the ruff fixtures, so he
/// reverted them; the hub's own 0201 must keep its findings.
#[test]
fn ruff_ruf013_finds_an_implicit_optional() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("ruf013");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("a.py"),
        "from typing import Optional\n\ndef f(x: int = None):\n    pass\n\ndef g(x: Optional[int] = None):\n    pass\n",
    )
    .unwrap();
    let pack = crate::source_tree::native().join("../packs/python/rules/ruff-ruf013-implicit-optional.rerail");
    let report = crate::code_rule_dsl::tools::run_policies(std::slice::from_ref(&pack), &dir, &dir.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let lines: Vector<u64> = report["diagnostics"].as_array().unwrap().iter().map(|d| d["line"].as_u64().unwrap_or(0)).collect();
    assert_eq!(lines, [3], "{report:#}");
}

/// Decision 0727 checked with rules (`packs/rr/rr-cross-part-reads-a-base-relation.rerail`): the findings of `rule`
/// over `root`, each `file:line relation reads base` (its relative path, its line, the rule's head and the base
/// relation read).
fn cross_base_reads(root: &std::path::Path, out: &std::path::Path) -> Vec<String> {
    let rule = crate::source_tree::native().join("../docs/rule-syntax/packs/rr/rr-cross-part-reads-a-base-relation.rerail");
    let report = crate::code_rule_dsl::tools::run_rr(&rule, root, out, &serde_json::Value::Null).unwrap();
    let mut found: Vec<String> = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            let file = d["file"].as_str().or(d["path"].as_str()).unwrap_or("");
            let line = d["line"].as_i64().or(d["start"]["line"].as_i64()).unwrap_or(-1);
            let p = &d["parameters"];
            format!("{file}:{line} {} reads {}", p["h"].as_str().unwrap_or("?"), p["r"].as_str().unwrap_or("?"))
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

/// A root holding the library's core.rerail (`lib/core.rerail`, which names the base relations) and `files`.
fn cross_base_root(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension(name);
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("lib")).unwrap();
    std::fs::copy(crate::source_tree::native().join("../docs/rule-syntax/lib/core.rerail"), root.join("lib/core.rerail")).unwrap();
    for (path, text) in files {
        std::fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
        std::fs::write(root.join(path), text).unwrap();
    }
    root
}

/// A cross-file relation's rule reading `doc` is found; one reading what the files derive from it is not. What is
/// cross-file is what is declared so (decision 0729): `closes`, declared `cross_file`, is, and its read of `doc` is
/// found; `reach` is not, and its rules are per file; `named`, declared `staged`, is derived per document in a stage,
/// and its read of `doc` is not found; `wide`, staged too, is derived from the cross-file `dep`, in the stage's cross
/// part, and its read of `doc` is found.
#[test]
fn a_cross_part_read_of_a_base_relation_is_found() {
    let bad = r#".decl dep_from(a: number, m: symbol)
dep_from(a, m) :- impmod(i, m), docof(i, a).
.decl dep(a: number, b: number) cross_file
dep(a, b) :- dep_from(a, m), doc(b, _, m).
.decl reach(a: number, b: number)
reach(a, b) :- dep(a, b).
.decl closes(ma: symbol, m: symbol) cross_file
closes(ma, m) :- dep_from(a, m), doc(a, _, ma), reach(_, a).
.decl named(m: symbol) staged
named(m) :- doc(_, _, m).
.violation CYC(at: node) code "CYC" "x"
CYC(i) :- impmod(i, m), docof(i, a), doc(a, _, ma), closes(ma, m).
.decl wide(m: symbol) cross_file staged
wide(m) :- dep(a, _), doc(a, _, m).
"#;
    let good = r#".decl dep_from(a: number, m: symbol)
dep_from(a, m) :- impmod(i, m), docof(i, a).
.decl mod_doc(d: number, m: symbol)
mod_doc(d, m) :- doc(d, _, m).
.decl dep(a: number, b: number) cross_file
dep(a, b) :- dep_from(a, m), mod_doc(b, m).
"#;
    let root = cross_base_root("rr-cross-base", &[("bad.rerail", bad), ("good.rerail", good)]);
    let found = cross_base_reads(&root, &root.with_extension("out"));
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(root.with_extension("out"));
    assert_eq!(found, ["bad.rerail:14 wide reads doc", "bad.rerail:4 dep reads doc", "bad.rerail:8 closes reads doc"]);
}

/// Decision 0729 checked with rules (`packs/rr/rr-document-columns.rerail`): the findings over `root`, each `file:line
/// code` and the finding's relations (its head and the relation read, or the relation and its place type).
fn document_findings(root: &std::path::Path, out: &std::path::Path) -> Vec<String> {
    let rule = crate::source_tree::native().join("../docs/rule-syntax/packs/rr/rr-document-columns.rerail");
    let report = crate::code_rule_dsl::tools::run_rr(&rule, root, out, &serde_json::Value::Null).unwrap();
    let mut found: Vec<String> = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            let file = d["file"].as_str().or(d["path"].as_str()).unwrap_or("");
            let line = d["line"].as_i64().or(d["start"]["line"].as_i64()).unwrap_or(-1);
            let code = d["code"].as_str().or(d["rule"].as_str()).unwrap_or("?");
            let p = &d["parameters"];
            let names: Vec<&str> = ["h", "r", "t"].iter().filter_map(|k| p[*k].as_str()).collect();
            format!("{file}:{line} {code} {}", names.join(" "))
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

/// Each break of 0729's rules is found, and none in the same program written to them: a cross-file relation reading a
/// per-file one that names no document (RR320), one holding a node (RR321), a per-file rule reading a cross-file
/// relation not staged (RR322), one reading the run's relation of no document (RR323, `file_line`), one naming two
/// documents no place ties (RR303), one binding no document that negates a document's relation (RR324), a staged relation's rule that reads a cross-file one (the stage's cross part) reading
/// a per-file one that names no document (RR320), a staged relation made per document that names none (RR326). An input (`py_names__reads_at`, derived by no rule) and a run
/// constant are read anywhere; a staged relation, a stage's cross part's too, is a route into a file.
#[test]
fn a_relation_that_names_no_document_is_found() {
    let bad = r#".decl imp(m: symbol)
imp(m) :- kind(i, "import"), text(i, m).
.decl dep(a: doc, m: symbol) cross_file
dep(a, m) :- imp(m), mod_doc(a, m).
.decl mod_doc(d: doc, m: symbol)
mod_doc(d, m) :- doc(d, _, m).
.decl held(n: node, m: symbol) cross_file
held(n, m) :- defs(n, m).
.decl defs(d: doc, n: node, m: symbol)
defs(d, n, m) :- kind(n, "def"), text(n, m), docof(n, d).
.decl late(m: symbol)
late(m) :- dep(_, m).
.decl wide(m: symbol) cross_file staged
wide(m) :- dep(_, m), imp(m).
.decl ln(t: symbol)
ln(t) :- file_line(p, _, t), doc(_, p, _).
.decl imp2(d: doc, m: symbol)
imp2(d, m) :- kind(i, "import"), text(i, m), docof(i, d).
.decl key(q: symbol)
key(q) :- imp2(_, q), defs(_, _, q).
.decl want_m(m: symbol)
want_m("a").
.decl gone(m: symbol)
gone(m) :- want_m(m), !imp2(_, m).
.decl late2(m: symbol) staged
late2(m) :- imp2(_, m).
"#;
    let good = r#".decl imp(d: doc, m: symbol)
imp(d, m) :- kind(i, "import"), text(i, m), docof(i, d).
.decl mod_doc(d: doc, m: symbol)
mod_doc(d, m) :- doc(d, _, m).
.decl dep(a: doc, b: doc) cross_file
dep(a, b) :- imp(a, m), mod_doc(b, m).
.decl named(m: symbol) staged
named(m) :- imp(_, m), dep(_, _).
.decl py_names__reads_at(p: symbol, m: symbol)
.decl sides(s: symbol)
sides("left").
.decl seen(m: symbol) cross_file
seen(m) :- py_names__reads_at(_, m), sides(_), named(m).
.violation UNUSED(at: node) code "U" "x"
UNUSED(i) :- kind(i, "import"), text(i, m), !named(m), py_names__reads_at(_, m).
.decl reached(m: symbol) cross_file staged
reached(m) :- dep(a, _), mod_doc(a, m).
.violation FAR(at: node) code "F" "x"
FAR(i) :- kind(i, "import"), text(i, m), reached(m).
.decl sg(m: symbol)
.callable sg f
sg(m) :- kind(n, "x"), text(n, m).
.decl ask(m: symbol) cross_file
ask(m) :- sg(m).
.decl pair(a: node, b: node)
pair(a, b) :- kind(a, "def"), kind(b, "def").
.decl seen2(d: doc, m: symbol) cross_file staged
seen2(d, m) :- imp(d, m).
.decl gone(m: symbol)
gone(m) :- sides(m), !seen2(_, m).
.decl lines(t: symbol) cross_file
lines(t) :- file_line("a.txt", _, t).
.decl tied(q: symbol)
tied(q) :- imp(d, q), mod_doc(d, q).
.decl own(d: doc, m: symbol) staged
own(d, m) :- imp(d, m).
.decl step(m: symbol, b: symbol)
step(m, b) :- kind(n, "base"), text(n, m), text(n, b).
.decl up(m: symbol) cross_file staged
up(m) :- own(_, m).
up(b) :- up(m), step(m, b).
"#;
    // A library file's relations as the program that includes it declares them (`py-names-handed` in `py_names`):
    // `res`, `cross_file staged`, is read per file; the library's cross-file `h_cls` reads the program's staged `cls`.
    let handed = r#".decl res(k: symbol, q: symbol) cross_file staged
res(k, k) :- sym_at(_, k).
.decl sym_at(d: doc, k: symbol) staged
sym_at(d, k) :- kind(n, "name"), text(n, k), docof(n, d).
.decl h_cls(q: symbol) cross_file
h_cls(q) :- cls(_, q).
"#;
    let names = r#"#include "handed.rerail"
.decl cls(d: doc, q: symbol) staged
cls(d, q) :- kind(n, "class"), text(n, q), docof(n, d).
.decl handed(q: symbol)
handed(q) :- res(_, q).
#include "env.rerail"
unit(t) :- kind(n, "unit"), text(n, t).
.decl req(t: symbol) cross_file
req(t) :- unit(t).
"#;
    // A library's relation another file derives from its own facts (`c_tu` of `c/env`, derived in
    // `compile-commands`): its rows are a document's, as the library declares the relation.
    let env = ".decl unit(t: symbol) extensible\n";
    // A program in T's shape declares the engine's facts as its own inputs: they are a document's still.
    let own = ".decl text(n: node, s: symbol)\n.input text\n.decl tn(s: symbol)\ntn(s) :- text(_, s).\n.decl tw(s: symbol) cross_file\ntw(s) :- tn(s).\n";
    let root = cross_base_root("rr-doc-columns", &[("bad.rerail", bad), ("good.rerail", good), ("lib/handed.rerail", handed), ("lib/env.rerail", env), ("names.rerail", names), ("own.rerail", own)]);
    let found = document_findings(&root, &root.with_extension("out"));
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(root.with_extension("out"));
    assert_eq!(found, ["bad.rerail:12 RR322 late dep", "bad.rerail:14 RR320 wide imp", "bad.rerail:16 RR323 ln file_line", "bad.rerail:20 RR303 key defs", "bad.rerail:20 RR303 key imp2", "bad.rerail:24 RR324 gone imp2", "bad.rerail:26 RR326 late2", "bad.rerail:4 RR320 dep imp", "bad.rerail:7 RR321 held node", "names.rerail:9 RR320 req unit", "own.rerail:6 RR320 tw tn"]);
}

/// The rule files of the repository against 0729's rules: every finding, by rule, as the size of the rewrite. Each
/// must be fixed; until then the count is printed and the test fails.
#[test]
fn no_rule_file_breaks_the_document_rules() {
    // The rules read every rule file of the tree at once: 1 GB of device memory does not hold their rows.
    rerail_accel::budget::set_metal_mb(4096).unwrap();
    let root = crate::source_tree::native().join("..");
    let out = crate::code_rule_dsl::fixtures::temp().with_extension("rr-doc-columns-shipped");
    let found: Vec<String> = document_findings(&root, &out).into_iter().filter(|f| !f.starts_with("tmp/") && !f.contains("/tmp/")).collect();
    let _ = std::fs::remove_dir_all(&out);
    let mut by_code: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for f in &found {
        *by_code.entry(f.split(' ').nth(1).unwrap_or("?")).or_default() += 1;
    }
    assert!(found.is_empty(), "{} rules break decision 0729 ({by_code:?}):\n{}", found.len(), found.join("\n"));
}

/// No rule file of the repository reads a base relation in its cross part: the rule over every `.rerail` file under
/// the root (the library, the packs, the engine's own programs).
#[test]
fn no_rule_file_reads_a_base_relation_in_its_cross_part() {
    rerail_accel::budget::set_metal_mb(4096).unwrap();
    let root = crate::source_tree::native().join("..");
    let out = crate::code_rule_dsl::fixtures::temp().with_extension("rr-cross-base-shipped");
    // `packs/data-layer/upstream` too, rewritten to the rules (the user, decision 0729).
    let found: Vec<String> = cross_base_reads(&root, &out).into_iter().filter(|f| !f.starts_with("tmp/") && !f.contains("/tmp/")).collect();
    let _ = std::fs::remove_dir_all(&out);
    assert!(found.is_empty(), "{} cross-file rules read a base relation (decision 0727):\n{}", found.len(), found.join("\n"));
}

/// No program a test runs reads a base relation in its cross part: each string of the tests' sources that holds a
/// `.decl`, as a rule file of its own beside the library. Not the split's own unit tests (`typing/file_local`, the
/// preparation's passes, the demand), whose programs cross files on purpose to test what the split moves and
/// refuses, and run no cross part: the engine's check is the run's (`corpus.rs`). Nor the programs of `NOT_RUN`.
#[test]
fn no_test_program_reads_a_base_relation_in_its_cross_part() {
    rerail_accel::budget::set_metal_mb(4096).unwrap();
    let found = test_program_findings("rr-cross-base-tests", cross_base_reads, |f, h| f.contains(&format!(" {h} reads ")));
    assert!(found.is_empty(), "{} cross-file rules of the tests' programs read a base relation (decision 0727):\n{}", found.len(), found.join("\n"));
}

/// No program a test runs breaks 0729's rules (`no_rule_file_breaks_the_document_rules`, over the tests' programs as
/// `no_test_program_reads_a_base_relation_in_its_cross_part` reads them).
#[test]
fn no_test_program_breaks_the_document_rules() {
    rerail_accel::budget::set_metal_mb(4096).unwrap();
    let found = test_program_findings("rr-doc-columns-tests", document_findings, |f, h| f.split(" | ").nth(1).is_some_and(|g| g.split(' ').nth(2) == Some(h)));
    let mut by_code: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for f in &found {
        *by_code.entry(f.split(" RR").nth(1).map_or("?", |c| &c[..3])).or_default() += 1;
    }
    assert!(found.is_empty(), "{} rules of the tests' programs break decision 0729 (RR3xx: {by_code:?}):\n{}", found.len(), found.join("\n"));
}

/// The findings of `rule` over every program a test runs: each string of the tests' sources that holds a `.decl`, as
/// a rule file of its own beside the library, with the test source its program is in and its rule's line. Not the
/// split's own unit tests (`typing/file_local`, the preparation's passes, the demand), whose programs cross files on
/// purpose to test what the split moves and refuses, and run no cross part. Nor the programs of `NOT_RUN`: a finding
/// `of_head` its head.
fn test_program_findings(name: &str, rule: fn(&std::path::Path, &std::path::Path) -> Vec<String>, of_head: fn(&str, &str) -> bool) -> Vec<String> {
    let crates = crate::source_tree::native().join("crates");
    let analysis_only = |p: &std::path::Path| {
        let p = p.to_string_lossy();
        ["/typing/file_local/", "/plan/corpus/preparation/", "/plan/demand/"].iter().any(|d| p.contains(d))
    };
    let mut files: Vec<(String, String)> = Vec::new();
    let mut origin: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    let mut stack = vec![crates];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") && !p.ends_with("tests_rr/src/code_rule_dsl/logic/rr/tape_tests.rs") && !analysis_only(&p) {
                // Not this file: its programs are the rules' examples, the bad among them.
                let src = std::fs::read_to_string(&p).unwrap_or_default();
                let rel = p.strip_prefix(crate::source_tree::native()).unwrap().to_string_lossy().replace(['/', '.'], "_");
                for (i, s) in rust_strings(&src).into_iter().filter(|s| s.contains(".decl ")).enumerate() {
                    let name = format!("t/{rel}_{i}.rerail");
                    origin.insert(name.clone(), p.strip_prefix(crate::source_tree::native()).unwrap().to_string_lossy().into_owned());
                    files.push((name, s));
                }
            }
        }
    }
    let text: std::collections::BTreeMap<&str, &str> = files.iter().map(|(p, s)| (p.as_str(), s.as_str())).collect();
    let files: Vec<(&str, &str)> = files.iter().map(|(p, s)| (p.as_str(), s.as_str())).collect();
    let root = cross_base_root(name, &files);
    let found: Vec<String> = rule(&root, &root.with_extension("out"))
        .into_iter()
        .map(|f| {
            let (at, _) = f.split_once(' ').unwrap_or((&f, ""));
            let (file, line) = at.rsplit_once(':').unwrap_or((at, "0"));
            let rule = text.get(file).and_then(|t| t.lines().nth(line.parse::<usize>().unwrap_or(1).saturating_sub(1))).unwrap_or("").trim();
            format!("{} | {f} | {rule}", origin.get(file).map_or("?", String::as_str))
        })
        .filter(|f| !NOT_RUN.iter().any(|(src, head, _)| f.starts_with(&format!("{src} | ")) && of_head(f, head)))
        .collect();
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(root.with_extension("out"));
    found
}

/// The tests' programs no run reads, by source and head, and why: the input of a rewrite or of an analysis, whose
/// cross-file rule is its subject.
const NOT_RUN: &[(&str, &str, &str)] = &[
    ("crates/json_rules/src/code_rule_dsl/logic/json_rules/engine_dialect.rs", "h_eq", "the input of `host_reads_by_text`, whose output declares no crossing"),
    ("crates/json_rules/src/code_rule_dsl/logic/json_rules/engine_dialect.rs", "F", "the input of `host_reads_by_text`, whose output declares no crossing"),
    ("crates/tests_rr/src/code_rule_dsl/logic/rr/tests.rs", "rr301_kinds", "`the_engine_refuses_at_load_what_decision_0729s_lints_find`'s RR301 case: refused at load"),
    ("crates/tests_rr/src/code_rule_dsl/logic/rr/tests.rs", "rr321_at", "`the_engine_refuses_at_load_what_decision_0729s_lints_find`'s RR321 case: refused at load"),
    ("crates/tests_rr/src/code_rule_dsl/logic/rr/tests.rs", "rr320_dep", "`the_engine_refuses_at_load_what_decision_0729s_lints_find`'s RR320 case: refused at load"),
    ("crates/tests_rr/src/code_rule_dsl/logic/rr/tests.rs", "rr322_seen", "`the_engine_refuses_at_load_what_decision_0729s_lints_find`'s RR322 case: refused at load"),
    ("crates/tests_rr/src/code_rule_dsl/logic/rr/tests.rs", "rr323_ls", "`the_engine_refuses_at_load_what_decision_0729s_lints_find`'s RR323 case: refused at load"),
    ("crates/tests_rr/src/code_rule_dsl/logic/rr/tests.rs", "rr303_key", "`the_engine_refuses_at_load_what_decision_0729s_lints_find`'s RR303 case: refused at load"),
    ("crates/tests_rr/src/code_rule_dsl/logic/rr/tests.rs", "rr324_gone", "`the_engine_refuses_at_load_what_decision_0729s_lints_find`'s RR324 case: refused at load"),
];

/// The string literals of Rust source `src`: raw (`r#"…"#`) as written, plain ones with `\n`, `\"` and `\\` read.
fn rust_strings(src: &str) -> Vec<String> {
    let b = src.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < b.len() {
        if b[i] == b'r' && b.get(i + 1) == Some(&b'#') && b.get(i + 2) == Some(&b'"') {
            let start = i + 3;
            let Some(end) = src[start..].find("\"#") else { break };
            out.push(src[start..start + end].to_owned());
            i = start + end + 2;
        } else if b[i] == b'"' && (i == 0 || b[i - 1] != b'\'') {
            let mut s = String::new();
            let mut j = i + 1;
            while j < b.len() && b[j] != b'"' {
                if b[j] == b'\\' && j + 1 < b.len() {
                    match b[j + 1] {
                        b'n' => s.push('\n'),
                        b'"' => s.push('"'),
                        b'\\' => s.push('\\'),
                        b'\n' => {
                            j += 2;
                            while j < b.len() && (b[j] == b' ' || b[j] == b'\n') {
                                j += 1;
                            }
                            continue;
                        }
                        c => {
                            s.push('\\');
                            s.push(c as char);
                        }
                    }
                    j += 2;
                } else {
                    s.push(b[j] as char);
                    j += 1;
                }
            }
            out.push(s);
            i = j + 1;
        } else if b[i] == b'/' && b.get(i + 1) == Some(&b'/') {
            i = src[i..].find('\n').map_or(b.len(), |n| i + n);
        } else {
            i += 1;
        }
    }
    out
}

/// The library's rules read a node's nearest member and the member's child that holds it as one literal,
/// `nearest_in_field(n, a, S, "F")` or `nearest(n, a, S, p)` (`rr_near_child_<set>`, one row a node), not as
/// `nearest(n, a, S)`, `field(a, _, p)` (or `child(a, p, _)`) and `within(n, p)`: that chain lists every node under `p`
/// (3 s of the joins' CPU of `all`). A lint over the library's text: each rule of the chain's shape is named, with the
/// form to write.
#[test]
fn the_library_reads_a_nearest_members_child_as_one_literal() {
    /// The positive top-level-or-grouped atoms of `body`: each `(relation, arguments)`, as written.
    fn atoms(body: &str) -> Vec<(String, Vec<String>)> {
        let (b, mut out, mut i) = (body.as_bytes(), Vec::new(), 0);
        while i < b.len() {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            if i > start && i < b.len() && b[i] == b'(' && (start == 0 || b[start - 1] != b'!') {
                let (name, mut depth, from) = (&body[start..i], 0, i + 1);
                let mut args = Vec::new();
                let mut arg = from;
                while i < b.len() {
                    match b[i] {
                        b'(' => depth += 1,
                        b')' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        b',' if depth == 1 => {
                            args.push(body[arg..i].trim().to_owned());
                            arg = i + 1;
                        }
                        _ => {}
                    }
                    i += 1;
                }
                args.push(body[arg..i.min(b.len())].trim().to_owned());
                out.push((name.to_owned(), args));
                i = from;
            } else if i == start {
                i += 1;
            }
        }
        out
    }
    let lib = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("../../../docs/rule-syntax/lib");
    let mut files = Vec::new();
    let mut dirs = vec![lib.clone()];
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                dirs.push(p);
            } else if p.extension().is_some_and(|x| x == "rerail") {
                files.push(p);
            }
        }
    }
    assert!(files.len() > 20, "the library's rule files: {}", files.len());
    let mut found = Vec::new();
    for path in files {
        let text: String = std::fs::read_to_string(&path).unwrap().lines().map(|l| l.split("//").next().unwrap_or("").trim_end()).collect::<Vec<_>>().join("\n");
        for rule in text.split(".\n") {
            let Some((head, body)) = rule.split_once(":-") else { continue };
            let head = head.lines().last().unwrap_or(head);
            let atoms = atoms(body);
            let has = |rel: &str, a: &str, p: &str| atoms.iter().any(|(r, x)| r == rel && x.len() == 3 && ((rel == "field" && x[0] == a && x[2] == p) || (rel == "child" && x[0] == a && x[1] == p)));
            for (rel, x) in &atoms {
                // `nearest(n, a, S, p), field(a, "F", p)`: `nearest_in_field(n, a, S, "F")`, no field read.
                if rel == "nearest" && x.len() == 4
                    && let Some((_, w)) = atoms.iter().find(|(r, w)| r == "field" && w.len() == 3 && w[0] == x[1] && w[2] == x[3] && w[1].starts_with('"'))
                {
                    found.push(format!("{}: {}: write nearest_in_field({}, {}, {}, {}) for nearest(.., {}) and its field", path.strip_prefix(&lib).unwrap().display(), head.trim(), x[0], x[1], x[2], w[1], x[3]));
                }
                if rel != "nearest" || x.len() != 3 {
                    continue;
                }
                let (n, a) = (&x[0], &x[1]);
                if let Some((_, w)) = atoms.iter().find(|(r, w)| r == "within" && w.len() == 2 && &w[0] == n && w[1] != *n && (has("field", a, &w[1]) || has("child", a, &w[1]))) {
                    let p = &w[1];
                    let label = atoms.iter().find(|(r, f)| r == "field" && f.len() == 3 && &f[0] == a && &f[2] == p && f[1].starts_with('"')).map(|(_, f)| f[1].clone());
                    let form = match label {
                        Some(l) => format!("nearest_in_field({n}, {a}, {}, {l})", x[2]),
                        None => format!("nearest({n}, {a}, {}, {p})", x[2]),
                    };
                    found.push(format!("{}: {}: write {form} for within({n}, {p})", path.strip_prefix(&lib).unwrap().display(), head.trim()));
                }
            }
        }
    }
    assert!(found.is_empty(), "rules that list every node under a nearest member's child:\n{}", found.join("\n"));
}

/// A policy whose own clauses add to a relation a library it includes declares closed (decision 0263) runs alone, and
/// the rest of its group packs (decision 0728).
#[test]
fn a_policy_that_adds_to_a_librarys_closed_relation_runs_alone_and_the_rest_pack() {
    let root = crate::code_rule_dsl::fixtures::temp().with_extension("closed-pack");
    let (src, rules) = (root.join("src"), root.join("rules"));
    std::fs::create_dir_all(&src).unwrap();
    std::fs::create_dir_all(&rules).unwrap();
    std::fs::write(src.join("x.py"), "a = \"%s\" % (1,)\nprint(a)\n").unwrap();
    let policy = |name: &str, body: &str| {
        let path = rules.join(format!("{name}.rerail"));
        std::fs::write(&path, format!(".policy \"t:{name}\" revision 1\n.language python\n#include \"python/pyflakes-format.rerail\"\n{body}\n")).unwrap();
        path
    };
    let wide = policy("wide", ".violation Wide(at: node) code \"wide\" \"a value\"\npct_value(c) :- kind(c, \"call\").\nWide(v) :- pct_value(v).");
    let pcts = policy("pcts", ".violation Pct(at: node) code \"pct\" \"a percent format\"\nPct(v) :- pct_value(v).");
    let calls = policy("calls", ".violation Call(at: node) code \"call\" \"a call\"\nCall(c) :- kind(c, \"call\").");
    let found = |report: &serde_json::Value| -> Vec<(String, u64)> {
        let mut found: Vec<(String, u64)> = report["diagnostics"].as_array().unwrap().iter().map(|d| (d["code"].as_str().unwrap_or("").to_owned(), d["line"].as_u64().unwrap_or(0))).collect();
        found.sort();
        found
    };
    let paths = [wide, pcts, calls];
    let run = |paths: &[PathBuf], out: &str| crate::code_rule_dsl::tools::run_policies(paths, &src, &root.join(out), &serde_json::Value::Null).unwrap();
    let batch = run(&paths, "out");
    let alone: Vec<serde_json::Value> = paths.iter().enumerate().map(|(k, p)| run(std::slice::from_ref(p), &format!("alone{k}"))).collect();
    let _ = std::fs::remove_dir_all(&root);
    let together: Vec<u64> = batch["runs"].as_array().unwrap().iter().map(|r| r["together"].as_u64().unwrap_or(0)).collect();
    assert_eq!(together, [1, 2, 2], "{batch:#}");
    let mut each: Vec<(String, u64)> = alone.iter().flat_map(found).collect();
    each.sort();
    assert_eq!(found(&batch), each, "{batch:#}");
    let f = |c: &str, l: u64| (c.to_owned(), l);
    assert_eq!(found(&alone[0]), [f("wide", 1), f("wide", 2)], "{:#}", alone[0]);
    assert_eq!(found(&alone[1]), [f("pct", 1)], "{:#}", alone[1]);
    assert_eq!(found(&alone[2]), [f("call", 2)], "{:#}", alone[2]);
}

/// A policy that reads the file system (`dir_entry`) finds in a pack, in either order, what it finds alone.
#[test]
fn a_policy_that_reads_the_file_system_finds_in_a_pack_in_either_order_what_it_finds_alone() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("rrworldpack");
    let src = dir.join("src");
    std::fs::create_dir_all(src.join("sub")).unwrap();
    std::fs::write(src.join("sub/x.txt"), "x\n").unwrap();
    std::fs::write(src.join("a.js"), "let s;\ndebugger;\n").unwrap();
    let policy = |name: &str, body: &str| {
        let path = dir.join(format!("{name}.rerail"));
        std::fs::write(&path, format!(".policy \"t:{name}\" revision 1\n.language javascript\n{body}\n")).unwrap();
        path
    };
    let lists = policy(
        "lists",
        ".decl walk(d: symbol) cross_file\nwalk(\"\").\nwalk(@join(d, n)) :- walk(d), dir_entry(d, n, 1).\n\
         .decl found_file(name: symbol) cross_file staged\nfound_file(n) :- walk(d), dir_entry(d, n, 0).\n\
         .decl top_dir(name: symbol) cross_file staged\ntop_dir(n) :- dir_entry(\"\", n, 1).\n\
         .violation Listed(at: node, name: symbol) code \"listed\" \"{name}\"\nListed(c, n) :- kind(c, \"debugger_statement\"), found_file(n).\n\
         .violation Top(at: node, name: symbol) code \"top\" \"{name}\"\nTop(c, n) :- kind(c, \"debugger_statement\"), top_dir(n).",
    );
    let stops = policy("stops", ".violation Stop(at: node) code \"stop\" \"stop\"\nStop(n) :- kind(n, \"debugger_statement\").");
    let found = |report: &serde_json::Value| -> Vec<(String, String, u64)> {
        let mut found: Vec<(String, String, u64)> = report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| (d["code"].as_str().unwrap_or("").to_owned(), d["message"].as_str().unwrap_or("").to_owned(), d["line"].as_u64().unwrap_or(0)))
            .collect();
        found.sort();
        found
    };
    let run = |paths: &[std::path::PathBuf], out: &str| crate::code_rule_dsl::tools::run_policies(paths, &src, &dir.join(out), &serde_json::Value::Null).unwrap_or_else(|e| panic!("{out}: {e}"));
    let mut alone: Vec<_> = [&lists, &stops].into_iter().enumerate().flat_map(|(k, p)| found(&run(std::slice::from_ref(p), &format!("alone{k}")))).collect();
    alone.sort();
    let first = run(&[lists.clone(), stops.clone()], "first");
    let second = run(&[stops.clone(), lists.clone()], "second");
    let _ = std::fs::remove_dir_all(&dir);
    let e = |c: &str, m: &str, l: u64| (c.to_owned(), m.to_owned(), l);
    assert_eq!(alone, [e("listed", "a.js", 2), e("listed", "x.txt", 2), e("stop", "stop", 2), e("top", "sub", 2)]);
    assert_eq!(found(&first), alone, "{first:#}");
    assert_eq!(found(&second), alone, "{second:#}");
    let together = |report: &serde_json::Value| -> Vec<u64> { report["runs"].as_array().unwrap().iter().map(|r| r["together"].as_u64().unwrap_or(0)).collect() };
    assert_eq!(together(&first), [2, 2], "one pack: {first:#}");
    assert_eq!(together(&second), [2, 2], "one pack: {second:#}");
}

/// Nested string annotations (`"List['Path(\".\")']"`): transitive `guest_place` composition places findings inside
/// nested tape values at the enclosing file's node, line, and column without hitting R9 `rr_unplaced`.
#[test]
fn nested_string_annotation_places_findings_in_enclosing_file() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("nested-guest-place");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("a.py"),
        "import os\nfrom pathlib import Path\nfrom typing import List\ndef f(\n    a: \"List['Path(\\\".\\\")']\",\n    b: \"List['os.path.getsize(\\\"x\\\")']\",\n    c: \"List['List[int]']\",\n) -> None:\n    pass\n",
    )
    .unwrap();
    let rules = crate::source_tree::native().join("../packs/python/rules");
    let paths = [
        rules.join("ruff-pth201-path-constructor-current-directory.rerail"),
        rules.join("ruff-pth202-os-path-getsize.rerail"),
        rules.join("ruff-up006-non-pep585-annotation.rerail"),
    ];
    let report = crate::code_rule_dsl::tools::run_policies(&paths, &dir, &dir.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let mut found: Vec<(String, u64)> = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| (d["code"].as_str().unwrap_or("").to_owned(), d["line"].as_u64().unwrap_or(0)))
        .collect();
    found.sort();
    assert!(found.contains(&("PTH201".to_owned(), 5)), "PTH201 inside nested string annotation: {found:?}");
    assert!(found.contains(&("PTH202".to_owned(), 6)), "PTH202 inside nested string annotation: {found:?}");
    assert!(found.iter().filter(|(c, l)| c == "UP006" && *l == 7).count() >= 2, "UP006 on both outer and nested List: {found:?}");
}

/// Host rules reading `parsed(_, "annotation", _)` or `parsed_in` (both definite and mixed host+annotation relations)
/// preserve `main` semantics alongside `.context annotation` without breaking 0597 isolation.
#[test]
fn host_parsed_string_annotation_rules_find_calls_and_types() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("host-parsed-ann");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("a.py"),
        "from typing import Literal, Optional, Union\n\
         a: \"int(1)\" = 1\n\
         b: \"print(1)\" = 1\n\
         def f(flag: \"bool\"):\n\
         \x20   pass\n\
         c: \"dict()\" = 1\n\
         d: Literal[\"dict()\"] = 1\n\
         def h(x: \"int\" = None):\n\
         \x20   pass\n\
         def j(x: \"Optional[int]\" = None):\n\
         \x20   pass\n\
         def k(x: \"Union[int, str]\" = None):\n\
         \x20   pass\n\
         def m(x: \"Union[int, None]\" = None):\n\
         \x20   pass\n",
    )
    .unwrap();
    let rules = crate::source_tree::native().join("../packs/python/rules");
    let paths = [
        rules.join("ruff-up018-native-literals.rerail"),
        rules.join("ruff-t201-print.rerail"),
        rules.join("ruff-fbt001-boolean-type-hint-positional-argument.rerail"),
        rules.join("ruff-c408-unnecessary-collection-call.rerail"),
        rules.join("ruff-ruf013-implicit-optional.rerail"),
    ];
    let report = crate::code_rule_dsl::tools::run_policies(&paths, &dir, &dir.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let mut found: Vec<(String, u64)> = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| (d["code"].as_str().unwrap_or("").to_owned(), d["line"].as_u64().unwrap_or(0)))
        .collect();
    found.sort();
    assert_eq!(
        found,
        vec![
            ("C408".to_owned(), 6),
            ("FBT001".to_owned(), 4),
            ("RUF013".to_owned(), 8),
            ("RUF013".to_owned(), 12),
            ("T201".to_owned(), 3),
            ("UP018".to_owned(), 2),
        ],
    );
}

/// UP007 with `guest_host: node`: two strings that share the exact same tape value (one plain, one concatenated) only
/// report on the qualifying plain string, never broadcasting onto the skipped `concatenated_string`.
#[test]
fn ruff_up007_shared_tape_value_skips_concatenated_string() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("up007-shared-tape");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("a.py"),
        "from typing import Union\nx: \"int | Union[float, complex]\" = 1\ny: \"int | Union[flo\" \"at, complex]\" = 1\n",
    )
    .unwrap();
    let rule = crate::source_tree::native().join("../packs/python/rules/ruff-up007-non-pep604-annotation-union.rerail");
    let report = crate::code_rule_dsl::tools::run_policies(std::slice::from_ref(&rule), &dir, &dir.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let lines: Vec<u64> = report["diagnostics"].as_array().unwrap().iter().map(|d| d["line"].as_u64().unwrap_or(0)).collect();
    assert_eq!(lines, [2], "concatenated string on line 3 must be skipped despite shared tape value: {report:#}");
}

/// Gate ordering across request boundaries: `LOG004`/`LOG007`/`LOG014` must evaluate `rebound`'s inner aggregate gate
/// before `done_rebound_b` so a rebound logger name (`LOG007.py:21-24`) is not falsely flagged.
#[test]
fn ruff_log007_rebound_logger_is_not_reported() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("log007-rebound");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("a.py"),
        "from logging import exception\nexception(\"a\", exc_info=False)\nexception = lambda *args, **kwargs: None\nexception(\"b\", exc_info=False)\nexception(\"c\", exc_info=True)\n",
    )
    .unwrap();
    let rules = crate::source_tree::native().join("../packs/python/rules");
    let paths = [
        rules.join("ruff-log004-log-exception-outside-except-handler.rerail"),
        rules.join("ruff-log007-exception-without-exc-info.rerail"),
        rules.join("ruff-log014-exc-info-outside-except-handler.rerail"),
    ];
    let report = crate::code_rule_dsl::tools::run_policies(&paths, &dir, &dir.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let mut found: Vec<(String, u64)> = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| (d["code"].as_str().unwrap_or("").to_owned(), d["line"].as_u64().unwrap_or(0)))
        .collect();
    found.sort();
    assert!(found.iter().all(|(_, line)| *line == 2), "rebound `exception` on lines 4-5 must not fire: {found:?}");
    assert!(found.contains(&("LOG007".to_owned(), 2)), "LOG007 expected on line 2: {found:?}");
}

/// Specialized guest copies (`rr_in_annotation_0_plain_str`) must never match host-file `concatenated_string`s
/// with an empty guest aggregate (`""`), which previously caused `F601` false positives on distinct multi-line
/// concatenated dict keys (e.g. `django/db/backends/mysql/features.py:92,96,100`).
#[test]
fn ruff_f601_concatenated_dict_keys_are_distinct() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("f601-concat-keys");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("a.py"),
        "skips = {\n\
         \x20   \"key one \" \"part b\": {\"a\"},\n\
         \x20   \"key two \" \"part b\": {\"b\"},\n\
         \x20   \"key three \" \"part b\": {\"c\"},\n\
         }\n",
    )
    .unwrap();
    let rule = crate::source_tree::native().join("../packs/python/rules/ruff-f601-multi-value-repeated-key-literal.rerail");
    let report = crate::code_rule_dsl::tools::run_policies(std::slice::from_ref(&rule), &dir, &dir.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let diags = report["diagnostics"].as_array().unwrap();
    assert!(diags.is_empty(), "distinct concatenated string dict keys must not trigger F601: {report:#}");
}

/// Split rules with negations (`C400`/`C401`/`C403` `!c14_passthrough`), shared tape values with shadowing, and
/// `Placement::At` `host_node` (`PTH106` `"os.rmdir(1)" ""`) must match Ruff's exact `(line, col)` expectations.
#[test]
fn ruff_c400_and_pth106_string_annotations_exact_matches() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("c400-pth106-ann");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("c400.py"),
        "from typing import Dict\n\
         xs = range(3)\n\
         a: \"list(x for x in xs)\"\n\
         b: \"Dict['list(2 * x for x in xs)', int]\"\n\
         c = \"list(x for x in xs)\"\n\
         \n\
         \n\
         def f(list: int) -> \"list(x for x in xs)\":\n\
         \x20   d: \"list(x for x in xs)\"\n\
         \x20   return list\n\
         \n\
         \n\
         class C:\n\
         \x20   list = tuple\n\
         \x20   e: \"list(x for x in xs)\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("pth106.py"),
        "import os\n\
         p = \"x\"\n\
         z: \"os.rmdir(p)\" = 1\n\
         def f(b: \"os.rmdir(path=p)\" = 1) -> \"list['os.rmdir(p)']\":\n\
         \x20   k: \"os.rmdir(p)\"\n\
         \x20   import os\n\
         w: \"os.rmdir(p, p)\"\n\
         m: \"os.rmdir\" \"(p)\"\n\
         n: \"os.rmdir(1)\" \"\"\n\
         o: \"os.rmdir(\\x70)\"\n",
    )
    .unwrap();
    let rules = crate::source_tree::native().join("../packs/python/rules");
    let paths = [
        rules.join("ruff-c400-unnecessary-generator-list.rerail"),
        rules.join("ruff-pth106-os-rmdir.rerail"),
    ];
    let report = crate::code_rule_dsl::tools::run_policies(&paths, &dir, &dir.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let mut found: Vec<(String, u64, u64)> = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| (d["code"].as_str().unwrap_or("").to_owned(), d["line"].as_u64().unwrap_or(0), d["col"].as_u64().unwrap_or(0) + 1))
        .collect();
    found.sort();
    assert_eq!(
        found,
        vec![
            ("C400".to_owned(), 3, 5),
            ("C400".to_owned(), 4, 11),
            ("C400".to_owned(), 8, 22),
            ("PTH106".to_owned(), 3, 5),
            ("PTH106".to_owned(), 4, 11),
            ("PTH106".to_owned(), 4, 44),
            ("PTH106".to_owned(), 5, 9),
            ("PTH106".to_owned(), 9, 4),
        ],
        "unexpected diagnostics: {report:#}",
    );
}

/// Escaped/concatenated string annotations (`Placement::At` `host_node` + non-definite `string_annotation` in `hide.rs`)
/// for `PYI030`, `PYI050`, `PYI054`, and `PYI055`.
#[test]
fn ruff_pyi_complex_string_annotations_exact_matches() {
    let dir = crate::code_rule_dsl::fixtures::temp().with_extension("pyi-complex-ann");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("pyi030.py"),
        "from typing import Literal\n\
         a: \"Literal['a'] | Literal[\\\"b\\\"]\"\n\
         b: \"Literal[1] \" \"| Literal[2]\"\n\
         c: \"Literal[1] | Literal[2] | int\" \"\"\n\
         d: \"list[int] | Literal[1]\" \"\"\n\
         e: \"Literal[1] | Literal[2]\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("pyi050.pyi"),
        "from typing import NoReturn\n\
         def f(x: \"NoReturn\" \"\", y: \"(NoReturn)\", z: \"NoReturn  \", w: \"\\tNoReturn\"): ...\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("pyi054.pyi"),
        "from typing import Literal\n\
         a: \"Literal[1]\" \"\"\n\
         b: r\"Literal[\\x31]\"\n\
         c: \"Literal[\\q1]\"\n\
         d: u\"Literal[\\x31]\"\n\
         e: \"1\" \"2\"\n\
         f: \"list['Literal[1]' '']\"\n\
         g: (\"Literal[1]\"\n\
         \x20   \"\")\n\
         h: \"Literal[12345678901]\" \"\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("pyi055.pyi"),
        "from typing import Union\n\
         a: \"Union[type[int], type[str]]\" \"\"\n\
         b: \"type[int] | type[str]\" \"\"\n\
         c: \"Union[type[int], \\x74ype[str]]\"\n\
         d: \"type[int] | type[str] | None\" \"\"\n\
         e: \"Union[type[int] | type[str], int]\" \"\"\n\
         f: \"type[int] | Union[type[str], type[bytes]]\" \"\"\n\
         g: \"list['type[int]' '|type[str]']\"\n",
    )
    .unwrap();
    let rules = crate::source_tree::native().join("../packs/python/rules");
    let paths = [
        rules.join("ruff-pyi030-unnecessary-literal-union.rerail"),
        rules.join("ruff-pyi050-no-return-argument-annotation-in-stub.rerail"),
        rules.join("ruff-pyi054-numeric-literal-too-long.rerail"),
        rules.join("ruff-pyi055-unnecessary-type-union.rerail"),
    ];
    let report = crate::code_rule_dsl::tools::run_policies(&paths, &dir, &dir.join("out"), &serde_json::Value::Null).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let mut found: Vec<(String, u64, u64)> = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| (d["code"].as_str().unwrap_or("").to_owned(), d["line"].as_u64().unwrap_or(0), d["col"].as_u64().unwrap_or(0) + 1))
        .collect();
    found.sort();
    assert_eq!(
        found,
        vec![
            ("PYI030".to_owned(), 2, 4),
            ("PYI030".to_owned(), 3, 4),
            ("PYI030".to_owned(), 5, 4),
            ("PYI030".to_owned(), 6, 5),
            ("PYI050".to_owned(), 2, 10),
            ("PYI050".to_owned(), 2, 28),
            ("PYI050".to_owned(), 2, 45),
            ("PYI054".to_owned(), 2, 4),
            ("PYI054".to_owned(), 5, 4),
            ("PYI054".to_owned(), 7, 10),
            ("PYI054".to_owned(), 8, 5),
            ("PYI054".to_owned(), 10, 4),
            ("PYI055".to_owned(), 3, 4),
            ("PYI055".to_owned(), 5, 4),
            ("PYI055".to_owned(), 6, 4),
            ("PYI055".to_owned(), 8, 10),
        ],
        "unexpected diagnostics: {report:#}",
    );
}

#[test]
fn vue_script_context_axis_helpers_pass_their_tests() {
    let rules = crate::source_tree::native().join("../packs/vue/rules");
    let files = [
        rules.join("eslint-plugin-vue-no-watch-after-await.rerail"),
        rules.join("eslint-plugin-vue-no-side-effects-in-computed-properties.rerail"),
        rules.join("eslint-plugin-vue-return-in-computed-property.rerail"),
    ];
    let work = crate::code_rule_dsl::prefilter::fixtures::temp().with_extension("vue-ctx-tests");
    let mut ran = 0usize;
    let mut failed = Vec::new();
    for (k, file) in files.iter().enumerate() {
        for (j, test) in super::testing::tests(file).unwrap().into_iter().enumerate() {
            ran += 1;
            let dir = work.join(format!("{k}-{j}"));
            match super::testing::run(file, &test, &dir) {
                Ok(outcome) if outcome.passed() => {}
                Ok(outcome) => failed.push(format!("{}::{}: {:?} (findings {:?})", file.display(), test.name, outcome.failures, outcome.findings)),
                Err(e) => failed.push(format!("{}::{}: {e}", file.display(), test.name)),
            }
        }
    }
    let _ = std::fs::remove_dir_all(&work);
    assert!(ran >= 4, "expected at least 4 Vue .test blocks, ran {ran}");
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn ruff_pyi019_and_slf001_forms_stay_out_of_request_cycles() {
    let rules = crate::source_tree::native().join("../packs/python/rules");
    let files = [
        rules.join("ruff-pyi019-custom-type-var-for-self.rerail"),
        rules.join("ruff-slf001-private-member-access.rerail"),
    ];
    let work = crate::code_rule_dsl::prefilter::fixtures::temp().with_extension("py-form-tests");
    let mut ran = 0usize;
    let mut failed = Vec::new();
    for (k, file) in files.iter().enumerate() {
        for (j, test) in super::testing::tests(file).unwrap().into_iter().enumerate() {
            ran += 1;
            let dir = work.join(format!("{k}-{j}"));
            match super::testing::run(file, &test, &dir) {
                Ok(outcome) if outcome.passed() => {}
                Ok(outcome) => failed.push(format!("{}::{}: {:?} (findings {:?})", file.display(), test.name, outcome.failures, outcome.findings)),
                Err(e) => failed.push(format!("{}::{}: {e}", file.display(), test.name)),
            }
        }
    }
    let _ = std::fs::remove_dir_all(&work);
    assert!(ran >= 4, "expected at least 4 Python .test blocks, ran {ran}");
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn ruff_fbt003_pth109_pth202_string_annotation_probes_exact_matches() {
    let rules = crate::source_tree::native().join("../packs/python/rules");
    let work = crate::code_rule_dsl::prefilter::fixtures::temp().with_extension("py-ann-probes");
    let run_one = |rule: &str, name: &str, body: &str| -> Vec<(String, i64, i64)> {
        let dir = work.join(name);
        let src = dir.join("src");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join(format!("{name}.py")), body).unwrap();
        let report = crate::code_rule_dsl::tools::run_rr(&rules.join(rule), &src, &dir.join("out"), &serde_json::Value::Null).unwrap();
        let mut got: Vec<(String, i64, i64)> = report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| (d["code"].as_str().unwrap_or("").to_owned(), d["line"].as_i64().unwrap_or(-1), d["col"].as_i64().unwrap_or(-1) + 1))
            .collect();
        got.sort();
        got
    };
    let pth109 = run_one(
        "ruff-pth109-os-getcwd.rerail",
        "pth109",
        "import os\np = \"x\"\nz: \"os.getcwd()\" = 1\ndef f(b: \"os.getcwdb()\" = 1) -> \"list['os.getcwd()']\":\n    k: \"os.getcwd()\"\n    import os\nw: \"os.getcwd(p, os)\"\nm: \"os.getcwd\" \"(p)\"\nn: \"os.getcwd()\" \"\"\no: \"os.getcwd(\\x29)\"\n",
    );
    let fbt003 = run_one(
        "ruff-fbt003-boolean-positional-value-in-call.rerail",
        "fbt003",
        "from typing import List, Literal\ndef g(*a): return a\nd: \"List['g(True)']\"\ne: \"Literal['g(True)']\"\n",
    );
    let pth202 = run_one(
        "ruff-pth202-os-path-getsize.rerail",
        "pth202",
        "import os\nfrom typing import Annotated, List, Literal\n\na: \"List['os.path.getsize(1)']\"\nb: \"Literal['os.path.getsize(1)']\"\nc: Annotated[int, \"os.path.getsize('f')\"]\nd: \"((os.path.getsize))('f')\"\ne: \"List['List[\\\"os.path.getsize(filename=1)\\\"]']\"\n",
    );
    let _ = std::fs::remove_dir_all(&work);
    assert_eq!(
        pth109,
        vec![
            ("PTH109".into(), 3, 5),
            ("PTH109".into(), 4, 11),
            ("PTH109".into(), 4, 40),
            ("PTH109".into(), 5, 9),
            ("PTH109".into(), 7, 5),
            ("PTH109".into(), 9, 4),
        ]
    );
    assert_eq!(fbt003, vec![("FBT003".into(), 3, 13)]);
    assert_eq!(
        pth202,
        vec![
            ("PTH202".into(), 4, 11),
            ("PTH202".into(), 7, 7),
            ("PTH202".into(), 8, 4),
        ]
    );
}
