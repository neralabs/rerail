//! UglyCL's reader (decision 0731): its tiers (`rerail_uglycl`'s `tier1.rs` and `tier2.rs`) are the Bitlex compiler's
//! output for its grammar (`uglycl/uglycl.bitlex`), never written by hand: `uglycl_rust_is_current` checks them, and
//! writes them again with `RERAIL_BLESS=1`.

/// The grammar's tiers as Rust: tier 1 from its lexer statements (`bitlex_lex_rust`), tier 2 from its tree rules in
/// one loop (`bitlex_rust::tier2_loop`), with the names of the code table's kinds and fields.
fn uglycl_rust() -> (String, String) {
    let stmts = ::bitlex::syntax::parse(include_str!("../../uglycl/uglycl.bitlex")).expect("parses");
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
        let path = format!("{}/../uglycl/src/{file}", env!("CARGO_MANIFEST_DIR"));
        if std::env::var_os("RERAIL_BLESS").is_some() {
            std::fs::write(&path, &rust).expect("writes");
        }
        assert!(std::fs::read_to_string(&path).is_ok_and(|have| have == rust), "uglycl's {file} is not the compiler's: RERAIL_BLESS=1");
    }
}
