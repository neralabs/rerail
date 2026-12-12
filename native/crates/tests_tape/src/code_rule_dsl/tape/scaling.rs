//! Opt-in throughput measurements for complete files and ordinary editor snapshots.
use super::*;
use std::hint::black_box;

// One complete record. The final record is either complete or left partway through an edit.
// A short prefix/suffix lets JSON, Go, Vue and list-like dialects keep a single document.
fn records(
    lang: &str,
) -> (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
) {
    match lang {
        "rr" => ("", "point(1,2).\n", "point(3,4).", "point(3,", ""),
        "python" => (
            "",
            "value = point(1, 2)\n",
            "last = point(3, 4)",
            "last = point(3,",
            "",
        ),
        "json" => (
            "[\n",
            "{\"x\":1,\"y\":2},\n",
            "{\"x\":3,\"y\":4}",
            "{\"x\":3,\"y\":",
            "]",
        ),
        "java" => (
            "class Points {\n",
            "int point() { return 1; }\n",
            "int last() { return 2; }",
            "int last() { return",
            "\n}",
        ),
        "rust" => (
            "",
            "fn point() -> i32 { 1 }\n",
            "fn last() -> i32 { 2 }",
            "fn last() ->",
            "",
        ),
        "c" | "cpp" | "uglykl" | "uglykl-expanded" => (
            "",
            "int point(void) { return 1; }\n",
            "int last(void) { return 2; }",
            "int last(void) { return",
            "",
        ),
        "csharp" => (
            "class Points {\n",
            "int Point() { return 1; }\n",
            "int Last() { return 2; }",
            "int Last() { return",
            "\n}",
        ),
        "go" => (
            "package points\n",
            "func point() int { return 1 }\n",
            "func last() int { return 2 }",
            "func last() int { return",
            "\n",
        ),
        "javascript" | "typescript" | "tsx" => {
            ("", "point(1, 2);\n", "point(3, 4);", "point(3,", "")
        }
        "kotlin" => (
            "",
            "fun point() = 1\n",
            "fun last() = 2",
            "fun last() =",
            "",
        ),
        "scala" => (
            "object Points {\n",
            "def point() = 1\n",
            "def last() = 2",
            "def last() =",
            "\n}",
        ),
        "swift" => (
            "",
            "func point() -> Int { return 1 }\n",
            "func last() -> Int { return 2 }",
            "func last() ->",
            "",
        ),
        "sql" => (
            "",
            "SELECT x FROM points;\n",
            "SELECT y FROM points;",
            "SELECT y FROM",
            "",
        ),
        "php" => (
            "<?php\n",
            "$p = point(1, 2);\n",
            "$p = point(3, 4);",
            "$p = point(3,",
            "",
        ),
        "css" => (
            "",
            ".point { width: 2px; }\n",
            ".last { width: 4px; }",
            ".last { width:",
            "",
        ),
        "html" | "blade" => ("", "<p>point</p>\n", "<em>last</em>", "<em", ""),
        "vue" => (
            "<template><section>\n",
            "<p>point</p>\n",
            "<em>last</em>",
            "<em",
            "\n</section></template>",
        ),
        "markdown" => (
            "",
            "A paragraph with *emphasis*.\n\n",
            "Final *paragraph*.",
            "Final *para",
            "",
        ),
        "markdown-inline" => (
            "",
            "A word with *emphasis*. ",
            "Final *word*.",
            "Final *wo",
            "",
        ),
        "brace-format" => ("", "value {x} ", "last {y}", "last {y", ""),
        "percent-format" => ("", "value %(x)s ", "last %(y)s", "last %(y", ""),
        "regex" => ("", "(ab)", "(cd)", "(c", ""),
        "eslint-directive" => (
            "/* eslint-disable ",
            "some-rule, ",
            "last-rule",
            "last-",
            " */",
        ),
        _ => panic!("no scaling fixture for {lang}"),
    }
}

fn timings<T>(mut action: impl FnMut() -> T) -> [u64; 3] {
    let start = Instant::now();
    drop(black_box(action()));
    let reps = (350_000 / start.elapsed().as_nanos().max(1)).clamp(1, 128) as u32;
    let mut batches = [0u64; 7];
    for value in &mut batches {
        let start = Instant::now();
        for _ in 0..reps {
            drop(black_box(action()));
        }
        *value = (start.elapsed().as_nanos() / u128::from(reps)) as u64;
    }
    batches.sort_unstable();
    [batches[1], batches[3], batches[5]]
}

fn reference_error(dialect: GrammarDialect, text: &str) -> Option<bool> {
    dialect.kinds().grammar().map(|_| {
        let view = language::parse_input(dialect, text);
        StrDoc::new(&view, dialect).tree.root_node().has_error()
    })
}

fn measure(grammar: &Arc<Grammar>, text: &str, format: &str) -> serde_json::Value {
    let parse = || TapeImage::parse(grammar, black_box(text), &|| false);
    let parse_ns = timings(parse);
    let image = match parse() {
        Some(Ok(image)) => image,
        other => {
            return json!({"parse_ns":parse_ns, "status":other.and_then(Result::err).unwrap_or_else(|| "parser declined file".into())});
        }
    };
    assert_eq!(image.primary.format(), Format::parse(format).unwrap());
    let input = Arc::new(text.to_owned().into());
    let restore = || TapeDoc::restore(Arc::clone(&input), grammar.clone(), &image, &|| false);
    let restore_ns = timings(restore);
    let doc = match restore() {
        Ok(doc) => doc,
        Err(error) => return json!({"parse_ns":parse_ns, "restore_ns":restore_ns, "status":error}),
    };
    let walk_ns = timings(|| {
        doc.root_node().dfs().fold(0usize, |sum, node| {
            let span = node.range();
            sum.wrapping_add(span.len())
                .wrapping_add(node.kind_id() as usize)
        })
    });
    let mut span_bytes = 0u64;
    let mut preceding_siblings = 0u64;
    for node in doc.root_node().dfs() {
        span_bytes += node.range().len() as u64;
        let k = node.children().count() as u64;
        preceding_siblings += k * k.saturating_sub(1) / 2;
    }
    let dialect = grammar.dialect();
    let selected = tree_parser(dialect);
    let direct = |p: &dyn TreeParser| p.parse(grammar, &black_box(text).into(), &|| false);
    let selected_declined = selected.map(|p| direct(p).is_none());
    let direct_ns = selected
        .filter(|_| format == "16")
        .map(|p| timings(|| direct(p)));
    let mut embedding_ns = std::collections::BTreeMap::new();
    if dialect == GrammarDialect::Vue && format == "16" {
        use crate::code_rule_dsl::embed::{embedder, host::Host};
        let root = Host::new(&image.primary, grammar, None)
            .root()
            .expect("Vue root");
        for &(via, _) in dialect.embeds() {
            embedding_ns
                .entry(format!("{via:?}"))
                .or_insert_with(|| timings(|| embedder(via).build_all(root, text, &|| false)));
        }
    }
    let cache_bytes = image.z_cache().map(|c| c.bytes());
    json!({"status":"ok", "direct_ns":direct_ns, "embedding_ns":embedding_ns, "cache_bytes":cache_bytes, "nodes":doc.transducer_len(), "tape_error":doc.has_syntax_error(),
           "selected_declined":selected_declined, "sum_span_bytes":span_bytes,
           "preceding_siblings":preceding_siblings, "parse_ns":parse_ns, "restore_ns":restore_ns, "walk_ns":walk_ns})
}

fn record(
    grammar: &Arc<Grammar>,
    label: &str,
    family: &str,
    scale: usize,
    source: &str,
    format: &str,
) {
    let mut stats = formats::as_run(Format::parse(format).unwrap(), || {
        measure(grammar, source, format)
    });
    if format == "16" {
        // The reference also classifies files on which the router could not produce a tape.
        stats["reference_error"] = json!(reference_error(grammar.dialect(), source));
    }
    println!(
        "SCALING {}",
        json!({"dialect":label, "family":family, "scale":scale, "bytes":source.len(), "format":format, "stats":stats})
    );
}

#[test]
#[ignore = "measure parser and tape throughput on the build farm"]
fn editor_snapshots() {
    // Load is recorded without identifying the machine in the results.
    let load = fs::read_to_string("/proc/loadavg").unwrap_or_default();
    println!(
        "SCALING_MACHINE {}",
        json!({"arch":std::env::consts::ARCH, "os":std::env::consts::OS,
        "logical_cpus":std::thread::available_parallelism().ok().map(|n| n.get()),
        "load_1m":load.split_whitespace().next().and_then(|v|v.parse::<f64>().ok())})
    );
    let root = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR")).join("../../..");
    let seeds = fs::read_to_string(root.join("scripts/dev/parser_fuzz/seeds.jsonl")).unwrap();
    let seeds: Vec<serde_json::Value> = seeds
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    let reverse = std::env::var_os("RERAIL_SCALING_REVERSE").is_some();
    let mut dialects = PRIORITY.to_vec();
    dialects.extend(
        GrammarDialect::all()
            .iter()
            .copied()
            .filter(|d| !PRIORITY.contains(d)),
    );
    for dialect in dialects {
        let Some(label) = language::label(dialect).filter(|_| dialect.built()) else {
            continue;
        };
        let grammar = Grammar::embedded(dialect).unwrap();
        let (prefix, body, last, partial, suffix) = records(label);
        let mut sizes = [64, 8, 256, 32, 512, 16, 128];
        if reverse {
            sizes.reverse();
        }
        for n in sizes {
            let base = format!("{prefix}{}", body.repeat(n));
            let complete = format!("{base}{last}{suffix}");
            let snapshot = format!("{base}{partial}");
            // An unsaved edit in the middle leaves the rest of the ordinary document intact.
            let half = body.repeat(n / 2);
            let interior = format!("{prefix}{half}{partial}\n{half}{last}{suffix}");
            for (family, text) in [
                ("complete", &complete),
                ("editor", &snapshot),
                ("interior", &interior),
            ] {
                for format in ["16", "16z", "17", "17p", "17l", "17b"] {
                    record(&grammar, label, family, n, text, format);
                }
            }
        }
        // Time repository seeds that contain syntax errors. Keep their original lengths and contents.
        for (i, seed) in seeds
            .iter()
            .enumerate()
            .filter(|(_, s)| s["dialect"] == label)
        {
            let source = if let Some(text) = seed["text"].as_str() {
                text.to_owned()
            } else {
                fs::read_to_string(root.join(seed["file"].as_str().unwrap())).unwrap()
            };
            formats::as_run(Format::parse("16").unwrap(), || {
                let Some(Ok(image)) = TapeImage::parse(&grammar, source.as_str(), &|| false) else {
                    println!(
                        "SCALING_SEED_SKIPPED {}",
                        json!({"dialect":label,"line":i+1,"reason":"parse"})
                    );
                    return;
                };
                let Ok(doc) = TapeDoc::restore(
                    Arc::new(source.clone().into()),
                    grammar.clone(),
                    &image,
                    &|| false,
                ) else {
                    println!(
                        "SCALING_SEED_SKIPPED {}",
                        json!({"dialect":label,"line":i+1,"reason":"restore"})
                    );
                    return;
                };
                if doc.has_syntax_error() || reference_error(dialect, &source) == Some(true) {
                    record(&grammar, label, "saved_error", i + 1, &source, "16");
                }
            });
        }
    }
}

/// Read the existing, complete depth controls from the parity corpus. The span total is the
/// exact number of source bytes copied into one table of parity records.
#[test]
#[ignore = "requires the corpus written by scripts/dev/parser_fuzz/expression_cases.py"]
fn depth_controls() {
    let dir = PathBuf::from(std::env::var_os("RERAIL_EXPRESSION_CASES").expect("case directory"));
    for &d in PRIORITY {
        let label = language::label(d).unwrap();
        let grammar = Grammar::embedded(d).unwrap();
        let mut files: Vec<_> = fs::read_dir(dir.join(label))
            .unwrap()
            .map(|f| f.unwrap().path())
            .collect();
        files.sort();
        for file in files {
            let Some(depth) = file
                .file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| s.strip_prefix("nested-"))
                .and_then(|n| n.parse::<usize>().ok())
            else {
                continue;
            };
            if (8..=192).contains(&depth) {
                record(
                    &grammar,
                    label,
                    "complete_nesting",
                    depth,
                    &fs::read_to_string(file).unwrap(),
                    "16",
                );
            }
        }
    }
}
