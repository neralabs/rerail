//! UglyCL's reader (decision 0731): its tiers (`rerail_uglycl`'s `tier1.rs` and `tier2.rs`) are the Bitlex compiler's
//! output for its grammar (`uglycl/uglycl.bitlex`), never written by hand: `uglycl_rust_is_current` checks them, and
//! writes them again with `RERAIL_BLESS=1`.

/// The grammar's tiers as Rust: tier 1 from its lexer statements (`bitlex_lex_rust`), tier 2 from its tree rules in
/// one loop (`bitlex_rust::tier2_loop`), with the names of the code table's kinds and fields.
fn uglycl_rust() -> (String, String) {
    uglycl_rust_of(include_str!("../../uglycl/uglycl.bitlex"))
}

/// `uglycl_rust` of a variant of the grammar's text.
fn uglycl_rust_of(grammar: &str) -> (String, String) {
    let stmts = ::bitlex::syntax::parse(grammar).expect("parses");
    let ids = rerail_cpu_stream::ladder::Ids::default();
    let kind = |n: &str| Some(ids.of(n));
    let field = |n: &str| Some(ids.of(&format!("field {n}")));
    let symbols = rerail_bitlex::bitlex_masks::Symbols { kind: &kind, field: &field, terminators: rerail_tape_format::newlines::Terminators::Newlines };
    let c = rerail_bitlex::bitlex_masks::compile_proved(&stmts, &[rerail_bitlex::bitlex_masks::FALLBACK], Some(&symbols), rerail_bitlex::bitlex_masks::Shape::Auto, Default::default(), rerail_bitlex::bitlex_masks::AsRust::Yes).expect("compiles");
    let tier1 = c.lexer_rust.expect("a tree section").unwrap_or_else(|e| panic!("tier 1 as Rust: {e}"));
    let mut tier2 = c.rust_loop.expect("a tree section").unwrap_or_else(|e| panic!("tier 2 as one loop: {e}"));
    let (kinds, fields) = ids.names();
    let table = |names: std::collections::HashMap<u16, String>| {
        let mut v: Vec<(u16, String)> = names.into_iter().collect();
        v.sort();
        v.iter().map(|(i, n)| format!("    ({i}, {n:?}),\n")).collect::<String>()
    };
    tier2.push_str(&format!("\n/// The names of `ENTRIES`' kinds, by id.\npub const KIND_NAMES: &[(u16, &str)] = &[\n{}];\n\n/// The names of `ENTRIES`' fields, by id.\npub const FIELD_NAMES: &[(u16, &str)] = &[\n{}];\n", table(kinds), table(fields)));
    (tier1, tier2)
}

#[test]
fn uglycl_rust_is_current() {
    let (tier1, tier2) = uglycl_rust();
    for (file, rust) in [("tier1.rs", tier1), ("tier2.rs", tier2)] {
        let path = format!("{}/../uglycl/src/{file}", std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
        if std::env::var_os("RERAIL_BLESS").is_some() {
            std::fs::write(&path, &rust).expect("writes");
        }
        assert!(std::fs::read_to_string(&path).is_ok_and(|have| have == rust), "uglycl's {file} is not the compiler's: RERAIL_BLESS=1");
    }
}

// --- The generated parser against the grammar (`uglycl.bitlex`'s reference evaluator).

/// A node: its kind's name, span, subtree size, and whether it is an extra (a comment).
type N = (String, usize, usize, usize, bool);

fn grammar() -> &'static [::bitlex::syntax::Stmt] {
    static G: std::sync::OnceLock<Vec<::bitlex::syntax::Stmt>> = std::sync::OnceLock::new();
    G.get_or_init(|| ::bitlex::syntax::parse(include_str!("../../uglycl/uglycl.bitlex")).expect("parses"))
}

/// The grammar's own reading of `text`: its nodes, or `None` where it refuses it (an error, or no tree).
fn reference(text: &str) -> Option<Vec<N>> {
    let out = ::bitlex::eval::Ev::run(grammar(), text.as_bytes(), &std::collections::HashMap::new()).ok()?;
    if !out.errors.is_empty() {
        return None;
    }
    let nodes = ::bitlex::tree::nodes(out.tree.as_ref()?, &out.tokens, text.len()).ok()?;
    Some(nodes.iter().map(|n| (n.kind.clone(), n.start, n.end, n.size, n.extra)).collect())
}

/// The generated parser's tape of `text`, read in place: its nodes, or `None` where it refuses it.
fn generated(text: &str) -> Option<Vec<N>> {
    use rerail_tape_format::tape::Tape as _;
    let t = rerail_uglycl::tape(text).ok()?;
    let r = t.reader(rerail_uglycl::lang()).expect("its table reads it");
    Some(
        (0..r.len())
            .map(|i| {
                let e = r.table().entry(r.code(i));
                let name = rerail_uglycl::kind_name(e.kind).unwrap_or_else(|| panic!("kind {} has no name", e.kind)).to_owned();
                (name, r.start(i) as usize, r.end(i) as usize, r.subtree_end(i) - i, e.flags & rerail_tape_format::CODE_EXTRA != 0)
            })
            .collect(),
    )
}

/// The two agree on `text`: the same nodes, or both refuse it.
fn agree(text: &str) -> Result<bool, String> {
    let (want, got) = (reference(text), generated(text));
    if want != got {
        return Err(format!("{text:?}:\n  the grammar's: {want:?}\n  the generated: {got:?}"));
    }
    Ok(want.is_some())
}

fn all_agree(files: impl IntoIterator<Item = String>) -> (usize, usize) {
    let (mut read, mut refused, mut bad) = (0, 0, Vec::new());
    for f in files {
        match agree(&f) {
            Ok(true) => read += 1,
            Ok(false) => refused += 1,
            Err(e) => bad.push(e),
        }
    }
    assert!(bad.is_empty(), "{} files where the generated parser is not the grammar's, the first:\n{}", bad.len(), bad.iter().take(5).cloned().collect::<Vec<_>>().join("\n"));
    (read, refused)
}

/// Every file of up to five bytes over the bytes the grammar tells apart (a paren of each side, a letter, a digit,
/// `#`, `:`, `;`, a newline, a space, and `[`, which no class has): the generated parser reads each as the grammar
/// does, or refuses it where the grammar does.
#[test]
fn uglycl_parser_is_the_grammar_on_every_short_file() {
    let alphabet = b"()a1#:; \n[";
    let mut files = Vec::new();
    for len in 0..=5u32 {
        for k in 0..(alphabet.len() as u32).pow(len) {
            files.push((0..len).map(|d| alphabet[(k / (alphabet.len() as u32).pow(d)) as usize % alphabet.len()] as char).collect::<String>());
        }
    }
    let (read, refused) = all_agree(files);
    assert!(read > 10_000 && refused > 10_000, "{read} read, {refused} refused");
}

/// Tokens and comments across tier 1's 64-byte blocks, nesting to depth 200, the forest's training program, and
/// what is refused: a list left open, a `)` without its `(`, a byte no class has (in code; in a comment it is
/// the comment's), a number with a letter, a keyword without its name, text after the last datum.
#[test]
fn uglycl_parser_is_the_grammar_at_block_edges_and_on_programs() {
    let mut files: Vec<String> = Vec::new();
    for k in 0..140 {
        let pad = " ".repeat(k);
        let word = "w".repeat(k % 90 + 1);
        files.push(format!("{pad}(a {word} #:kw 12)"));
        files.push(format!("(x{pad}; a comment {word}\n y)"));
        files.push(format!("({word}{pad})"));
        files.push(format!(";{pad}\n(a)"));
        files.push(format!("(a ;{pad}"));
        files.push(format!("({}{pad})", "9".repeat(k % 70 + 1)));
    }
    files.push(format!("{}{}", "(".repeat(200), ")".repeat(200)));
    files.push(format!("{}a{}", "(".repeat(200), ")".repeat(200)));
    files.push(include_str!("../../../../forest/src/mldb/plugins/jml/randomforest_train.scm").to_owned());
    for f in [
        "", " ", "\n", ";", "; only a comment", "()", "(())", "(a b c)", "(a (b (c)))", "a", "1", "#:k", "(a\tb\rc\nd)", "(#:a #:b)",
        "(- + * / < > = ! ? _ . : #)", "(quotient a 2)", "(", ")", "(()", "())", "(a))", "((a)", "[a]", "(a [b])", "(1a)", "(12 a1 1)",
        "(#: a)", "(a #b #:)", "(a) (b)", "(a) b", "(é)", "(a ; é\n)", "(a \"s\")", "(a 'b)", "(define (p n)\n  ; a comment\n  (k #:n n))",
    ] {
        files.push(f.to_owned());
    }
    let (read, refused) = all_agree(files);
    assert!(read > 500 && refused > 20, "{read} read, {refused} refused");
}

/// Without its `assume … at starts` lines, the grammar's tier 1 tells a token's row by masks of the file (`t4`, `t6`,
/// `t9`): the generator keeps the walk that makes them in every build, not under `test-hooks`, where the loop read
/// names a build without the hooks lacked (the generator's `gate_walk`).
#[test]
fn uglycl_tier1_without_its_assumptions_reads_no_gated_mask() {
    let grammar: String = include_str!("../../uglycl/uglycl.bitlex").lines().filter(|l| !l.starts_with("assume ")).map(|l| format!("{l}\n")).collect();
    let (tier1, _) = uglycl_rust_of(&grammar);
    let lines: Vec<&str> = tier1.lines().collect();
    // The names a gated `let` gives out, and the lines outside a test build's own.
    let mut gated: Vec<String> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if l.trim() == "#[cfg(feature = \"test-hooks\")]" && let Some(next) = lines.get(i + 1).and_then(|n| n.trim().strip_prefix("let ")) {
            let names = next.split('=').next().unwrap_or("").trim().trim_start_matches("mut ").trim_matches(|c| c == '(' || c == ')');
            gated.extend(names.split(',').map(|n| n.trim().to_owned()).filter(|n| !n.is_empty() && n != "_"));
        }
    }
    // The lines a build without the hooks has: not a check, not a gated `let`'s block (to its `};` at its indent).
    let mut product: Vec<&str> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i];
        if l.trim() == "#[cfg(feature = \"test-hooks\")]" {
            let indent = lines.get(i + 1).map_or(0, |n| n.len() - n.trim_start().len());
            if lines.get(i + 1).is_some_and(|n| n.trim_start().starts_with("let ") && n.trim_end().ends_with('{')) {
                i += 2;
                while i < lines.len() && !(lines[i].trim() == "};" && lines[i].len() - lines[i].trim_start().len() == indent) {
                    i += 1;
                }
            } else {
                i += 1;
            }
            i += 1;
            continue;
        }
        if !l.trim_start().starts_with("assert") {
            product.push(l);
        }
        i += 1;
    }
    for name in &gated {
        let read = format!("&{name},");
        assert!(!product.iter().any(|l| l.contains(&read)), "{name} is a test build's alone, and the loop reads it");
    }
}
