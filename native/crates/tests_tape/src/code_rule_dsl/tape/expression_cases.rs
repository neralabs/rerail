//! Fixed functional comparisons for file length, expression width, and expression nesting.
use super::*;

fn brief(detail: &str) -> String {
    let first_layout = detail.split(" | ").next().unwrap_or(detail);
    if let Some((name, diff)) = first_layout.split_once(": expected=")
        && let Some((want, got)) = diff.split_once(", actual=")
    {
        let prefix = want
            .chars()
            .zip(got.chars())
            .take_while(|(a, b)| a == b)
            .count();
        let snippet = |s: &str| {
            s.chars()
                .skip(prefix.saturating_sub(28))
                .take(100)
                .collect::<String>()
        };
        format!("{name}: expected …{}; got …{}", snippet(want), snippet(got))
    } else {
        first_layout.chars().take(300).collect()
    }
}

#[test]
#[ignore = "requires the corpus written by scripts/dev/parser_fuzz/expression_cases.py"]
fn file_size_and_expression_shape() {
    let dir = std::path::PathBuf::from(
        std::env::var_os("RERAIL_EXPRESSION_CASES").expect("case directory"),
    );
    let only = std::env::var("RERAIL_FUZZ_DIALECT").ok();
    let mut checked = 0;
    let mut differences = 0;
    for &dialect in PRIORITY.iter().chain(
        GrammarDialect::all()
            .iter()
            .filter(|d| !PRIORITY.contains(d)),
    ) {
        let Some(label) = language::label(dialect)
            .filter(|s| dialect.built() && only.as_deref().is_none_or(|f| f == *s))
        else {
            continue;
        };
        let grammar = Grammar::embedded(dialect).unwrap();
        let mut paths: Vec<_> = std::fs::read_dir(dir.join(label))
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        paths.sort();
        assert!(!paths.is_empty(), "no cases for {label}");
        for (index, path) in paths.iter().enumerate() {
            let text = std::fs::read_to_string(path).unwrap();
            let id = path
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .split('.')
                .next()
                .unwrap();
            let reference_errors = dialect.kinds().grammar().map(|_| {
                let input = language::parse_input(dialect, &text);
                let tree = StrDoc::new(&input, dialect);
                tree.tree.root_node().has_error()
            });
            let delegated = if reference_errors.is_some() {
                tree_parser(dialect).map(|p| {
                    p.parse(&grammar, &text.as_str().into(), &|| false)
                        .is_none()
                })
            } else {
                None
            };
            let syntax =
                formats::as_run(Format::parse("16").unwrap(), || -> Result<bool, String> {
                    let image = TapeImage::parse(&grammar, text.as_str(), &|| false)
                        .ok_or("no parser")??;
                    let doc = TapeDoc::restore(
                        Arc::new(text.clone().into()),
                        grammar.clone(),
                        &image,
                        &|| false,
                    )?;
                    Ok(doc
                        .root_node()
                        .dfs()
                        .any(|n| n.is_error() || n.is_missing()))
                });
            let comparison = check_case(&grammar, &text, index as u64 + 1);
            let diagnostic = comparison.as_ref().err().map(|e| brief(e));
            let mismatch = comparison.is_err() || syntax.is_err();
            let short_trees = if mismatch && text.len() <= 42 && reference_errors.is_some() {
                let input = language::parse_input(dialect, &text);
                let tree = StrDoc::new(&input, dialect);
                formats::as_run(Format::parse("16").unwrap(), || {
                    let image = TapeImage::parse(&grammar, text.as_str(), &|| false)?.ok()?;
                    let doc = TapeDoc::restore(
                        Arc::new(text.clone().into()),
                        grammar.clone(),
                        &image,
                        &|| false,
                    )
                    .ok()?;
                    let root = doc.root_node();
                    let tape_children: Vec<_> = root
                        .children()
                        .map(|n| format!("{} {:?}", n.kind(), n.range()))
                        .collect();
                    let native = tree.tree.root_node();
                    let native_children: Vec<_> = stored_children_for_test(dialect, native)
                        .into_iter()
                        .map(|(n, _)| format!("{} {:?}", n.kind(), n.byte_range()))
                        .collect();
                    Some(
                        serde_json::json!({"native_children":native_children,"tape_children":tape_children}),
                    )
                })
            } else {
                None
            };
            println!(
                "EXPR_CASE {}",
                serde_json::json!({
                    "dialect":label, "case":id, "bytes":text.len(), "fallback":delegated,
                    "reference_has_error":reference_errors, "tape_has_error":syntax.as_ref().ok(),
                    "short_trees":short_trees, "nodes":comparison.ok(), "difference":diagnostic, "parse_error":syntax.err(),
                })
            );
            checked += 1;
            differences += usize::from(mismatch);
        }
    }
    assert!(checked > 0, "no cases matched");
    assert_eq!(differences, 0, "{differences} of {checked} cases disagreed");
}

/// These arrays are valid by construction, including past serde_json::Value's default recursion limit.
#[test]
#[ignore = "compare depth handling in the JSON routes available on this CPU"]
fn json_reader_depths() {
    let grammar = Grammar::embedded(GrammarDialect::Json).unwrap();
    let routes = parser_routes();
    let mut failed_depths = Vec::new();
    for depth in [1, 64, 128, 192, 512, 768, 1023, 1024, 1025] {
        let text = format!("{}1{}", "[".repeat(depth), "]".repeat(depth));
        let mut readings = std::collections::BTreeMap::new();
        for (route, _) in &routes {
            if route.dialect == GrammarDialect::Json && route.runs {
                let answer = match route
                    .parser
                    .parse(&grammar, &text.as_str().into(), &|| false)
                {
                    Some(Ok(_)) => "accepted".to_owned(),
                    Some(Err(e)) => format!("error {e:?}"),
                    None => "delegated".to_owned(),
                };
                readings.insert(route.name, answer);
            }
        }
        let native = StrDoc::new(&text, GrammarDialect::Json);
        // Check the entire routed document against the independent tree, including after a refusal.
        let comparison = persisted_json_against_router(&grammar, &text, &native);
        let reference_has_error = native.tree.root_node().has_error();
        if comparison.is_err() || reference_has_error {
            failed_depths.push(depth);
        }
        println!(
            "JSON_DEPTH {}",
            serde_json::json!({
                "depth": depth, "implementations": readings, "bitlex_accepted": tests::bitlex_image(&text).is_some(),
                "serde_value_accepted": serde_json::from_str::<serde_json::Value>(&text).is_ok(),
                "tree_sitter_has_error": reference_has_error, "routed_difference": comparison.err(),
            })
        );
    }
    assert!(
        failed_depths.is_empty(),
        "JSON tree differences at depths {failed_depths:?}"
    );
}

fn persisted_json_against_router(
    grammar: &Arc<Grammar>,
    text: &str,
    native: &StrDoc<GrammarDialect>,
) -> Result<(), String> {
    let image = TapeImage::parse(grammar, text, &|| false).ok_or("no JSON parser")??;
    let image = image.round_trip(grammar)?;
    let doc = TapeDoc::restore(
        Arc::new(text.to_owned().into()),
        grammar.clone(),
        &image,
        &|| false,
    )?;
    tree_parity(native, text, &doc)
        .map(|_| ())
        .map_err(|s| brief(&s))
}
