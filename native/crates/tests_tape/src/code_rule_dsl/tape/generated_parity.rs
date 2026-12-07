//! Seeded source generation across the production dialect registry and the persisted tape layouts.
//! RERAIL_FUZZ_CASES sets the number of cases per priority dialect (one quarter for the others).
//! RERAIL_FUZZ_FIRST sets the first case number. RERAIL_FUZZ_DIALECT selects one dialect by label.
//! Set RERAIL_FUZZ_ALL_FAILURES to print every failing case and layout.

#[path = "expression_cases.rs"]
mod expression_cases;

#[path = "scaling.rs"]
mod scaling;

#[path = "large_trees.rs"]
mod large_trees;

#[path = "aot_fuzz.rs"]
mod aot_fuzz;

#[path = "fuzz_regressions.rs"]
mod fuzz_regressions;

#[path = "libfuzzer_tape.rs"]
mod tape_model;

#[path = "mapped_fuzz.rs"]
mod mapped_fuzz;

#[cfg(rerail_libfuzzer)]
#[path = "libfuzzer.rs"]
mod libfuzzer;

use super::super::{formats, tests};
use super::*;
use crate::code_rule_dsl::language;
use formats::Format;

const PRIORITY: &[GrammarDialect] = &[
    GrammarDialect::Rr,
    GrammarDialect::Python,
    GrammarDialect::Json,
    GrammarDialect::Java,
    GrammarDialect::Rust,
];

struct Draw(u64);

impl Draw {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    fn pick<'a>(&mut self, values: &[&'a str]) -> &'a str {
        values[self.below(values.len())]
    }

    fn expr(&mut self, depth: usize) -> String {
        if depth == 0 || self.below(4) == 0 {
            return self.below(1000).to_string();
        }
        let left = self.expr(depth - 1);
        let right = self.expr(depth - 1);
        let op = self.pick(&["+", "-", "*"]);
        format!("({left} {op} {right})")
    }

    fn json(&mut self, depth: usize) -> String {
        match if depth > 0 {
            self.below(8)
        } else {
            self.below(4)
        } {
            0 => self.pick(&["true", "false", "null"]).into(),
            1 => self
                .pick(&[r#""\\u00e9""#, r#""a\\"b""#, r#""🚀""#, r#""x\\ny""#])
                .into(),
            2 => format!("-{}.{}e-2", self.below(500), self.below(100)),
            3 => self.below(100000).to_string(),
            kind => {
                let count = self.below(5);
                let sep = self.pick(&[",", ", ", ",\n\t"]);
                let items = (0..count)
                    .map(|i| {
                        let value = self.json(depth - 1);
                        if kind < 6 {
                            value
                        } else {
                            format!(r#""key{i}":{value}"#)
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(sep);
                if kind < 6 {
                    format!("[{items}]")
                } else {
                    format!("{{{items}}}")
                }
            }
        }
    }
}

fn source(d: GrammarDialect, case: u64) -> String {
    use GrammarDialect::*;
    let tag = u64::from(language::tape_tag(d).unwrap());
    let mut r = Draw(case.wrapping_mul(0x9e3779b97f4a7c15) ^ (tag << 32) ^ 0x5eed1234);
    let mut text = String::new();
    let terms = 1 + r.below(4);
    for i in 0..terms {
        let name = format!("v{i}_{}", r.below(10000));
        let expr = r.expr(4);
        let word = r.pick(&["alpha", "café", "雪", "😀", ""]);
        let template = match d {
            Rr => r.pick(&[
                ".decl NAME(x:number)\nNAME(EXPR).\n",
                "NAME(x) :- a(x), b(x).\n",
                "NAME(\"WORD\", EXPR).\n",
                ".decl NAME(n: number, s: symbol)\nNAME(n, s) :- input(n, s), n > EXPR.\n",
                "// WORD\nNAME(x) :- edge(x, y), !excluded(y).\n",
                ".violation NAME(at: node) code \"TAG\" \"WORD\"\nNAME(c) :- call(c, \"WORD\").\n",
            ]),
            Python => r.pick(&[
                "def NAME(x=EXPR):\n    return [x, 'WORD']\n",
                "NAME = {'WORD': EXPR}\n",
                "if EXPR:\n    NAME = f'WORD{1}'\n",
                "@wrap('WORD')\nasync def NAME(xs: list[int]):\n    return {i: EXPR for i in xs if i}\n",
                "def NAME(item):\n    match item:\n        case {'WORD': [x, *rest]} if x:\n            return (EXPR, *rest)\n",
                "try:\n    with open('WORD') as NAME:\n        x = NAME.read()\nexcept (OSError, ValueError) as err:\n    raise RuntimeError(EXPR) from err\n",
            ]),
            Json => {
                let value = r.json(5);
                text.push_str(&value);
                break;
            }
            Java => r.pick(&[
                "class NAME { int f() { return EXPR; } }\n",
                "interface NAME { int x = EXPR; }\n",
                "class NAME { String s = \"WORD\"; int x = EXPR; }\n",
                "record NAME<T>(T value) { int f(int n) { return switch (n) { case 0 -> EXPR; default -> n; }; } }\n",
                "class NAME<T extends Comparable<T>> { java.util.function.IntUnaryOperator f = x -> x + EXPR; java.util.List<? super T> xs; }\n",
                "@Deprecated class NAME { void f() { try { throw new Exception(\"WORD\"); } catch (Exception e) { int n = EXPR; } } }\n",
            ]),
            Rust => r.pick(&[
                "fn NAME() -> i32 { EXPR }\n",
                "const NAME: (i32, &str) = (EXPR, \"WORD\");\n",
                "mod NAME { pub fn f() { let _x = [EXPR]; } }\n",
                "fn NAME<'a, T: Copy>(x: &'a [T]) -> Option<T> { match x { [v, ..] => Some(*v), [] => None } }\n",
                "#[derive(Debug)] enum NAME<T> { Text(&'static str), Pair { x: T, y: i32 } }\n",
                "macro_rules! NAME { ($x:expr) => {{ ($x, r#\"WORD\"#, EXPR) }}; }\n",
            ]),
            C | UglyklExpanded => "int NAME(void) { return EXPR; }\n",
            Cpp => "namespace NAME { constexpr int value = EXPR; }\n",
            CSharp => "class NAME { int F() { return EXPR; } }\n",
            Css => ".NAME { width: calc(EXPR * 1px); content: 'WORD'; }\n",
            Go => {
                if i == 0 {
                    text.push_str("package p\n");
                }
                "func NAME() int { return EXPR }\n"
            }
            Kotlin => "fun NAME(): Int = EXPR\n",
            Scala => "object NAME { val x: Int = EXPR }\n",
            Swift => "func NAME() -> Int { return EXPR }\n",
            JavaScript => "const NAME = () => ['WORD', EXPR];\n",
            TypeScript => "const NAME: number = EXPR;\n",
            Tsx => "const NAME = <span title=\"WORD\">{EXPR}</span>;\n",
            Php => {
                if i == 0 {
                    text.push_str("<?php\n");
                }
                "$NAME = ['WORD', EXPR];\n"
            }
            Sql => "SELECT EXPR AS NAME, 'WORD' FROM t;\n",
            Blade => "<p class=\"NAME\">WORD {{ EXPR }}</p>\n",
            Html => "<div id=\"NAME\">WORD<span>EXPR</span></div>\n",
            Markdown => "## NAME\n\n*WORD* and [EXPR](NAME)\n\n",
            MarkdownInline => "*WORD* [EXPR](NAME) ",
            Vue => "<template><span>WORD</span></template>\n<script>const NAME = EXPR;</script>\n",
            Uglykl => "#define NAME EXPR\nint use_NAME(void) { return NAME; }\n",
            BraceFormat => "WORD {NAME:>8} {{literal}} ",
            PercentFormat => "WORD %(NAME)08d %% ",
            Regex => "(?:NAME|[a-z]+)WORD?",
            EslintDirective => {
                if i == 0 {
                    text.push_str("/* eslint-disable ");
                } else {
                    text.push_str(", ");
                }
                "group/NAME"
            }
            _ => panic!("missing generator for {d:?}"),
        };
        text.push_str(
            &template
                .replace("NAME", &name)
                .replace("WORD", word)
                .replace("EXPR", &expr),
        );
    }
    if d == EslintDirective {
        text.push_str(" */");
    }
    if case % 3 == 1 {
        text = text.replace('\n', "\r\n");
    }
    // Editor inputs ending between tokens, including after a multibyte character.
    if case % 8 == 7 {
        let at = r.below(text.len() + 1);
        text.truncate(text.floor_char_boundary(at));
    }
    text
}

fn documents(doc: &TapeDoc) -> Vec<Vec<NodeRecord>> {
    let mut all = vec![tape_records(doc)];
    if let Some(guests) = doc.guests() {
        all.extend(guests.iter().map(|guest| tape_records(&guest.doc)));
    }
    all
}

fn check_parser(
    grammar: &Arc<Grammar>,
    source: &str,
    doc: &TapeDoc,
    bytes: &[u8],
) -> Result<(), String> {
    let d = grammar.dialect();
    if d.kinds().grammar().is_some() {
        let view = language::parse_input(d, source);
        let tree = if d == GrammarDialect::Json {
            let stripped = crate::code_rule_dsl::transducer::packed::json_parser::fallback::without_trailing_commas(&view);
            if stripped != view {
                let candidate = StrDoc::new(&stripped, d);
                if !candidate.tree.root_node().has_error() {
                    candidate
                } else {
                    StrDoc::new(&view, d)
                }
            } else {
                StrDoc::new(&view, d)
            }
        } else {
            StrDoc::new(&view, d)
        };
        tree_parity(&tree, source, doc)?;
    } else if d == GrammarDialect::Rr {
        if tests::packed_rr_tape(grammar, source) != bytes {
            return Err("statement parser disagrees".into());
        }
    } else if d == GrammarDialect::Blade {
        let tree = parse_tree(source.as_bytes()).map_err(|e| format!("{e:?}"))?;
        blade_tree_parity(&tree, source, doc)?;
    }
    if d == GrammarDialect::Json {
        let valid = serde_json::from_str::<serde_json::Value>(source).is_ok();
        for (route, _) in parser_routes()
            .into_iter()
            .filter(|(r, _)| r.dialect == d && r.runs)
        {
            match route.parser.parse(grammar, &source.into(), &|| false) {
                Some(Ok(other)) if other.primary.to_bytes()? != bytes => {
                    return Err(format!("{} disagrees", route.name));
                }
                Some(Err(e)) => return Err(format!("{}: {e:?}", route.name)),
                None if valid => {
                    return Err(format!("{} refused valid JSON", route.name));
                }
                _ => {}
            }
        }
        match tests::bitlex_image(source) {
            Some(other) if other.to_bytes()? != bytes => {
                return Err("Bitlex disagrees".into());
            }
            None if valid => {
                return Err("Bitlex refused valid JSON".into());
            }
            _ => {}
        }
    }
    Ok(())
}

fn check_case(grammar: &Arc<Grammar>, source: &str, case: u64) -> Result<usize, String> {
    check_case_detail(grammar, source, case).map(|(nodes, _)| nodes)
}

/// Like `check_case`, also returning whether the parsed syntax tree had no error/missing nodes.
fn check_case_detail(
    grammar: &Arc<Grammar>,
    source: &str,
    case: u64,
) -> Result<(usize, bool), String> {
    let mut errors = Vec::new();
    let mut baseline = Vec::new();
    for name in ["16", "16z", "17", "17p", "17l", "17b"] {
        let format = Format::parse(name)?;
        let result = formats::as_run(format, || -> Result<(), String> {
            let image = TapeImage::parse(grammar, source, &|| false).ok_or("parser gave up")??;
            if image.primary.format() != format {
                return Err(format!("wrote {}", image.primary.format().name()));
            }
            let restored = image.round_trip(grammar)?;
            let bytes = image.primary.to_bytes()?;
            if bytes != restored.primary.to_bytes()? {
                return Err("noncanonical round trip".into());
            }
            let mut draw = Draw(case.wrapping_mul(71) ^ (source.len() as u64 + 1));
            let cut = draw.below(bytes.len());
            if TapeImage::from_bytes(&bytes[..cut], grammar).is_ok() {
                return Err(format!(
                    "accepted an interrupted write of {cut}/{} bytes",
                    bytes.len()
                ));
            }
            let doc = TapeDoc::restore(
                Arc::new(source.to_owned().into()),
                grammar.clone(),
                &restored,
                &|| false,
            )?;
            let records = documents(&doc);
            if name == "16" {
                baseline = records;
                check_parser(grammar, source, &doc, &bytes)?;
            } else if !baseline.is_empty() {
                if baseline.len() != records.len() {
                    return Err("derived document count changed".into());
                }
                for (want, got) in baseline.iter().zip(&records) {
                    compare_records(want, got, "cross-format nodes")?;
                }
            }
            Ok(())
        });
        if let Err(error) = result {
            errors.push(format!("{name}: {error}"));
        }
    }
    if errors.is_empty() {
        let valid_syntax = !baseline.is_empty()
            && baseline[0].iter().all(|node| !node.error && !node.missing);
        Ok((baseline.iter().map(Vec::len).sum(), valid_syntax))
    } else {
        Err(errors.join(" | "))
    }
}

#[test]
#[ignore = "seeded parser and tape reader campaign; run by name with --ignored --nocapture"]
fn generated_sources_match_across_tape_formats() {
    let setting = |name, default| {
        std::env::var(name).map_or(default, |s| s.parse::<u64>().expect("numeric fuzz setting"))
    };
    let first = setting("RERAIL_FUZZ_FIRST", 0);
    let cases = setting("RERAIL_FUZZ_CASES", 128);
    assert!(cases > 0);
    let filter = std::env::var("RERAIL_FUZZ_DIALECT").ok();
    let show_all_failures = std::env::var_os("RERAIL_FUZZ_ALL_FAILURES").is_some();
    let mut total_failures = 0;
    let mut dialects = 0;
    for d in PRIORITY
        .iter()
        .chain(
            GrammarDialect::all()
                .iter()
                .filter(|d| !PRIORITY.contains(d)),
        )
        .copied()
    {
        let Some(label) =
            language::label(d).filter(|l| filter.as_deref().is_none_or(|f| f == *l) && d.built())
        else {
            continue;
        };
        let grammar = Grammar::embedded(d).unwrap();
        let n = if PRIORITY.contains(&d) || filter.is_some() {
            cases
        } else {
            cases.div_ceil(4)
        };
        let (mut failures, mut nodes, mut fallbacks) = (0, 0, 0);
        let (mut crlf_failures, mut pass_with_lf) = (0, 0);
        if d == GrammarDialect::Json {
            let kernels = parser_routes()
                .into_iter()
                .filter(|(r, _)| r.dialect == d && r.runs)
                .map(|(r, _)| r.name)
                .collect::<Vec<_>>();
            eprintln!("JSON implementations on this CPU: {}", kernels.join(", "));
        }
        for case in first..first.checked_add(n).unwrap() {
            let text = source(d, case);
            if let Some(parser) = tree_parser(d)
                && d.kinds().grammar().is_some()
                && parser
                    .parse(&grammar, &text.as_str().into(), &|| false)
                    .is_none()
            {
                fallbacks += 1;
            }
            match check_case(&grammar, &text, case) {
                Ok(count) => nodes += count,
                Err(why) => {
                    if text.contains("\r\n") {
                        crlf_failures += 1;
                        if check_case(&grammar, &text.replace("\r\n", "\n"), case).is_ok() {
                            pass_with_lf += 1;
                        }
                    }
                    if show_all_failures || failures < 3 {
                        eprintln!("{label} case {case}: {why}");
                    }
                    failures += 1;
                }
            }
        }
        eprintln!(
            "{label}: {n} cases, {failures} failures, {nodes} node records in passing cases, {fallbacks} tree-sitter fallbacks"
        );
        if crlf_failures > 0 {
            eprintln!(
                "{label}: {crlf_failures} failing inputs contain CRLF, {pass_with_lf} pass after conversion to LF"
            );
        }
        total_failures += failures;
        dialects += 1;
    }
    assert!(dialects > 0, "no built dialect matched {filter:?}");
    assert_eq!(total_failures, 0);
}

/// The fragment entry points have different roots from files, even in the same dialect.
#[test]
#[ignore = "seeded fragment reader parity"]
fn generated_fragments_match_across_tape_formats() {
    for &(name, dialect, start, _) in language::fragments() {
        if !dialect.built() {
            continue;
        }
        let grammar = Grammar::embedded(dialect).unwrap();
        for case in 0..256 {
            let mut r = Draw(0x561dee ^ ((case + 1) * 1151));
            let expr = r.expr(4);
            let word = r.pick(&["alpha", "café", "雪"]);
            let source = match name {
                "annotation" => format!("dict[str, tuple[T{case}, list[int]]]"),
                "python-pattern" => format!("f{case}($X, {expr})"),
                "jsx" => format!("<div title=\"{word}\"><i>{{{expr}}}</i></div>"),
                "html-element" => format!("<div data-id=\"{case}\">{word}<b>{expr}</b></div>"),
                _ => panic!("missing fragment generator for {name}"),
            };
            let refused = check_fragment(&grammar, &source, start).unwrap();
            assert!(!refused, "{name} {case}");
        }
        eprintln!("{name}: 256 fragments, six layouts");
    }
}

/// Guest grammars also feed a tree reader directly, without a file's persisted tape.
#[test]
#[ignore = "seeded literal parser and subtree reader parity"]
fn generated_literals_preserve_nodes_in_the_subtree_reader() {
    use crate::code_rule_dsl::literal::Grammar as Literal;
    for grammar in Literal::all() {
        if grammar.name() == "testChars" {
            continue;
        }
        for case in 0..512 {
            let mut r = Draw((case + 1) * 0x7f123);
            let word = r.pick(&["é", "abc", "雪", "😀", "_"]);
            let n = r.below(200);
            let mut s = match grammar.name() {
                "percentFormat" | "printfFormat" => format!("{word} %0{n}d %s %%"),
                "scanfFormat" => format!("{word} %{n}[a-z] %*d"),
                "braceFormat" | "rustFormat" => format!("{word} {{value:>{n}}} {{{{x}}}}"),
                "identifierWords" => format!("HTTP{n}Alpha_{word}Value"),
                "pythonFString" => format!("f'{word}{{value{n}!r:>8}}'"),
                "annotation" => format!("dict[str, T{n} | None]"),
                "eslintDirective" => format!("/* eslint-disable rule-{n}, scope/x -- {word} */"),
                "phpDoc" => format!("/** @param array<string, T{n}> $v {word} */"),
                "regex" => format!("(?:{word}|[ab]{{1,{}}})+", n + 1),
                name => panic!("missing literal generator for {name}"),
            };
            if case % 4 == 3 {
                s.truncate(s.floor_char_boundary(r.below(s.len() + 1)));
            }
            check_literal(*grammar, &s)
                .unwrap_or_else(|error| panic!("{} case {case}: {error}", grammar.name()));
        }
        eprintln!("{}: 512 literals", grammar.name());
    }
}

fn check_fragment(grammar: &Arc<Grammar>, source: &str, start: &str) -> Result<bool, String> {
    use rerail_tape_format::tape::Tape as _;
    let want_root = if start == "pattern_module" {
        "module"
    } else {
        start
    };
    let mut baseline = None;
    let mut refused = false;
    for name in ["16", "16z", "17", "17p", "17l", "17b"] {
        formats::as_run(Format::parse(name)?, || -> Result<(), String> {
            let image = TapeImage::parse_from(grammar, source, start, &|| false)
                .ok_or("registered fragment start unavailable")??
                .round_trip(grammar)?;
            let cache = image.primary.own_cache();
            let tape = image.primary.tape_in(cache.as_ref());
            if tape.len() == 0 || tape.subtree_end(0) != tape.len() {
                return Err("fragment does not have one root".into());
            }
            let root = tape.table().entry(tape.code(0));
            let is_error = root.flags & CODE_ERROR != 0;
            if is_error {
                let begin = source.len() - source.trim_start().len();
                let end = source.trim_end().len().max(begin);
                if tape.len() != 1 || tape.start(0) != begin as u64 || tape.end(0) != end as u64 {
                    return Err("refused fragment has the wrong error span or children".into());
                }
            } else if grammar.kind_name(root.kind) != Some(want_root) {
                return Err(format!(
                    "expected {want_root} root, got {:?}",
                    grammar.kind_name(root.kind)
                ));
            }
            let nodes = (0..tape.len())
                .map(|i| {
                    (
                        tape.code(i),
                        tape.start(i),
                        tape.end(i),
                        tape.subtree_end(i),
                        tape.parent(i),
                    )
                })
                .collect::<Vec<_>>();
            if let Some(want) = &baseline {
                if want != &nodes {
                    return Err("fragment nodes disagree across tape layouts".into());
                }
            } else {
                baseline = Some(nodes);
                refused = is_error;
            }
            Ok(())
        })
        .map_err(|error| format!("{name}: {error}"))?;
    }
    Ok(refused)
}

fn check_literal(
    grammar: crate::code_rule_dsl::literal::Grammar,
    source: &str,
) -> Result<(), String> {
    if grammar.name() == "regex" {
        crate::code_rule_dsl::text::check_regex_compile(source);
    }
    use crate::code_rule_dsl::literal::{HostMap, SubTree};
    let root = grammar.parse(source);
    let mut expected = Vec::new();
    let mut stack = vec![(&root, None)];
    while let Some((node, parent)) = stack.pop() {
        let index = expected.len() as u32;
        if source.get(node.start..node.end).is_none() {
            return Err(format!(
                "node {index} has span {}..{} outside its source text",
                node.start, node.end
            ));
        }
        expected.push((
            node.kind, node.field, node.start, node.end, parent, node.named,
        ));
        stack.extend(node.children.iter().rev().map(|c| (c, Some(index))));
    }
    let tree = SubTree::new(grammar, source.to_owned(), 0, root, HostMap::Exact(0));
    let mut actual = tree.preorder().map(|n| {
        (
            n.kind,
            n.field,
            n.start as usize,
            n.end as usize,
            n.parent,
            n.named,
        )
    });
    for (i, want) in expected.iter().enumerate() {
        let got = actual.next();
        if got != Some(*want) {
            return Err(format!("literal node {i}: expected {want:?}, read {got:?}"));
        }
    }
    if actual.next().is_some() {
        return Err("literal subtree reader returned extra nodes".into());
    }
    Ok(())
}
