//! Large, valid expression trees. All construction and comparison in this harness is iterative.
use super::*;
use rerail_tape_format::tape::Tape as _;
use std::time::Duration;

const FORMATS: [&str; 6] = ["16", "16z", "17", "17p", "17l", "17b"];
const OTHERS: &[&str] = &[
    "c",
    "cpp",
    "csharp",
    "go",
    "javascript",
    "typescript",
    "tsx",
    "kotlin",
    "scala",
    "swift",
    "php",
    "sql",
];

fn program(lang: &str, expr: &str) -> String {
    match lang {
        "rr" => format!("out({expr})."),
        "python" => format!("x = {expr}"),
        "json" => expr.to_owned(),
        "java" => format!("class T {{ int f() {{ return {expr}; }} }}"),
        "rust" => format!("fn f() -> i32 {{ {expr} }}"),
        "c" | "cpp" => format!("int f(void) {{ return {expr}; }}"),
        "go" => format!("package p\nvar x = {expr}\n"),
        "javascript" | "typescript" | "tsx" => format!("const x = {expr};"),
        "kotlin" => format!("val x = {expr}"),
        "scala" => format!("object T {{ val x = {expr} }}"),
        "swift" => format!("let x = {expr}"),
        "php" => format!("<?php $x = {expr};"),
        "sql" => format!("SELECT {expr};"),
        "csharp" => format!("class T {{ int F() {{ return {expr}; }} }}"),
        _ => unreachable!(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Wide(usize),
    Balanced(u32),
    Deep(usize),
    Branches(usize, usize),
    WideAndDeep(usize, usize),
}

impl Shape {
    fn build(self, lang: &str) -> (String, usize, usize, usize) {
        let json = lang == "json";
        let group = |depth: usize| {
            let (l, r) = if json { ("[", "]") } else { ("(", ")") };
            format!("{}1{}", l.repeat(depth), r.repeat(depth))
        };
        let chain = |n: usize| format!("1{}", "+1".repeat(n));
        let list = |items: String| match lang {
            "rr" => items, // The outer fact is the wide node.
            "json" => format!("[{items}]"),
            _ => format!("g({items})"),
        };
        let (expr, leaves, width, depth) = match self {
            Self::Wide(n) => (list(format!("1{}", ",1".repeat(n - 1))), n, n, 1),
            Self::Balanced(h) => {
                let mut expr = "1".to_owned();
                for _ in 0..h {
                    expr = if json {
                        format!("[{expr},{expr}]")
                    } else {
                        format!("({expr}+{expr})")
                    };
                }
                (expr, 1 << h, 2, h as usize)
            }
            Self::Deep(n) if json || lang == "rr" => (group(n), 1, 1, n),
            Self::Deep(n) => (chain(n), n + 1, 2, n),
            Self::Branches(n, h) => {
                let limb = group(h);
                (
                    list(format!("{limb}{}", format!(",{limb}").repeat(n - 1))),
                    n,
                    n,
                    h,
                )
            }
            Self::WideAndDeep(n, h) => {
                let grouped = json || lang == "rr";
                let first = if grouped { group(h) } else { chain(h) };
                (
                    list(format!("{first}{}", ",1".repeat(n - 1))),
                    n + if grouped { 0 } else { h },
                    n,
                    h,
                )
            }
        };
        (program(lang, &expr), leaves, width, depth)
    }
}

fn shapes(label: &str, priority: bool) -> Vec<Shape> {
    use Shape::*;
    if !priority {
        return vec![
            Wide(16_384),
            Wide(65_536),
            Balanced(16),
            Branches(1_024, 64),
            Branches(1, 16_384),
            Branches(32, 4_096),
        ];
    }
    let deep = match label {
        "rr" => 192,
        "json" => 32_768,
        _ => 65_536,
    };
    let mut cases = vec![
        Wide(16_384),
        Wide(65_536),
        Wide(262_144),
        Wide(1_048_576),
        Balanced(12),
        Balanced(14),
        Balanced(16),
        Balanced(18),
    ];
    if label != "rr" {
        cases.extend([Deep(1_024), Deep(4_096), Deep(16_384)]);
    }
    cases.extend([
        Deep(deep),
        Branches(256, 128),
        Branches(1_024, 128),
        Branches(4_096, 128),
        WideAndDeep(1_048_576, deep),
    ]);
    cases
}

type Record = [u32; 4];

#[derive(Default)]
struct TreeStats {
    depth: usize,
    fanout: usize,
    operands: usize,
}

// In preorder, the subtree end gives the parent without a separate parent search.
// The integer leaf offsets stay strictly increasing. Together with the expected count this
// checks each generated operand exactly once, even across huge sibling lists.
fn read(
    doc: &TapeDoc,
    text: &[u8],
    saved: &mut Vec<Record>,
    compare: bool,
) -> Result<TreeStats, String> {
    let tape = doc.tape();
    let n = tape.len();
    if n == 0 || tape.subtree_end(0) != n || (compare && saved.len() != n) {
        return Err(format!(
            "root or node count differs: {} stored, {n} read",
            saved.len()
        ));
    }
    let mut tree = TreeStats::default();
    let mut parents: Vec<(usize, usize)> = Vec::new();
    let mut previous_one = None;
    for i in 0..n {
        while parents.last().is_some_and(|p| p.0 == i) {
            parents.pop();
        }
        let end = tape.subtree_end(i);
        let start = tape.start(i);
        let stop = tape.end_with_start(i, start);
        if start > stop
            || stop > text.len() as u64
            || end <= i
            || end > parents.last().map_or(n, |p| p.0)
        {
            return Err(format!("invalid span or subtree at record {i}"));
        }
        if let Some(parent) = parents.last_mut() {
            parent.1 += 1;
            tree.fanout = tree.fanout.max(parent.1);
        }
        tree.depth = tree.depth.max(parents.len());
        let node = [tape.code(i), start as u32, stop as u32, end as u32];
        if compare {
            if saved[i] != node {
                return Err(format!("record {i} differs: {:?} vs {node:?}", saved[i]));
            }
        } else {
            saved.push(node);
        }
        if end > i + 1 {
            parents.push((end, 0));
        } else if stop == start + 1 && text[start as usize] == b'1' {
            if previous_one.is_some_and(|prior| prior >= start) {
                return Err(format!("duplicate or unordered operand at {start}"));
            }
            previous_one = Some(start);
            tree.operands += 1;
        }
    }
    Ok(tree)
}

fn measure(
    grammar: &Arc<Grammar>,
    text: &str,
    format: &str,
    saved: &mut Vec<Record>,
    compare: bool,
) -> Result<(TreeStats, serde_json::Value), String> {
    let start = Instant::now();
    let image = TapeImage::parse(grammar, text, &|| start.elapsed() > Duration::from_secs(30))
        .ok_or("parser stopped")??;
    let parse_us = start.elapsed().as_micros();
    if image.primary.format() != Format::parse(format)? {
        return Err("unexpected tape format".into());
    }
    let start = Instant::now();
    let restored = image.round_trip(grammar)?;
    let doc = TapeDoc::restore(
        Arc::new(text.to_owned().into()),
        grammar.clone(),
        &restored,
        &|| false,
    )?;
    let persist_us = start.elapsed().as_micros();
    if doc.has_syntax_error() {
        return Err("syntax error in restored tree".into());
    }
    let start = Instant::now();
    let stats = read(&doc, text.as_bytes(), saved, compare)?;
    let read_us = start.elapsed().as_micros();
    Ok((
        stats,
        json!({"parse_us":parse_us,"persist_restore_us":persist_us,"verified_walk_us":read_us}),
    ))
}

fn recipe_shape(label: &str, recipe: &[u8], tier: u32) -> Shape {
    let mut bytes = [0; 5];
    let used = recipe.len().min(bytes.len());
    bytes[..used].copy_from_slice(&recipe[..used]);
    let a = usize::from(u16::from_le_bytes([bytes[1], bytes[2]]));
    let b = usize::from(u16::from_le_bytes([bytes[3], bytes[4]]));
    let span = 256usize << tier.min(12);
    let wide = if span > 65_536 {
        a | (usize::from(bytes[0] >> 2) << 16)
    } else {
        a
    };
    let max_depth = match label {
        "rr" => 192,
        "json" => 32_768,
        "python" | "java" | "rust" => 65_536,
        _ => 16_384,
    };
    let depth = 1 + b % span.min(max_depth);
    match bytes[0] % 4 {
        0 => Shape::Wide(1 + wide % span),
        1 => Shape::Balanced(1 + (a as u32 % (8 + tier.min(10)))),
        2 => Shape::Branches(1, depth),
        _ => Shape::Branches(1 + wide % (span / depth).max(1), depth),
    }
}

#[test]
fn tree_recipe_reaches_the_campaign_limits() {
    assert_eq!(
        recipe_shape("json", &[252, 255, 255], 12),
        Shape::Wide(1_048_576)
    );
    for (lang, limit) in [("rr", 192u16), ("json", 32_768), ("go", 16_384)] {
        let [lo, hi] = (limit - 1).to_le_bytes();
        assert_eq!(
            recipe_shape(lang, &[2, 0, 0, lo, hi], 12),
            Shape::Branches(1, usize::from(limit))
        );
    }
    for lang in ["python", "java", "rust"] {
        assert_eq!(
            recipe_shape(lang, &[2, 0, 0, 255, 255], 12),
            Shape::Branches(1, 65_536)
        );
    }
}

#[test]
fn csharp_deep_parenthesized_recipe_does_not_overflow_stack() {
    // Regression from `tree-csharp` farm fuzzing (`crash-2f667704e5009c1b774f7f05c406e755f903cbc0`):
    // `csharp_lean`'s `scan_type_owed` recursed on `(` without a depth guard and overflowed the
    // stack on deeply nested parenthesized expressions (`((((...1...))))`).
    let recipe = b"\x03\x03\xff\x01\xff";
    let grammar = Grammar::embedded(GrammarDialect::CSharp).unwrap();
    let (depth, _) = check_recipe(&grammar, recipe, 4).expect("recipe should parse without stack overflow");
    assert!(depth >= 1000);
}

/// A small LLVM mutation can change an entire valid tree. The generated source
/// goes through the forward tape walk used for the large expression benchmarks.
pub(super) fn check_recipe(
    grammar: &Arc<Grammar>,
    recipe: &[u8],
    tier: u32,
) -> Result<(usize, usize), String> {
    let label = language::label(grammar.dialect()).unwrap();
    let shape = recipe_shape(label, recipe, tier);
    let (source, operands, width, depth) = shape.build(label);
    let mut records = Vec::new();
    let mut observed = (0, 0);
    for (i, name) in FORMATS.iter().enumerate() {
        let (stats, _) = formats::as_run(Format::parse(name)?, || {
            measure(grammar, &source, name, &mut records, i != 0)
        })?;
        if stats.operands != operands || stats.fanout < width || stats.depth < depth {
            return Err(format!(
                "{label} {shape:?} layout {name}: source shape differs"
            ));
        }
        observed = (stats.depth, stats.fanout);
    }
    Ok(observed)
}

#[test]
#[ignore = "large expression parser and persisted reader benchmark"]
fn large_expression_trees() {
    let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    println!(
        "LARGE_TREE_MACHINE {}",
        json!({"arch":std::env::consts::ARCH,"os":std::env::consts::OS,
            "logical_cpus":std::thread::available_parallelism().ok().map(|n| n.get()),
            "load_1m":load.split_whitespace().next().and_then(|s| s.parse::<f64>().ok())})
    );
    let filter = std::env::var("RERAIL_FUZZ_DIALECT").ok();
    let mut checked = 0;
    let mut failures = 0;
    for label in ["rr", "python", "json", "java", "rust"]
        .into_iter()
        .chain(OTHERS.iter().copied())
    {
        let priority = !OTHERS.contains(&label);
        if filter
            .as_deref()
            .is_some_and(|s| s != label && !(s == "others" && !priority))
        {
            continue;
        }
        let d = *GrammarDialect::all()
            .iter()
            .find(|&&d| language::label(d) == Some(label))
            .unwrap();
        let grammar = Grammar::embedded(d).unwrap();
        for shape in shapes(label, priority) {
            let (text, leaves, min_width, min_depth) = shape.build(label);
            let mut saved = Vec::new();
            let mut baseline = false;
            for format in FORMATS {
                let mut samples = Vec::new();
                let mut error = None;
                let mut shape_stats = None;
                for _ in 0..if format == "16" { 3 } else { 1 } {
                    let measured = formats::as_run(Format::parse(format).unwrap(), || {
                        measure(&grammar, &text, format, &mut saved, baseline)
                    });
                    match measured {
                        Ok((got, times)) => {
                            shape_stats = Some(
                                json!({"depth":got.depth,"fanout":got.fanout,"operands":got.operands,"nodes":saved.len()}),
                            );
                            samples.push(times);
                            baseline = true;
                            if got.operands != leaves
                                || got.fanout < min_width
                                || got.depth < min_depth
                            {
                                error = Some("source shape not preserved".to_string());
                                break;
                            }
                        }
                        Err(why) => {
                            error = Some(why);
                            break;
                        }
                    }
                }
                println!(
                    "LARGE_TREE {}",
                    json!({"dialect":label,"shape":format!("{shape:?}"),"format":format,"bytes":text.len(),"expected_operands":leaves,"tree":shape_stats,"samples":samples,"error":error})
                );
                checked += 1;
                if error.is_some() {
                    failures += 1;
                    if !baseline {
                        break;
                    }
                }
            }
        }
    }
    assert!(checked > 0, "unknown dialect selection");
    assert_eq!(
        failures, 0,
        "{failures} of {checked} shape/layout checks failed"
    );
}

#[test]
#[ignore = "identify the selected JSON parser on the timed shapes"]
fn large_json_selected_route() {
    let grammar = Grammar::embedded(GrammarDialect::Json).unwrap();
    let parser = tree_parser(GrammarDialect::Json).unwrap();
    for shape in [
        Shape::Wide(1_048_576),
        Shape::Deep(32_768),
        Shape::WideAndDeep(1_048_576, 32_768),
    ] {
        let (text, ..) = shape.build("json");
        let start = Instant::now();
        let image = formats::as_run(Format::parse("16").unwrap(), || {
            parser.parse(&grammar, &text.as_str().into(), &|| {
                start.elapsed() > Duration::from_secs(30)
            })
        })
        .transpose()
        .unwrap();
        println!(
            "LARGE_JSON_ROUTE {}",
            json!({"shape":format!("{shape:?}"),"accepted":image.is_some()})
        );
    }
}
