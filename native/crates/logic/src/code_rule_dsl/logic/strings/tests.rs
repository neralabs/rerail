use rerail_blocks::vector::Vector;
use super::*;

/// The text passes (`plan::corpus::preparation::text`) over program `text`, as a program of no Python parts reads them:
/// the version they make, and its vocabulary.
fn prepared(text: &str) -> std::result::Result<(Arc<crate::code_rule_dsl::logic::program_image::Version>, Vocabulary), String> {
    let v = crate::code_rule_dsl::logic::rr::parse_version(text).map_err(|e| format!("{e:?}"))?;
    let mut p = crate::code_rule_dsl::logic::program_image::manager::Pipeline::new("the text passes", v);
    let found = crate::code_rule_dsl::logic::plan::corpus::preparation::text::passes(&mut p, crate::code_rule_dsl::language::GrammarDialect::TypeScript)?;
    Ok((p.finish()?.0, found.vocabulary))
}

/// Each rule of `v`, a line each.
fn rules_of(v: &crate::code_rule_dsl::logic::program_image::Version) -> String {
    v.rules().map(|r| v.show_rule(r)).collect::<Vec<_>>().join("\n")
}

#[test]
fn case_predicates_use_rust_unicode_properties_not_regex_tables() {
    use rusqlite::types::Value;
    for (text, expected) in [
        ("", [1, 1, 0, 0]),
        ("_1", [1, 1, 0, 0]),
        ("a1", [1, 0, 1, 0]),
        ("A1", [0, 1, 0, 1]),
        ("aA", [0, 0, 0, 0]),
        ("日本", [0, 0, 0, 0]),
        ("a日", [0, 0, 1, 0]),
        ("A日", [0, 0, 0, 1]),
        ("ǅx", [0, 0, 1, 0]),
        // The pinned Unicode 17 tables classify U+0295 as alphabetic but uncased.
        ("ʕ", [0, 0, 0, 0]),
        ("ʕx", [0, 0, 1, 0]),
    ] {
        for (name, result) in ["is_lowercase", "is_uppercase", "is_cased_lowercase", "is_cased_uppercase"].into_iter().zip(expected) {
            assert_eq!(functions::eval(name, &[text], &[]), Value::Integer(result), "{name}({text:?})");
        }
    }
}

#[test]
fn literal_tests() {
    assert!(test("prefix", "_private", "_"));
    assert!(!test("prefix", "public", "_"));
    assert!(test("suffix", "fetch_async", "_async"));
    assert!(test("contains", "SqlServerPlan", "Server"));
    assert!(!test("contains", "plan", "Plan"), "case matters");
}

#[test]
fn globs_respect_path_segments() {
    assert!(test("glob", "impl/common/fts/manager.py", "impl/**/*.py"));
    assert!(test("glob", "impl/x.py", "impl/**/*.py"), "** matches no segment too");
    assert!(test("glob", "impl/sqlite/fts/a/b.py", "impl/*/fts/**"));
    assert!(!test("glob", "impl/a/b/fts/c.py", "impl/*/fts/**"), "* is one segment");
    assert!(!test("glob", "lib/impl/x.py", "impl/**/*.py"), "anchored at the start");
    assert!(test("glob", "plan_steps/x.py", "plan_*/*.py"));
    assert!(!test("glob", "a.py", "[unclosed"), "an invalid glob matches nothing");
}

fn matcher(op: &str, patterns: &[&str]) -> Matcher {
    Matcher::new(op, &patterns.iter().map(|p| (*p).to_owned()).collect::<Vec<_>>()).unwrap()
}

#[test]
fn sets_mean_any_of_their_patterns() {
    let m = matcher("glob", &["_*branch_tip*", "_*revision_cache*", "[A-Z]*Step", "conn"]);
    assert!(m.is_match("_old_branch_tip_map"));
    assert!(m.is_match("_revision_cache"));
    assert!(m.is_match("ServerPlanStep"));
    assert!(m.is_match("conn"));
    assert!(!m.is_match("branch_tip"), "the leading _ is literal");
    assert!(!m.is_match("serverPlanStep"), "a class is a class");
    assert!(!m.is_match("connection"));
    let p = matcher("glob", &["**/tests/**", "*.py"]);
    assert!(p.is_match("a/tests/b.py"));
    assert!(p.is_match("x.py"));
    assert!(!p.is_match("a/x.py"), "* stays in one segment, also behind a literal shortcut");
    assert!(test("glob", "ServerPlanStep", &format!("*Intent{SET_SEP}*Step")), "SQL's sets");
}

#[test]
fn prefix_suffix_contains_sets_and_case() {
    let m = matcher("prefix", &["Sql", "_Sql"]);
    assert!(m.is_match("SqlRaw") && m.is_match("_SqlPrebuilt") && !m.is_match("RawSql"));
    let s = matcher("suffix", &["_async", "Async"]);
    assert!(s.is_match("fetch_async") && !s.is_match("async_fetch"));
    let i = matcher("icontains", &["Cursor"]);
    assert!(i.is_match("raw_cursor") && i.is_match("CURSORS") && !i.is_match("cur"));
    let e = matcher("iequals", &["Conn"]);
    assert!(e.is_match("CONN") && !e.is_match("conns"));
    let g = matcher("iglob", &["*_INFO"]);
    assert!(g.is_match("field_info"));
}

#[test]
fn words_are_whole_and_phrases_in_order() {
    let m = matcher("iword", &["select", "on delete"]);
    assert!(m.is_match("SELECT x FROM t"));
    assert!(m.is_match("REFERENCES t ON\n   DELETE CASCADE"));
    assert!(!m.is_match("selected rows"), "a whole word");
    assert!(!m.is_match("delete on t"), "in order");
    assert!(!matcher("word", &["SELECT"]).is_match("select"), "case matters");
}

#[test]
fn tests_on_text_relations_become_relations() {
    let (prog, v) = prepared(
        ".decl name(n: node, s: symbol)\n.input name\n.decl a(n: node)\n.decl b(n: node)\n.decl c(s: symbol)\n\
         a(n) :- name(n, s), (glob(\"_*\", s) ; glob(\"x*\", s)), !suffix(\"_async\", s).\n\
         b(n) :- name(n, s), (s = \"conn\" ; s = \"db\"), (glob(\"x*\", s) ; glob(\"_*\", s)).\n\
         c(s) :- name(_, t), s = @dot(t, \"x\"), prefix(\"_\", s).\n.output a, b, c\n",
    )
    .unwrap();
    // The glob set is one relation for both rules (patterns in any order); the computed string stays per row. The
    // tests are numbered by their content (operator, then patterns), not by the rules' order: the equality set 0,
    // the globs 1, the suffix 2.
    assert_eq!(v.tests.len(), 3, "{:?}", v.tests.iter().map(|t| &t.0).collect::<Vec<_>>());
    let text = rules_of(&prog);
    // The tests are numbered by their content, not the rules' order: each is named here by what it matches.
    let rows = v.rows(|i| ["_x", "x_async", "db", "y"][i], &[1, 2, 3, 4]);
    let suffix = rows.iter().position(|r| *r == [2]).expect("the suffix test");
    assert!(text.contains(&format!("!strtest_{suffix}($s)")), "{text}");
    assert!(text.contains("@prefix"), "{text}");
    let mut sorted = rows.clone();
    sorted.sort();
    assert_eq!(sorted, [vec![1, 2], vec![2], vec![3]], "the glob set, the suffix, the names");
}

/// `fstring_template`'s markers are the program's constants, each once; a marker that is not a constant is an error.
#[test]
fn fstring_template_markers_are_constants() {
    let decls = ".decl fstring_template(n: node, marker: symbol, v: symbol)\n.input fstring_template\n.decl a(n: node)\n";
    let prog = format!(
        "{decls}a(n) :- fstring_template(n, \"{{...}}\", v), glob(\"*FROM*\", v).\na(n) :- fstring_template(n, \"{{}}\", _), !fstring_template(n, \"{{...}}\", \"x\").\n.output a\n"
    );
    assert_eq!(prepared(&prog).unwrap().1.markers, ["{...}", "{}"]);
    let prog = format!("{decls}.decl m(s: symbol)\n.input m\na(n) :- m(k), fstring_template(n, k, _).\n.output a\n");
    assert!(prepared(&prog).err().unwrap().contains("constant marker"));
}

#[test]
fn regexes_and_their_rewrites_agree() {
    assert!(test("rx", "_branch_cache_x", r"^_\w*cache\w*$"));
    assert!(!test("rx", "branch_cache", r"^_\w*cache\w*$"));
    assert!(test("irx", "SELECT x", r"^select\b"));
    assert!(test("rx", "abca", r"(.).*\1"), "a backreference");
    assert!(!test("rx", "x", "("), "a pattern that does not parse matches nothing");
    assert!(test("iequals", "ConnectionId", "connectionid"));
    assert!(test("isuffix", "RelationshipSpec", "spec"));
    for (s, glob, rx) in [("impl/a/b.py", "impl/**/*.py", r"^impl/(?:.*/)?[^/]*\.py$"), ("fetch_async", "*_async", "_async$")] {
        assert_eq!(test("glob", s, glob), test("rx", s, rx), "{s} {glob} {rx}");
    }
}

/// `core.rerail`'s text functors give the values its comments give as examples.
#[test]
fn text_functors_follow_core_rr() {
    use super::functions::*;
    assert_eq!(pkg_up("a.b.c", 1), "a.b");
    assert_eq!(pkg_up("a.b.c", 0), "a.b.c");
    assert_eq!(pkg_up("a", 5), "");
    assert_eq!(pkg_up("", 1), "");
    assert_eq!(join("src/a", "../c"), "src/c");
    assert_eq!(join("src/a", "./b/../c.ts"), "src/a/c.ts");
    assert_eq!(glob_sub("@/*", "src/*", "@/lib/x"), "src/lib/x");
    assert_eq!(glob_sub("@/*", "src/*", "lib/x"), "");
    assert_eq!(slice("_name", 1, 5), "name");
    assert_eq!(slice("_name", -4, 5), "name");
    assert_eq!(convert("max-age", "camelCase", "dash"), "maxAge");
    assert_eq!(convert("maxAge", "snakeCase", ""), "max_age");
    assert_eq!(convert("max_age", "pascalCase", "underscore"), "MaxAge");
    // W's json_group_array: non-ASCII kept, controls escaped (core.rerail's @json_str).
    assert_eq!(json_str("a\"b\u{e9}\u{1f600}\u{1}\n"), "\"a\\\"b\u{e9}\u{1f600}\\u0001\\n\"");
}

/// Nested alternatives, which globset refuses, are expanded to one level (`public-api-triples.rerail`'s `hint`).
#[test]
fn globs_nest_alternatives() {
    let p = "{{versioned,}{databaseconnection,readtransaction},{lazyresult,lazyseq}}";
    for s in ["ReadTransaction", "VersionedReadTransaction", "LazySeq"] {
        assert!(super::test("iglob", s, p), "{s}");
    }
    for s in ["Versioned", "ReadTransactions", "x"] {
        assert!(!super::test("iglob", s, p), "{s}");
    }
    assert!(super::test("glob", "a,b", "{{a\\,b,c},d}"));
}

/// Data-layer text scanners read a file's lines (`src_line`, decision 0612) and copy them through relations of their
/// own (`candidate`, `selected`). A line is a span, its text read off the source whole (decision 0353 row 7), with no
/// long-text twin: a test of its own text and a test of a copy are both batched, their strings the vocabulary's. (A
/// `text(n, t)` of a node another literal binds has a twin, `t = @rr_node_text(n)` where `rr_long_text_node(n)`, whose
/// strings are in no vocabulary: a copy of it has a writer of computed strings, as
/// `computed_or_fact_writers_prevent_alias_vocabulary_rewrites` has, and its tests stay per row.)
#[test]
fn logical_line_predicates_and_aliases_use_the_vocabulary_batch() {
    let (program, vocabulary) = prepared(r##"
.decl src_line(d: number, l: number, sp: place)
.decl text(n: place, s: symbol)
.input src_line, text
.decl candidate(d: number, l: number, t: symbol)
.decl selected(d: number, l: number, t: symbol)
.decl finding(d: number, l: number)
candidate(d,l,t) :- document_line(d, sp), line_number(sp, l), place_text(sp,t), !prefix("#",t).
selected(d,l,t) :- candidate(d,l,t).
finding(d,l) :- selected(d,l,t), contains("inspect",t).
.output finding
"##).unwrap();
    // A line is a span, whose text is read off the source whole (decision 0353 row 7): no long-text twin, so the copy
    // (`selected`) has no writer of computed strings, and its test is batched as the line's own is (97d0508759). Each
    // `text` read of a node another literal binds has a twin (3cc50cc9b2), whose copies' tests stay per row.
    let names: Vec<&str> = vocabulary.tests.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names.len(), 2, "the line's own test and the copy's are batched: {names:?}");
    let rendered = rules_of(&program);
    let rule = |head: &str| rendered.lines().filter(|l| l.starts_with(head)).collect::<Vec<_>>();
    let candidate = rule("candidate(");
    assert_eq!(candidate.len(), 1, "a line has no long-text twin: {rendered}");
    assert!(candidate[0].contains("!strtest_") && !candidate[0].contains("@prefix"), "the batch's line tested by the vocabulary: {rendered}");
    let finding = rule("finding(");
    assert!(finding.iter().all(|r| r.contains("strtest_") && !r.contains("@contains(")), "the copy's test batched: {rendered}");
    let rows = vocabulary.rows(|i| ["#inspect", "inspect", "clean"][i], &[11, 12, 13]);
    let of = |r: &str| {
        let name = r.split("strtest_").nth(1).and_then(|t| t.split('(').next()).map(|k| format!("strtest_{k}")).expect("a test");
        rows[names.iter().position(|n| *n == name).expect("a batched test")].clone()
    };
    assert_eq!(of(candidate[0]), [11], "`prefix`'s rows: the strings that start with #");
    assert_eq!(of(finding[0]), [11, 12], "`contains`'s rows: the strings that contain inspect");
}

/// A second writer can construct strings that the prepared vocabulary never saw.
/// Optimising only the first writer would silently discard those findings.
#[test]
fn computed_or_fact_writers_prevent_alias_vocabulary_rewrites() {
    let (_, vocabulary) = prepared(r##"
.decl src_line(d: number, l: number, sp: place)
.decl text(n: place, s: symbol)
.input src_line, text
.decl combined(t: symbol)
.decl constant(t: symbol)
.decl finding(t: symbol)
combined(t) :- document_line(_, sp), place_text(sp,t).
combined(t) :- document_line(_, sp), place_text(sp,s), t = @dot(s,"added").
constant("invented").
constant(t) :- document_line(_, sp), place_text(sp,t).
finding(t) :- combined(t), suffix("added",t).
finding(t) :- constant(t), prefix("invented",t).
.output finding
"##).unwrap();
    assert!(vocabulary.tests.is_empty(), "all writers must supply prepared vocabulary symbols");
}

/// An existing signature verifies without changing the signed bytes; tampering, a bad key or a cut signature do
/// not. Ported from Data-layer-rule-expressivity (rr-migration engine, 109e4883a), checked against `@ed25519_ok`'s
/// one implementation (`logic::crypto`, W's `verify_ed25519`): its base64 transport is the strict, padded one, so
/// ASCII noise, padding past the end, leading padding and non-zero trailing bits are a failed check, not ignored.
#[test]
fn signed_allowlists_verify_existing_bytes_and_reject_tampering() {
    let key = "7e9776d87292ab633115bd6c07892a4bf56450fffb2dfcf13b3eba1866b9fbb6";
    let message = r#"{"allowlist":[],"linter":"lint_admin_async_purity","version":1}"#;
    let signature = "xN3ugqWFKXrfdfYHOWH14S9NfLPHCwnni7yf1errzrn17xHvVgd6C3y/QXR7mwfGPnFwpuq/HcCWAx9C2crzDg==";
    let verify = |k: &str, m: &str, s: &str| i64::from(crate::code_rule_dsl::logic::crypto::ed25519_ok(k, m, s));
    assert_eq!(verify(key, message, signature), 1);
    assert_eq!(verify(key, &message.replace("[]", "[\"added.py\"]"), signature), 0);
    assert_eq!(verify(key, message, "not base64"), 0);
    assert_eq!(verify("wrong key", message, signature), 0);
    assert_eq!(verify(key, message, &signature[..60]), 0);
    assert_eq!(verify(key, message, &format!("{} \n!?{}", &signature[..20], &signature[20..])), 0);
    assert_eq!(verify(key, message, &format!("{signature}===")), 0);
    assert_eq!(verify(key, message, &format!("=={signature}")), 0);
    assert_eq!(verify(key, message, &format!("{}h==", &signature[..85])), 0);
    assert_eq!(verify(key, message, &format!("{signature}\u{2603}")), 0);
}

/// A test of each of a constant table's values (`contains(x, t)` for each surface x) gains the test of the whole
/// table as one set before it, which the vocabulary answers once per string; the per-value test still decides.
#[test]
fn a_test_of_a_constant_tables_values_gains_the_whole_table_as_one_set() {
    let (program, vocabulary) = prepared(r##"
.decl src_line(d: number, l: number, sp: place)
.decl text(n: place, s: symbol)
.input src_line, text
.decl table(k: symbol, x: symbol)
table("dead", "alpha"). table("dead", "beta"). table("live", "gamma").
.decl surface(x: symbol)
surface(x) :- table("dead", x).
.decl finding(d: number, l: number, x: symbol)
finding(d,l,x) :- document_line(d, sp), line_number(sp, l), place_text(sp,t), surface(x), contains(x,t).
.output finding
"##).unwrap();
    let specs: Vec<_> = vocabulary.specs.iter().map(|(op, p)| format!("{op} {p:?}")).collect();
    assert_eq!(specs, [r#"contains ["alpha", "beta"]"#], "only the dead rows, as one set");
    let rendered = rules_of(&program);
    assert!(rendered.contains("strtest_") && rendered.contains("@contains"), "the set first, then each value: {rendered}");
    assert_eq!(vocabulary.rows(|i| ["an alpha", "gamma"][i], &[1, 2]), [rerail_blocks::vector![1]]);
}

/// Many batches' text tests at once, as jobs of one thread pool (a corpus run's file batches): each tests its new
/// strings on the pool while the others wait to. Holding the vocabulary's lock across that search hung the run: a
/// pool thread that took a piece of one batch's search, waiting in it, ran another batch's job, which waited on the
/// lock the first batch held, so neither piece finished.
#[test]
fn batches_test_their_strings_at_once_on_one_pool() {
    let (done, wait) = std::sync::mpsc::channel();
    // The test's threads, its pool's among them, on its object (decision 0442).
    let caller = rerail_prof::code_rule_dsl::logic::profile::caller();
    std::thread::spawn(move || {
        let _caller = caller.enter();
        let starts = caller.clone();
        let pool = rayon::ThreadPoolBuilder::new().num_threads(8).start_handler(move |_| std::mem::forget(starts.enter())).build().unwrap();
        for round in 0..4u32 {
            let vocabulary = Vocabulary::from_specs(&["strtest_0".to_owned()], vec![("prefix".to_owned(), vec!["item_1".to_owned()])]).unwrap();
            let (passed, expected) = (std::sync::Mutex::new(0usize), std::sync::Mutex::new(0usize));
            pool.scope(|s| {
                for batch in 0..96u32 {
                    let (vocabulary, passed, expected) = (&vocabulary, &passed, &expected);
                    s.spawn(move |_| {
                        // Each batch's strings are new to the vocabulary, and enough that the search splits across the pool.
                        // Made on the pool first, as a batch's facts are: a thread waiting here takes other batches' jobs.
                        use rayon::prelude::*;
                        let symbols: Vector<u32> = rerail_prof::code_rule_dsl::logic::profile::on_cores(|| (0..20_000).into_par_iter().map(|i| (round * 96 + batch) * 20_000 + i).collect());
                        let strings: Vec<String> = rerail_prof::code_rule_dsl::logic::profile::on_cores(|| symbols.par_iter().map(|s| format!("item_{s}")).collect());
                        let rows = vocabulary.rows(|i| strings[i].as_str(), &symbols);
                        *passed.lock().unwrap() += rows[0].len();
                        *expected.lock().unwrap() += strings.iter().filter(|s| s.starts_with("item_1")).count();
                    });
                }
            });
            let _ = done.send((passed.into_inner().unwrap(), expected.into_inner().unwrap()));
        }
    });
    for _ in 0..4 {
        let (passed, expected) = wait.recv_timeout(std::time::Duration::from_secs(120)).expect("the batches' text tests hung");
        assert_eq!(passed, expected);
    }
}

/// One test's passing symbols (`rows_of`) are `rows`' for that test, whether its strings are new to the vocabulary or
/// tested before (by `rows`, or by another test's `rows_of`), and over 64 tests (a second word of bits).
#[test]
fn one_tests_rows_are_its_share_of_every_tests() {
    let names: Vec<String> = (0..70).map(|k| format!("strtest_{k}")).collect();
    let specs: Vec<(String, Vec<String>)> = (0..70).map(|k| ("prefix".to_owned(), vec![format!("w{}", k % 7)])).collect();
    let vocabulary = Vocabulary::from_specs(&names, specs.clone()).unwrap();
    let strings: Vec<String> = (0..500).map(|i| format!("w{}_{i}", i % 9)).collect();
    let symbols: Vec<u32> = (0..500).collect();
    for k in [3, 66] {
        let one = vocabulary.rows_of(k, |i| strings[i].as_str(), &symbols[..200]);
        assert_eq!(one, (0..200i64).filter(|i| *i as usize % 9 == k % 7).collect::<Vec<_>>(), "test {k}, new strings");
    }
    let all = vocabulary.rows(|i| strings[i].as_str(), &symbols);
    let fresh = Vocabulary::from_specs(&names, specs).unwrap();
    for (k, rows) in all.iter().enumerate().take(70) {
        assert_eq!(&vocabulary.rows_of(k, |i| strings[i].as_str(), &symbols), rows, "test {k}, tested before");
        assert_eq!(&fresh.rows_of(k, |i| strings[i].as_str(), &symbols), rows, "test {k}, a vocabulary of its own");
    }
    assert!(vocabulary.rows_of(70, |i| strings[i].as_str(), &symbols).is_empty(), "no such test");
}

/// The data-layer programs' SQLite functions (decision 0107) give what SQLite's own give, over strings with
/// multi-byte characters, negative and zero positions, and patterns of `%` and `_`.
#[test]
fn sqlite_functions_as_sqlite_has_them() {
    use super::functions::eval;
    let db = rusqlite::Connection::open_in_memory().unwrap();
    let sql = |q: &str, args: &[&dyn rusqlite::ToSql]| -> rusqlite::types::Value { db.query_row(q, args, |r| r.get(0)).unwrap() };
    let words = ["", "a", "héllo wörld", "  pad  ", "_lazy_name", "x.y.z", "'quoted'"];
    for s in words {
        for (y, z) in [(1, 1), (0, 3), (-3, 2), (2, -1), (5, 100), (-20, 4), (3, 0), (1, -2)] {
            assert_eq!(eval("sql_substr", &[s], &[y, z]), sql("SELECT substr(?1, ?2, ?3)", &[&s, &y, &z]), "substr({s:?}, {y}, {z})");
            assert_eq!(eval("sql_substr2", &[s], &[y]), sql("SELECT substr(?1, ?2)", &[&s, &y]), "substr({s:?}, {y})");
            if s.is_ascii() {
                let bytes = sql("SELECT CAST(substr(CAST(?1 AS BLOB), ?2, ?3) AS TEXT)", &[&s, &y, &z]);
                assert_eq!(eval("sql_substr_bytes", &[s], &[y, z]), bytes, "substr_bytes({s:?}, {y}, {z})");
            }
        }
        for sub in ["", "l", "wö", "z", "lazy"] {
            assert_eq!(eval("sql_instr", &[s, sub], &[]), sql("SELECT instr(?1, ?2)", &[&s, &sub]), "instr({s:?}, {sub:?})");
        }
        for chars in [" ", "'\"", "._"] {
            assert_eq!(eval("sql_trim2", &[s, chars], &[]), sql("SELECT trim(?1, ?2)", &[&s, &chars]));
            assert_eq!(eval("sql_ltrim2", &[s, chars], &[]), sql("SELECT ltrim(?1, ?2)", &[&s, &chars]));
        }
        assert_eq!(eval("sql_trim", &[s], &[]), sql("SELECT trim(?1)", &[&s]));
        assert_eq!(eval("sql_upper", &[s], &[]), sql("SELECT upper(?1)", &[&s]));
        assert_eq!(eval("sql_length", &[s], &[]), sql("SELECT length(?1)", &[&s]));
        for p in ["%", "_%", "%lazy%", "X.Y.Z", "h_llo%", ""] {
            assert_eq!(eval("sql_like", &[s, p], &[]), sql("SELECT ?1 LIKE ?2", &[&s, &p]), "{s:?} LIKE {p:?}");
        }
    }
    for s in ["12", " -7x", "+3", "abc", "", "4.5"] {
        assert_eq!(eval("sql_cast_int", &[s], &[]), sql("SELECT CAST(?1 AS INTEGER)", &[&s]), "cast({s:?})");
    }
    for n in [0i64, 46, 0xe9, 0x1F600] {
        assert_eq!(eval("sql_char", &[], &[n]), sql("SELECT char(?1)", &[&n]), "char({n})");
    }
}

/// A native text test (`front::Native::TextTest`) printed as the rule it was made from and read back is the same
/// native under its own name: preparing the read program again makes no second native under the first.
#[test]
fn a_printed_native_text_test_is_read_back_as_itself() {
    let (program, _) = prepared(r##"
.decl ask(n: node)
.input ask
.decl node_text(n: node, t: symbol)
node_text(n, t) :- ask(n), t = @rr_node_text_any(n).
.decl hit(n: node)
hit(n) :- node_text(n, t), contains("pass", t).
.output hit
"##).unwrap();
    let natives = |p: &crate::code_rule_dsl::logic::program_image::Version| {
        crate::code_rule_dsl::logic::program_image::fields::ProgramFields::natives(p).iter().map(|(k, v)| format!("{k} {v:?}")).collect::<Vec<_>>()
    };
    let made = natives(&program);
    assert_eq!(made.len(), 1, "one native text test: {made:?}");
    let text = crate::code_rule_dsl::logic::rr::print_version(&program).unwrap();
    let (again, _) = prepared(&text).unwrap();
    assert_eq!(natives(&again), made, "{text}");
    assert_eq!(again.rules().count(), program.rules().count(), "{text}");
}
