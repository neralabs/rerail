// Inside `src/` beside `build_identity.rs`, so every copy of the native sources carries it; only
// `build.rs` compiles it.
//! The language registry (`languages/*.json`, format `rerail.language/v1`, described in
//! `docs/language-packs.md`): read, validated, and turned into the engine's language tables.
//! `generate` writes `language_registry.rs` to `OUT_DIR`; `code_rule_dsl::language` includes it. A
//! registry the engine cannot be built from fails the build here, naming the file and the fault.
//! The TypeScript host reads the same files through `src/engine/code-rule/code-rule-language-registry.generated.ts`, which
//! `scripts/generate/languages/registry.ts` writes and the host's tests keep current.

use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const FORMAT: &str = "rerail.language/v1";
/// The parser implementations a dialect may name: tree-sitter, Forte (Rerail's port,
/// `code_rule_dsl::blade::forte`), the rule engine's own `.rerail` parser (`logic::rr::syntax`), or a
/// Bitlex grammar compiled by the transducer, with its tree-sitter grammar's ids, and tree-sitter
/// for a file it refuses (JSON's: `transducer::packed::json_parser`).
const PARSERS: &[&str] = &["tree-sitter", "forte", "rr", "bitlex", "literal"];
/// The grammars Rerail implements itself (`native:<name>`): no tree-sitter grammar backs them.
const NATIVE_GRAMMARS: &[&str] = &[
    "forte",
    // The C preprocessor's tape (`rerail_c_pp::tape`): an UglyKL kernel's own, its expansion the guest.
    "c-pp",
    "rr",
    "percent-format",
    "brace-format",
    "eslint-directive",
    "regex",
];
/// The vendored grammars' dialects whose patterns take `$` as it stands, as ast-grep's own
/// grammars of these languages do: `$` is an identifier character there. ast-grep is built without
/// these languages, so it cannot lend their syntax. Every other vendored grammar (Python's, as
/// ast-grep's Python does), and a native one (Blade's Forte), writes a metavariable's `$` as `µ`.
const DOLLAR_PATTERN_DIALECTS: &[&str] = &["JavaScript", "Tsx", "TypeScript"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Entry {
    format: String,
    id: String,
    status: Status,
    family: String,
    dialects: Vec<Dialect>,
    #[serde(default)]
    runs_on: Option<Vec<String>>,
    /// The language whose build feature (`lang-<id>`) includes this one, when it has none of its own: a guest
    /// language only another reads (`python-format`, built with `lang-python`).
    #[serde(default)]
    built_with: Option<String>,
    capabilities: BTreeMap<String, Support>,
    suppressions: Vec<String>,
    #[serde(default)]
    embeds: Vec<Embed>,
    /// Grammars of a part of a dialect: a fragment is parsed from a start symbol (decision 0082).
    #[serde(default)]
    fragments: Vec<Fragment>,
}

/// A fragment grammar: `name`, as a rule's `sub_tape` or `parsed` names it, is `dialect` parsed from the node kind
/// `start` by the dialect's hand-written parser (decision 0466): its tape's root is one `start` node, and its tapes
/// are stored under `tapeTag`, never a dialect's. That the parser starts there is the engine's test
/// (`every_fragment_starts_where_its_parser_starts`): the parsers' start lists are theirs, not the registry's.
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Fragment {
    name: String,
    dialect: String,
    start: String,
    tape_tag: u8,
}

/// Whether `kind` is a node kind's name: lowercase letters, digits and underscores, a letter first.
fn is_kind_name(kind: &str) -> bool {
    kind.starts_with(|c: char| c.is_ascii_lowercase())
        && kind
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
enum Status {
    Supported,
    Planned,
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
enum Support {
    Supported,
    Refused,
    NotSupportedYet,
}

impl Support {
    const fn variant(self) -> &'static str {
        match self {
            Self::Supported => "Supported",
            Self::Refused => "Refused",
            Self::NotSupportedYet => "NotSupportedYet",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Dialect {
    label: String,
    #[serde(default)]
    variant: Option<String>,
    suffixes: Vec<String>,
    #[serde(default)]
    parser: Option<String>,
    #[serde(default)]
    grammar: Option<String>,
    /// The dialect's persisted tape tag. A supported dialect needs one; a planned dialect may
    /// reserve its future tag. Either way it is unique across the registry and never reused.
    #[serde(default)]
    tape_tag: Option<u8>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Embed {
    language: String,
    via: String,
    /// The embedded language's dialects the embedding gives, by label; every one where empty. A language embeds
    /// itself only through a dialect of its own other than the host's (Markdown's inline grammar, decision 0431 §4).
    #[serde(default)]
    dialects: Vec<String>,
    /// The places a host's strings hold the embedded language (decision 0470): `call-argument`'s alone.
    #[serde(default)]
    places: Vec<Place>,
    /// Built on demand only (decision 0597): a program a rule asks for at its place (`parsed(v, "vue-expression", g)`),
    /// never at a file's load, so no reader of the file's programs (`GrammarDialect::embeds`) sees one.
    /// `GrammarDialect::demand_embeds` lists them.
    #[serde(default)]
    demand: bool,
}

/// A call's positional argument that holds code (decision 0470): the callee's qualified name, dot-separated, as the
/// file's scope table resolves it, and the argument's index from 0.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Place {
    callee: String,
    argument: u32,
}

/// The `via` whose embeds list places (decision 0470).
const CALL_ARGUMENT: &str = "call-argument";

/// A supported dialect's grammar: one `build.rs` generates from a vendored `grammar.json`, one
/// Rerail implements itself (no tree-sitter grammar), or one of ast-grep's.
enum Grammar<'a> {
    Vendored(&'a str),
    Native(&'a str),
    AstGrep(&'a str),
}

/// A registry directory's entries, each with the name it is reported by (`label/<file>`) and
/// its bytes, in file-name order. Every entry is validated on its own.
fn read_directory(
    directory: &Path,
    label: &str,
    vendored: &[&str],
) -> Vec<(String, Entry, Vec<u8>)> {
    let mut files = std::fs::read_dir(directory)
        .unwrap_or_else(|error| panic!("{} is unreadable: {error}", directory.display()))
        .map(|entry| entry.expect("registry entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect::<Vec<PathBuf>>();
    files.sort();
    let mut read = Vec::new();
    for path in &files {
        let name = format!(
            "{label}/{}",
            path.file_name().expect("file name").to_string_lossy()
        );
        let bytes = std::fs::read(path).unwrap_or_else(|error| panic!("{name}: {error}"));
        let entry: Entry = serde_json::from_slice(&bytes)
            .unwrap_or_else(|error| panic!("{name} is not a language registry entry: {error}"));
        let stem = path.file_stem().expect("file stem").to_string_lossy();
        validate_entry(&name, &stem, &entry, vendored);
        read.push((name, entry, bytes));
    }
    read
}

/// The vendored tree-sitter grammars (`native/grammars/`): the engine's build script compiles them (its `GRAMMARS`
/// lists the same names, and checks it), and every registry is generated against them.
pub const VENDORED: &[&str] = &[
    "vue",
    "python",
    "sql",
    "typescript",
    "tsx",
    "javascript",
    "markdown",
    "markdown-inline",
];

/// The registry's supported languages this build leaves out: each language `<id>` is built only with its feature
/// `lang-<id>` (`CARGO_FEATURE_LANG_<ID>` in the build script running this). `languages` is `languages/`.
pub(crate) fn omitted_languages(languages: &Path) -> Vec<String> {
    let mut omitted = Vec::new();
    for entry in std::fs::read_dir(languages).expect("languages/ is readable") {
        let path = entry.expect("languages/ entry").path();
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }
        let value: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).expect("registry file"))
                .expect("registry JSON");
        let (Some(id), Some("supported")) = (value["id"].as_str(), value["status"].as_str()) else {
            continue;
        };
        // a guest language is built with the language it names (`builtWith`), never alone
        let built = value["builtWith"].as_str().unwrap_or(id);
        let feature = format!(
            "CARGO_FEATURE_LANG_{}",
            built.to_ascii_uppercase().replace('-', "_")
        );
        if std::env::var_os(&feature).is_none() {
            omitted.push(id.to_owned());
        }
    }
    omitted.sort();
    omitted
}

/// The registry generated into `out` for the build script running this, `native` being the `native/` directory
/// (the engine's, and `rerail-lang`'s, which compiles `code_rule_dsl::language`). Returns each registry file and its
/// bytes, as [`generate`].
pub(crate) fn generate_registry(
    native: &Path,
    omitted: &[String],
    out: &Path,
) -> Vec<(String, Vec<u8>)> {
    let root = native.parent().expect("repository root");
    let directory = root.join("languages");
    let test_directory = native.join("test-languages");
    println!("cargo:rerun-if-changed={}", directory.display());
    println!("cargo:rerun-if-changed={}", test_directory.display());
    generate(
        &directory,
        test_directory.is_dir().then_some(test_directory.as_path()),
        VENDORED,
        omitted,
        out,
    )
}

/// Reads and validates every registry file in `directory`, writes `language_registry.rs` to
/// `out`, and returns each file read with its bytes (they are part of the engine's identity).
///
/// `test_directory` holds the languages only tests see (`native/test-languages/`): planned entries,
/// checked by the same rules and against the registry for repeated ids, labels, suffixes and
/// tape tags. They reach the generated code only as `#[cfg(test)]` items (the planned list, and
/// `TEST_PLANNED_LANGUAGES`), and are not among the files returned, so they never change the
/// engine's identity.
pub(crate) fn generate(
    directory: &Path,
    test_directory: Option<&Path>,
    vendored: &[&str],
    omitted: &[String],
    out: &Path,
) -> Vec<(String, Vec<u8>)> {
    let mut read = Vec::new();
    let mut entries = Vec::new();
    for (name, entry, bytes) in read_directory(directory, "languages", vendored) {
        read.push((name.clone(), bytes));
        entries.push((name, entry));
    }
    validate_registry(&entries);
    if let Some(test_directory) = test_directory {
        for (name, entry, _) in read_directory(test_directory, "native/test-languages", vendored) {
            assert!(
                entry.status == Status::Planned,
                "{name}: a test-only language is planned: it must not need an engine variant"
            );
            entries.push((name, entry));
        }
    }
    validate_registry(&entries);
    let mut test_only = entries
        .split_off(read.len())
        .into_iter()
        .map(|(_, entry)| entry.id)
        .collect::<Vec<_>>();
    test_only.sort();
    entries.sort_by_key(|(_, entry)| order(entry));
    let entries = entries
        .into_iter()
        .map(|(_, entry)| entry)
        .collect::<Vec<_>>();
    let registry = render_built(&entries, &test_only, omitted);
    // `with_adapter!` in a file of its own, for the crates that dispatch by family (the test kit, `adapter/kit.rs`);
    // the registry's crate does not, so its registry leaves the macro out.
    let start = registry
        .find("/// Evaluates `$body` with `$a` the adapter")
        .expect("with_adapter");
    let use_line = "\npub(crate) use with_adapter;\n";
    let end = registry.find(use_line).expect("with_adapter's use");
    std::fs::write(out.join("with_adapter.rs"), &registry[start..end])
        .expect("generated with_adapter is writable");
    let rest = format!(
        "{}{}",
        &registry[..start],
        &registry[end + use_line.len()..]
    );
    std::fs::write(out.join("language_registry.rs"), rest)
        .expect("generated language registry is writable");
    read
}

/// Supported languages in the order they were added (their first dialect's tape tag), then
/// planned ones by id: the order hosts list languages in.
fn order(entry: &Entry) -> (u8, u16, String) {
    match entry.status {
        Status::Supported => (
            0,
            u16::from(entry.dialects[0].tape_tag.expect("validated")),
            entry.id.clone(),
        ),
        Status::Planned => (1, 0, entry.id.clone()),
    }
}

fn is_name(text: &str) -> bool {
    let mut characters = text.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_lowercase())
        && characters.all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        })
}

fn is_variant(text: &str) -> bool {
    let mut characters = text.chars();
    characters
        .next()
        .is_some_and(|first| first.is_ascii_uppercase())
        && characters.all(|character| character.is_ascii_alphanumeric())
}

fn parse_grammar(grammar: &str) -> Option<Grammar<'_>> {
    if let Some(name) = grammar.strip_prefix("vendored:") {
        return is_name(name).then_some(Grammar::Vendored(name));
    }
    if let Some(name) = grammar.strip_prefix("native:") {
        return is_name(name).then_some(Grammar::Native(name));
    }
    grammar
        .strip_prefix("ast-grep:")
        .filter(|variant| is_variant(variant))
        .map(Grammar::AstGrep)
}

fn check_grammar(name: &str, label: &str, grammar: &str, vendored: &[&str]) {
    match parse_grammar(grammar) {
        Some(Grammar::Vendored(vendored_name)) => assert!(
            vendored.contains(&vendored_name),
            "{name}: dialect {label} names vendored grammar `{vendored_name}`, which build.rs does not build (GRAMMARS)"
        ),
        Some(Grammar::Native(native)) => assert!(
            NATIVE_GRAMMARS.contains(&native),
            "{name}: dialect {label} names native grammar `{native}`, which is not one of {NATIVE_GRAMMARS:?}"
        ),
        Some(Grammar::AstGrep(_)) => {}
        None => panic!(
            "{name}: dialect {label} grammar `{grammar}` is neither vendored:<name>, native:<name> nor ast-grep:<Language>"
        ),
    }
}

fn validate_entry(name: &str, stem: &str, entry: &Entry, vendored: &[&str]) {
    assert!(
        entry.format == FORMAT,
        "{name}: format is `{}`, expected `{FORMAT}`",
        entry.format
    );
    assert!(
        is_name(&entry.id),
        "{name}: id `{}` is not lowercase letters, digits and dashes",
        entry.id
    );
    assert!(
        entry.id == stem,
        "{name}: id `{}` must equal the file name",
        entry.id
    );
    assert!(
        is_name(&entry.family),
        "{name}: family `{}` is not lowercase letters, digits and dashes",
        entry.family
    );
    assert!(
        !entry.dialects.is_empty(),
        "{name}: a language has at least one dialect"
    );
    // A dialect with no suffix is read only as a guest grammar (decision 0238): its language has another.
    assert!(
        entry
            .dialects
            .iter()
            .any(|dialect| !dialect.suffixes.is_empty()),
        "{name}: no dialect lists a file suffix"
    );
    let supported = entry.status == Status::Supported;
    for dialect in &entry.dialects {
        let label = &dialect.label;
        assert!(
            is_name(label),
            "{name}: dialect label `{label}` is not lowercase letters, digits and dashes"
        );
        for suffix in &dialect.suffixes {
            assert!(
                suffix.len() > 1
                    && suffix.starts_with('.')
                    && !suffix.contains('/')
                    && *suffix == suffix.to_ascii_lowercase(),
                "{name}: dialect {label} suffix `{suffix}` must be a lowercase `.suffix`"
            );
        }
        if let Some(parser) = &dialect.parser {
            assert!(
                PARSERS.contains(&parser.as_str()),
                "{name}: dialect {label} parser `{parser}` is not one of {PARSERS:?}"
            );
        }
        if let Some(text) = &dialect.grammar {
            check_grammar(name, label, text, vendored);
        }
        if let Some(variant) = &dialect.variant {
            assert!(
                is_variant(variant),
                "{name}: dialect {label} variant `{variant}` is not a Rust type name"
            );
        }
        assert!(
            dialect.tape_tag != Some(0),
            "{name}: dialect {label} tape tag 0 is reserved"
        );
        if supported {
            assert!(
                dialect.variant.is_some(),
                "{name}: supported dialect {label} names no engine variant"
            );
            assert!(
                dialect.parser.is_some(),
                "{name}: supported dialect {label} names no parser"
            );
            assert!(
                dialect.grammar.is_some(),
                "{name}: supported dialect {label} has no grammar; a supported language needs one for every dialect"
            );
            assert!(
                dialect.tape_tag.is_some(),
                "{name}: supported dialect {label} has no tape tag"
            );
        }
    }
    if !supported {
        assert!(
            entry.runs_on.is_none(),
            "{name}: a planned language runs on no dialect yet"
        );
        assert!(
            entry
                .capabilities
                .values()
                .all(|support| *support != Support::Supported),
            "{name}: a planned language supports no capability yet"
        );
    }
    for suppression in &entry.suppressions {
        assert!(
            is_name(suppression),
            "{name}: suppression `{suppression}` is not lowercase letters, digits and dashes"
        );
    }
    let suppressions = entry.suppressions.iter().collect::<BTreeSet<_>>();
    assert!(
        suppressions.len() == entry.suppressions.len(),
        "{name}: suppressions repeat"
    );
    for fragment in &entry.fragments {
        assert!(
            is_name(&fragment.name),
            "{name}: fragment `{}` is not lowercase letters, digits and dashes",
            fragment.name
        );
        assert!(
            entry.dialects.iter().any(|d| d.label == fragment.dialect),
            "{name}: fragment {} names dialect {}, which is not one of the entry's",
            fragment.name,
            fragment.dialect
        );
        assert!(
            is_kind_name(&fragment.start),
            "{name}: fragment {} starts at `{}`, which is not a node kind's name",
            fragment.name,
            fragment.start
        );
    }
    for embed in &entry.embeds {
        assert!(
            is_name(&embed.via),
            "{name}: embeds {} via `{}` is not lowercase letters, digits and dashes",
            embed.language,
            embed.via
        );
        assert!(
            embed.language != entry.id || !embed.dialects.is_empty(),
            "{name}: a language embeds itself only through dialects it names"
        );
        assert!(
            (embed.via == CALL_ARGUMENT) == !embed.places.is_empty(),
            "{name}: embeds {} via `{}`: places belong to `{CALL_ARGUMENT}`, which has at least one",
            embed.language,
            embed.via
        );
        assert!(
            !embed.demand || embed.places.is_empty(),
            "{name}: embeds {} via `{}`: a program built on demand has no places",
            embed.language,
            embed.via
        );
        for place in &embed.places {
            let dotted = place.callee.split('.').all(|part| {
                let mut chars = part.chars();
                chars
                    .next()
                    .is_some_and(|c| c == '_' || c.is_ascii_alphabetic())
                    && chars.all(|c| c == '_' || c.is_ascii_alphanumeric())
            });
            assert!(
                dotted,
                "{name}: place `{}` is not a dotted name of identifiers",
                place.callee
            );
        }
    }
}

fn validate_registry(entries: &[(String, Entry)]) {
    assert!(!entries.is_empty(), "languages/ holds no language");
    let ids = entries
        .iter()
        .map(|(_, entry)| entry.id.as_str())
        .collect::<BTreeSet<_>>();
    let capabilities = entries[0].1.capabilities.keys().collect::<Vec<_>>();
    let mut labels = BTreeMap::new();
    let mut suffixes = BTreeMap::new();
    let mut tags = BTreeMap::new();
    let mut owners = BTreeMap::new();
    for (name, entry) in entries {
        if let Some(other) = owners.insert(entry.id.as_str(), name) {
            panic!("{name}: id {} is also {other}'s", entry.id);
        }
        if let Some(with) = &entry.built_with {
            assert!(
                ids.contains(with.as_str()) && with != &entry.id,
                "{name}: builtWith names no other language: {with}"
            );
        }
        assert!(
            entry.capabilities.keys().collect::<Vec<_>>() == capabilities,
            "{name}: capabilities must name the same capabilities as {}",
            entries[0].0
        );
        for dialect in &entry.dialects {
            if let Some(other) = labels.insert(dialect.label.as_str(), (name, entry)) {
                panic!(
                    "{name}: dialect label {} is also {}'s",
                    dialect.label, other.0
                );
            }
            for suffix in &dialect.suffixes {
                if let Some(other) = suffixes.insert(suffix.as_str(), name) {
                    panic!("{name}: suffix {suffix} is also {other}'s");
                }
            }
            if let Some(tag) = dialect.tape_tag
                && let Some(other) = tags.insert(tag, name)
            {
                panic!("{name}: tape tag {tag} is also {other}'s; a tape tag is never reused");
            }
        }
    }
    // A fragment's name is a grammar name beside the dialects' labels: unique among both. Its tape tag is one too.
    let mut grammars: BTreeMap<&str, &str> = labels
        .iter()
        .map(|(label, (name, _))| (*label, name.as_str()))
        .collect();
    for (name, entry) in entries {
        for fragment in &entry.fragments {
            if let Some(other) = grammars.insert(fragment.name.as_str(), name.as_str()) {
                panic!(
                    "{name}: fragment {} is also {other}'s dialect label or fragment",
                    fragment.name
                );
            }
            if let Some(other) = tags.insert(fragment.tape_tag, name) {
                panic!(
                    "{name}: tape tag {} is also {other}'s; a tape tag is never reused",
                    fragment.tape_tag
                );
            }
        }
        for embed in &entry.embeds {
            assert!(
                ids.contains(embed.language.as_str()),
                "{name}: embeds unknown language {}",
                embed.language
            );
            let (_, embedded) = entries
                .iter()
                .find(|(_, e)| e.id == embed.language)
                .expect("validated embedded language");
            for label in &embed.dialects {
                assert!(
                    embedded.dialects.iter().any(|d| &d.label == label),
                    "{name}: embeds {}'s dialect {label}, which it has not",
                    embed.language
                );
            }
        }
    }
    for (name, entry) in entries
        .iter()
        .filter(|(_, entry)| entry.status == Status::Supported)
    {
        for embed in &entry.embeds {
            let (_, embedded) = entries
                .iter()
                .find(|(_, candidate)| candidate.id == embed.language)
                .expect("validated embedded language");
            assert!(
                embedded.status == Status::Supported,
                "{name}: embeds planned language {}; a supported language embeds only supported ones",
                embed.language
            );
        }
    }
    for (name, entry) in entries
        .iter()
        .filter(|(_, entry)| entry.status == Status::Supported)
    {
        let own = entry
            .dialects
            .iter()
            .map(|dialect| dialect.label.as_str())
            .collect::<Vec<_>>();
        if let Some(runs_on) = &entry.runs_on {
            assert!(
                runs_on.first().map(String::as_str) == Some(own[0]),
                "{name}: runsOn starts with the language's first dialect, {}",
                own[0]
            );
            let unique = runs_on.iter().collect::<BTreeSet<_>>();
            assert!(
                unique.len() == runs_on.len(),
                "{name}: runsOn repeats a dialect"
            );
            for label in &own {
                assert!(
                    runs_on.iter().any(|run| run == label),
                    "{name}: runsOn omits its own dialect {label}"
                );
            }
            for label in runs_on {
                let (_, owner) = labels
                    .get(label.as_str())
                    .unwrap_or_else(|| panic!("{name}: runsOn names unknown dialect {label}"));
                assert!(
                    owner.status == Status::Supported && owner.family == entry.family,
                    "{name}: runsOn dialect {label} is not a supported dialect of family {}",
                    entry.family
                );
            }
        }
        for (other_name, other) in entries {
            if other.status == Status::Supported && other.family == entry.family {
                assert!(
                    other.suppressions == entry.suppressions,
                    "{name} and {other_name} share family {} but not its suppressions",
                    entry.family
                );
            }
        }
    }
}

/// `scope` → `Scope`, `formatArgs` → `FormatArgs`, `tree-sitter` → `TreeSitter`.
fn pascal(name: &str) -> String {
    name.split('-')
        .map(|part| {
            let mut characters = part.chars();
            characters
                .next()
                .map(|first| first.to_ascii_uppercase().to_string() + characters.as_str())
                .unwrap_or_default()
        })
        .collect()
}

#[cfg(test)]
fn render(entries: &[Entry], test_planned: &[String]) -> String {
    render_built(entries, test_planned, &[])
}

/// The registry's code with the supported languages in `omitted` left out of this build (their `lang-<id>` feature
/// off): their dialects keep their variants and tables, but have no grammar, report `built()` false, and no
/// language embeds them.
fn render_built(entries: &[Entry], test_planned: &[String], omitted: &[String]) -> String {
    let supported = entries
        .iter()
        .filter(|entry| entry.status == Status::Supported)
        .collect::<Vec<_>>();
    let variant = |label: &str| -> String {
        let dialect = supported
            .iter()
            .flat_map(|entry| &entry.dialects)
            .find(|dialect| dialect.label == label)
            .expect("validated dialect");
        format!(
            "GrammarDialect::{}",
            dialect.variant.as_deref().expect("validated")
        )
    };
    let mut out = String::from(
        "// Generated by build.rs (src/build_languages.rs) from languages/*.json; do not edit.\n\n",
    );

    out.push_str("/// Declares `GrammarDialect` with the registry's supported dialects (each its entry's\n/// `variant`) followed by `language.rs`'s test-only grammars (`$test`, each with the ast-grep\n/// language that lends it pattern syntax), its `ALL`, and `pattern_syntax`.\n");
    out.push_str("macro_rules! grammar_dialect {\n");
    out.push_str("    ($($test:ident => $support:path),* $(,)?) => {\n");
    out.push_str("        /// Rerail's grammar dialect. `ast_grep_language::SupportLang` is closed, while vendored\n        /// grammars (Blade's, the patched Python and TypeScript) are part of Rerail's source surface.\n");
    out.push_str("        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]\n        pub enum GrammarDialect {\n");
    for dialect in supported.iter().flat_map(|entry| &entry.dialects) {
        let _ = writeln!(
            out,
            "            {},",
            dialect.variant.as_deref().expect("validated")
        );
    }
    out.push_str(
        "            $(#[cfg(any(test, feature = \"test-hooks\"))] $test,)*\n        }\n\n        impl GrammarDialect {\n",
    );
    out.push_str("            /// Every dialect, test-only grammars included.\n            const ALL: &'static [Self] = &[\n");
    for dialect in supported.iter().flat_map(|entry| &entry.dialects) {
        let _ = writeln!(
            out,
            "                Self::{},",
            dialect.variant.as_deref().expect("validated")
        );
    }
    out.push_str("                $(#[cfg(any(test, feature = \"test-hooks\"))] Self::$test,)*\n            ];\n\n");
    out.push_str("            /// How the dialect's patterns write a metavariable.\n            const fn pattern_syntax(self) -> PatternSyntax {\n                match self {\n");
    for (entry, dialect) in supported
        .iter()
        .flat_map(|entry| entry.dialects.iter().map(move |dialect| (entry, dialect)))
    {
        let name = dialect.variant.as_deref().expect("validated");
        let syntax = match parse_grammar(dialect.grammar.as_deref().expect("validated")) {
            // ast-grep-language names a language's `SupportLang` variant only with its parser's
            // feature, which a language left out of this build (`lang-<id>` off) does not turn on;
            // its dialect parses nothing here, so no pattern of it is read.
            Some(Grammar::AstGrep(_)) if omitted.contains(&entry.id) => {
                "PatternSyntax::Micro".to_owned()
            }
            Some(Grammar::AstGrep(language)) => {
                format!("PatternSyntax::AstGrep(SupportLang::{language})")
            }
            Some(Grammar::Vendored(_)) if DOLLAR_PATTERN_DIALECTS.contains(&name) => {
                "PatternSyntax::Dollar".to_owned()
            }
            Some(Grammar::Vendored(_) | Grammar::Native(_)) => "PatternSyntax::Micro".to_owned(),
            None => unreachable!("validated grammar"),
        };
        let _ = writeln!(out, "                    Self::{name} => {syntax},");
    }
    out.push_str("                    $(#[cfg(any(test, feature = \"test-hooks\"))] Self::$test => PatternSyntax::AstGrep($support),)*\n                }\n            }\n        }\n    };\n}\n\n");
    let vias = supported
        .iter()
        .flat_map(|entry| &entry.embeds)
        .map(|embed| embed.via.as_str())
        .collect::<Vec<_>>();
    let mut unique_vias = Vec::new();
    for via in vias {
        if !unique_vias.contains(&via) {
            unique_vias.push(via);
        }
    }
    out.push_str("/// How a supported language embeds another (the registry's `embeds` `via`): each names the\n/// embedder that builds the embedded program from a file's tree (`embed`).\n");
    out.push_str("#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]\n");
    out.push_str("pub enum Via {\n");
    for via in &unique_vias {
        let _ = writeln!(out, "    {},", pascal(via));
    }
    out.push_str("    /// Tests' own embedding (`embed::TestScript`), of the test-only grammars `test_embeds` names.\n    #[cfg(any(test, feature = \"test-hooks\"))]\n    TestScript,\n");
    out.push_str("}\n\nimpl Via {\n");
    out.push_str("    /// The registry's name of the embedding (`ast.embedded` names it).\n    pub const fn id(self) -> &'static str {\n        match self {\n");
    for via in &unique_vias {
        let _ = writeln!(out, "            Self::{} => {via:?},", pascal(via));
    }
    out.push_str("            #[cfg(any(test, feature = \"test-hooks\"))]\n            Self::TestScript => \"test-script\",\n        }\n    }\n}\n\nimpl GrammarDialect {\n");
    for (name, doc, places, demand) in [
        (
            "embeds",
            "    /// The dialects a file of this dialect embeds programs of, each with the `Via` that builds\n    /// them: every dialect of each language its registry entry `embeds`, in registry order, but those built on\n    /// demand ([`Self::demand_embeds`]).\n",
            None,
            false,
        ),
        (
            "program_embeds",
            "    /// [`Self::embeds`] less those at places (decision 0470): the embeddings whose program is the file's own (a Blade\n    /// view's, a Vue component's), which its semantics read, where a string's code at a place never is.\n",
            Some(false),
            false,
        ),
        (
            "demand_embeds",
            "    /// The embeddings built on demand only (the registry's `demand`, decision 0597): a program a rule asks for at\n    /// its place, never made at a file's load (a Vue template's code, each piece a program of its own).\n",
            None,
            true,
        ),
    ] {
        out.push_str(doc);
        let _ = writeln!(
            out,
            "    pub const fn {name}(self) -> &'static [(Via, GrammarDialect)] {{\n        match self {{"
        );
        for entry in &supported {
            for dialect in &entry.dialects {
                let host = dialect.variant.as_deref().expect("validated");
                let embeds = entry
                    .embeds
                    .iter()
                    .filter(|embed| !omitted.contains(&embed.language))
                    .filter(|embed| places.is_none_or(|placed| embed.places.is_empty() != placed))
                    .filter(|embed| embed.demand == demand)
                    .flat_map(|embed| {
                        entries
                            .iter()
                            .find(|candidate| candidate.id == embed.language)
                            .expect("validated embedded language")
                            .dialects
                            .iter()
                            .filter(move |embedded| {
                                (embed.dialects.is_empty()
                                    || embed.dialects.contains(&embedded.label))
                                    && embedded.label != dialect.label
                            })
                            .map(move |dialect| {
                                format!(
                                    "(Via::{}, GrammarDialect::{})",
                                    pascal(&embed.via),
                                    dialect.variant.as_deref().expect("validated")
                                )
                            })
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                let _ = writeln!(out, "            Self::{host} => &[{embeds}],");
            }
        }
        out.push_str(if demand {
            "            #[cfg(any(test, feature = \"test-hooks\"))]\n            _ => &[],\n        }\n    }\n"
        } else {
            "            #[cfg(any(test, feature = \"test-hooks\"))]\n            _ => test_embeds(self),\n        }\n    }\n"
        });
    }
    out.push_str("\n    /// The places a file of this dialect holds embedded code (decision 0470), each with its embedding's `Via` and the\n    /// embedded dialect: a callee's qualified name and the positional argument's index.\n");
    out.push_str("    pub const fn embed_places(self) -> &'static [(Via, GrammarDialect, &'static str, u32)] {\n        match self {\n");
    for entry in &supported {
        for dialect in &entry.dialects {
            let host = dialect.variant.as_deref().expect("validated");
            let places = entry
                .embeds
                .iter()
                .filter(|embed| !omitted.contains(&embed.language))
                .flat_map(|embed| {
                    let embedded = entries
                        .iter()
                        .find(|candidate| candidate.id == embed.language)
                        .expect("validated embedded language")
                        .dialects
                        .iter()
                        .filter(|embedded| {
                            (embed.dialects.is_empty() || embed.dialects.contains(&embedded.label))
                                && embedded.label != dialect.label
                        })
                        .map(|embedded| embedded.variant.as_deref().expect("validated"))
                        .collect::<Vec<_>>();
                    embed.places.iter().flat_map(move |place| {
                        embedded.clone().into_iter().map(move |to| {
                            format!(
                                "(Via::{}, GrammarDialect::{to}, {:?}, {})",
                                pascal(&embed.via),
                                place.callee,
                                place.argument
                            )
                        })
                    })
                })
                .collect::<Vec<_>>()
                .join(", ");
            let _ = writeln!(out, "            Self::{host} => &[{places}],");
        }
    }
    out.push_str("            #[cfg(any(test, feature = \"test-hooks\"))]\n            _ => &[],\n        }\n    }\n}\n\n");

    let mut source_suffixes = Vec::new();
    out.push_str("const DIALECTS: &[Dialect] = &[\n");
    for entry in &supported {
        let built = !omitted.contains(&entry.id);
        for dialect in &entry.dialects {
            for suffix in &dialect.suffixes {
                source_suffixes.push((&dialect.label, suffix, source_suffixes.len(), built));
            }
            let _ = writeln!(
                out,
                "    Dialect {{ lang: {}, label: {:?}, suffixes: &{:?}, tape_tag: {} }},",
                variant(&dialect.label),
                dialect.label,
                dialect.suffixes,
                dialect.tape_tag.expect("validated"),
            );
        }
    }
    out.push_str("];\n\n");
    use sha2::{Digest, Sha256};
    let registry_bytes = serde_json::to_vec(&source_suffixes).expect("ordered source suffixes");
    let digest = Sha256::digest(registry_bytes);
    let version: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    writeln!(
        out,
        "pub const SOURCE_GRAMMAR_REGISTRY: &str = {version:?};"
    )
    .unwrap();

    out.push_str("/// The registry's fragment grammars (decisions 0082, 0466): name, dialect, start kind, tape tag.\n");
    out.push_str("const FRAGMENTS: &[(&str, GrammarDialect, &str, u8)] = &[\n");
    for entry in &supported {
        for fragment in &entry.fragments {
            let _ = writeln!(
                out,
                "    ({:?}, {}, {:?}, {}),",
                fragment.name,
                variant(&fragment.dialect),
                fragment.start,
                fragment.tape_tag
            );
        }
    }
    out.push_str("];\n\n");

    out.push_str("/// A supported dialect's tree-sitter grammar, as the registry names it; `None` for one Rerail\n/// parses itself and for a test-only grammar.\n");
    out.push_str("fn registry_grammar(lang: GrammarDialect) -> Option<TSLanguage> {\n");
    out.push_str("    unsafe extern \"C\" {\n");
    let mut declared = BTreeSet::new();
    let mut arms = String::new();
    let mut built = String::new();
    for (entry, dialect) in supported
        .iter()
        .flat_map(|entry| entry.dialects.iter().map(move |dialect| (entry, dialect)))
    {
        let text = dialect.grammar.as_deref().expect("validated");
        let in_build = !omitted.contains(&entry.id);
        let _ = writeln!(
            built,
            "            {} => {in_build},",
            variant(&dialect.label)
        );
        let language = match parse_grammar(text).expect("validated grammar") {
            _ if !in_build => "None".to_owned(),
            Grammar::Vendored(name) => {
                let symbol = format!("tree_sitter_{}", name.replace('-', "_"));
                if declared.insert(symbol.clone()) {
                    let _ = writeln!(out, "        fn {symbol}() -> *const ();");
                }
                format!(
                    "Some(unsafe {{ tree_sitter_language::LanguageFn::from_raw({symbol}) }}.into())"
                )
            }
            Grammar::Native(_) => "None".to_owned(),
            Grammar::AstGrep(language) => {
                format!("Some(SupportLang::{language}.get_ts_language())")
            }
        };
        let _ = writeln!(arms, "        {} => {language},", variant(&dialect.label));
    }
    out.push_str("    }\n    match lang {\n");
    out.push_str(&arms);
    out.push_str(
        "        #[cfg(any(test, feature = \"test-hooks\"))]\n        _ => None,\n    }\n}\n\n",
    );
    out.push_str("impl GrammarDialect {\n    /// Whether this build parses the dialect: its language's `lang-<id>` feature is on. Files of a dialect\n    /// not built are routed to none, as a planned language's are.\n    pub const fn built(self) -> bool {\n        match self {\n");
    out.push_str(&built);
    // A test-only dialect is ast-grep's grammar (`pattern_syntax`), always linked: built in every test build.
    out.push_str("            #[cfg(any(test, feature = \"test-hooks\"))]\n            _ => true,\n        }\n    }\n}\n\n");

    out.push_str(
        "/// A code-rule language the registry marks supported: the `language` of a query, a define\n/// or a transform.\n",
    );
    out.push_str(
        "#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]\npub enum CodeRuleLanguage {\n",
    );
    for entry in &supported {
        let _ = writeln!(out, "    {},", pascal(&entry.id));
    }
    out.push_str("}\n\nimpl CodeRuleLanguage {\n");
    let _ = writeln!(out, "    pub const ALL: [Self; {}] = [", supported.len());
    for entry in &supported {
        let _ = writeln!(out, "        Self::{},", pascal(&entry.id));
    }
    out.push_str("    ];\n\n    pub const fn name(self) -> &'static str {\n        match self {\n");
    for entry in &supported {
        let _ = writeln!(
            out,
            "            Self::{} => {:?},",
            pascal(&entry.id),
            entry.id
        );
    }
    out.push_str("        }\n    }\n\n");
    out.push_str("    /// The dialects its rules run on, the first being the one its own text (transform templates,\n    /// define clauses) is read in.\n");
    out.push_str(
        "    pub const fn dialects(self) -> &'static [GrammarDialect] {\n        match self {\n",
    );
    for entry in &supported {
        let own = entry
            .dialects
            .iter()
            .map(|dialect| dialect.label.clone())
            .collect::<Vec<_>>();
        let runs_on = entry.runs_on.clone().unwrap_or(own);
        let list = runs_on
            .iter()
            .map(|label| variant(label))
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(out, "            Self::{} => &[{list}],", pascal(&entry.id));
    }
    out.push_str(
        "        }\n    }\n\n    pub const fn family(self) -> Family {\n        match self {\n",
    );
    for entry in &supported {
        let _ = writeln!(
            out,
            "            Self::{} => Family::{},",
            pascal(&entry.id),
            pascal(&entry.family)
        );
    }
    out.push_str("        }\n    }\n\n");
    out.push_str(
        "    /// Whether the language reads `semantic`: what its registry entry declares.\n",
    );
    out.push_str("    pub const fn capability(self, semantic: Semantic) -> Support {\n        match (self, semantic) {\n");
    for entry in &supported {
        for (capability, support) in &entry.capabilities {
            let _ = writeln!(
                out,
                "            (Self::{}, Semantic::{}) => Support::{},",
                pascal(&entry.id),
                pascal(capability),
                support.variant()
            );
        }
    }
    out.push_str("        }\n    }\n}\n\n");

    out.push_str("/// Languages the registry plans: a rule may name one, and is refused as not supported yet.\n");
    let planned = entries
        .iter()
        .filter(|entry| entry.status == Status::Planned)
        .map(|entry| format!("{:?}", entry.id))
        .collect::<Vec<_>>();
    if test_planned.is_empty() {
        let _ = writeln!(
            out,
            "pub const PLANNED_LANGUAGES: &[&str] = &[{}];\n",
            planned.join(", ")
        );
    } else {
        let test_planned = test_planned
            .iter()
            .map(|id| format!("{id:?}"))
            .collect::<Vec<_>>();
        let with_test = planned
            .iter()
            .chain(&test_planned)
            .cloned()
            .collect::<Vec<_>>();
        let _ = writeln!(
            out,
            "#[cfg(not(any(test, feature = \"test-hooks\")))]\npub const PLANNED_LANGUAGES: &[&str] = &[{}];\n",
            planned.join(", ")
        );
        let _ = writeln!(
            out,
            "/// Tests also see the languages only tests plan (`native/test-languages/`), so a test of a\n/// planned language never names one the product may flip to supported.\n#[cfg(any(test, feature = \"test-hooks\"))]\npub const PLANNED_LANGUAGES: &[&str] = &[{}];\n",
            with_test.join(", ")
        );
        let _ = writeln!(
            out,
            "/// The languages only tests plan: `PLANNED_LANGUAGES` less the registry's own.\n#[cfg(any(test, feature = \"test-hooks\"))]\npub const TEST_PLANNED_LANGUAGES: &[&str] = &[{}];\n",
            test_planned.join(", ")
        );
    }

    let mut families: Vec<(&str, Vec<String>, Vec<&str>)> = Vec::new();
    for entry in &supported {
        let dialects = entry.dialects.iter().map(|dialect| variant(&dialect.label));
        match families
            .iter_mut()
            .find(|(family, _, _)| *family == entry.family)
        {
            Some((_, variants, entries)) => {
                variants.extend(dialects);
                entries.push(&entry.id);
            }
            None => families.push((&entry.family, dialects.collect(), vec![entry.id.as_str()])),
        }
    }
    out.push_str("/// The semantic implementation a dialect is read with.\n");
    out.push_str("#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]\n");
    out.push_str("pub enum Family {\n");
    for (family, _, entries) in &families {
        let names = entries
            .iter()
            .map(|id| format!("languages/{id}.json"))
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(out, "    /// {names}\n    {},", pascal(family));
    }
    out.push_str("}\n\n");
    out.push_str("impl Family {\n");
    out.push_str(
        "    /// The registry's families, in the order their first languages were added.\n",
    );
    let _ = writeln!(
        out,
        "    pub const ALL: [Self; {}] = [{}];\n",
        families.len(),
        families
            .iter()
            .map(|(family, _, _)| format!("Self::{}", pascal(family)))
            .collect::<Vec<_>>()
            .join(", ")
    );
    out.push_str("    /// The family a dialect is read with: its registry entry's.\n");
    out.push_str("    pub fn of(lang: GrammarDialect) -> Self {\n        match lang {\n");
    for (family, variants, _) in &families {
        let _ = writeln!(
            out,
            "            {} => Self::{},",
            variants.join(" | "),
            pascal(family)
        );
    }
    out.push_str(
        "            #[cfg(any(test, feature = \"test-hooks\"))]\n            _ => TEST_DIALECT_FAMILY,\n        }\n    }\n\n",
    );
    out.push_str("    /// Whether the family's files carry `suppression`'s comments: its languages' entries list it.\n");
    out.push_str("    pub fn honours(self, suppression: Suppression) -> bool {\n");
    let mut honoured = Vec::new();
    for (family, _, _) in &families {
        let entry = supported
            .iter()
            .find(|entry| entry.family == *family)
            .expect("family entry");
        for suppression in &entry.suppressions {
            honoured.push(format!("(Self::{}, {:?})", pascal(family), suppression));
        }
    }
    let body = if honoured.is_empty() {
        "let _ = (self, suppression);\n        false".to_owned()
    } else {
        format!(
            "matches!(\n            (self, suppression.key()),\n            {}\n        )",
            honoured.join("\n                | ")
        )
    };
    let _ = writeln!(out, "        {body}\n    }}\n}}\n");

    out.push_str("/// Evaluates `$body` with `$a` the adapter of `$family` (`adapter`): one arm per registry family.\n");
    // Every crate that includes the registry gets the macro; not every one evaluates over adapters (`rerail-lang`).
    out.push_str(
        "#[allow(unused_macros, reason = \"not every crate including the registry uses it\")]\n",
    );
    out.push_str("macro_rules! with_adapter {\n    ($family:expr, $a:ident => $body:expr) => {\n        match $family {\n");
    for (family, _, ids) in &families {
        // the adapter by its module (`adapter::python::Python`): a crate whose `adapter` re-exports the modules,
        // not their types, expands it too (the test kit, `adapter/kit.rs`, includes `with_adapter.rs`)
        let module = family.replace('-', "_");
        let family = pascal(family);
        // A family whose every language this build leaves out reads no file: its adapter is never linked.
        if ids
            .iter()
            .all(|id| omitted.iter().any(|omitted| omitted == id))
        {
            let _ = writeln!(
                out,
                "            $crate::code_rule_dsl::language::Family::{family} => unreachable!(\"{family}: no language of this family is in this build\"),"
            );
            continue;
        }
        let _ = writeln!(
            out,
            "            $crate::code_rule_dsl::language::Family::{family} => {{\n                type $a = $crate::code_rule_dsl::language::adapter::{module}::{family};\n                $body\n            }}"
        );
    }
    out.push_str("        }\n    };\n}\n\npub(crate) use with_adapter;\n");
    out
}

#[cfg(test)]
mod tests {
    use super::generate;
    use serde_json::{Value, json};
    use std::path::{Path, PathBuf};

    /// A registry directory, optionally a directory of test-only languages, and an output
    /// directory, removed when dropped.
    struct Registry(PathBuf, bool);

    impl Registry {
        fn new(name: &str, entries: &[Value]) -> Self {
            let root = std::env::temp_dir()
                .join(format!("rerail-languages-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(root.join("languages")).expect("registry directory");
            std::fs::create_dir_all(root.join("out")).expect("output directory");
            for entry in entries {
                let id = entry["id"].as_str().expect("id");
                std::fs::write(
                    root.join("languages").join(format!("{id}.json")),
                    entry.to_string(),
                )
                .expect("registry file");
            }
            Self(root, false)
        }

        /// Adds the languages only tests see.
        fn with_test_languages(mut self, entries: &[Value]) -> Self {
            std::fs::create_dir_all(self.0.join("test-languages")).expect("test directory");
            for entry in entries {
                let id = entry["id"].as_str().expect("id");
                std::fs::write(
                    self.0.join("test-languages").join(format!("{id}.json")),
                    entry.to_string(),
                )
                .expect("test-only registry file");
            }
            self.1 = true;
            self
        }

        fn generate(&self) -> String {
            let test_directory = self.0.join("test-languages");
            generate(
                &self.0.join("languages"),
                self.1.then_some(test_directory.as_path()),
                &["one"],
                &[],
                &self.0.join("out"),
            );
            // The registry and the dispatch macro written beside it, as one text.
            let read = |name: &str| {
                std::fs::read_to_string(self.0.join("out").join(name)).expect("generated")
            };
            read("language_registry.rs") + &read("with_adapter.rs")
        }

        /// The registry alone, as `generate` wrote it.
        fn registry(&self) -> String {
            std::fs::read_to_string(self.0.join("out/language_registry.rs")).expect("generated")
        }
    }

    impl Drop for Registry {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn capabilities(support: &str) -> Value {
        json!({ "scope": support, "value": support, "arguments": support, "calls": support, "formatArgs": support })
    }

    fn supported(id: &str, suffix: &str, tag: u8) -> Value {
        json!({
            "format": "rerail.language/v1", "id": id, "status": "supported", "family": id,
            "dialects": [{ "label": id, "variant": "One", "suffixes": [suffix], "parser": "tree-sitter", "grammar": "vendored:one", "tapeTag": tag }],
            "capabilities": capabilities("supported"), "suppressions": []
        })
    }

    fn planned(id: &str, suffix: &str) -> Value {
        json!({
            "format": "rerail.language/v1", "id": id, "status": "planned", "family": id,
            "dialects": [{ "label": id, "suffixes": [suffix] }],
            "capabilities": capabilities("not-supported-yet"), "suppressions": []
        })
    }
    fn planned_with_tag(id: &str, suffix: &str, tag: u8) -> Value {
        let mut entry = planned(id, suffix);
        entry["dialects"][0]["tapeTag"] = json!(tag);
        entry
    }

    #[test]
    fn planned_dialects_may_reserve_tags_without_generated_dialects() {
        let generated = Registry::new(
            "planned-tag",
            &[
                supported("one", ".one", 1),
                planned_with_tag("two", ".two", 2),
            ],
        )
        .generate();
        assert!(!generated.contains("label: \"two\""));
        assert!(!generated.contains("GrammarDialect::Two"));
    }

    #[test]
    #[should_panic(
        expected = "tape tag 1 is also languages/one.json's; a tape tag is never reused"
    )]
    fn planned_dialects_cannot_reuse_supported_tags() {
        Registry::new(
            "planned-tag-collision",
            &[
                supported("one", ".one", 1),
                planned_with_tag("two", ".two", 1),
            ],
        )
        .generate();
    }

    #[test]
    #[should_panic(
        expected = "languages/two.json: tape tag 2 is also languages/three.json's; a tape tag is never reused"
    )]
    fn planned_dialects_cannot_share_tags() {
        Registry::new(
            "planned-tag-sharing",
            &[
                supported("one", ".one", 1),
                planned_with_tag("two", ".two", 2),
                planned_with_tag("three", ".three", 2),
            ],
        )
        .generate();
    }

    #[test]
    fn embeddings_generate_via_dialects_and_dispatch() {
        let mut one = supported("one", ".one", 1);
        one["embeds"] = json!([{ "language": "two", "via": "compiled-view" }]);
        let mut two = supported("two", ".two", 2);
        two["dialects"][0]["variant"] = json!("Two");
        let generated = Registry::new("embeds", &[one, two]).generate();
        assert!(generated.contains("pub enum Via {\n    CompiledView,\n"));
        assert!(generated.contains("Self::One => &[(Via::CompiledView, GrammarDialect::Two)],"));
    }

    /// Decision 0597: an embedding built on demand (`demand`) is no file's program at its load: `embeds` and
    /// `program_embeds` leave it out, and `demand_embeds` lists it alone.
    #[test]
    fn a_demand_embedding_is_listed_apart() {
        let mut one = supported("one", ".one", 1);
        one["embeds"] = json!([{ "language": "two", "via": "compiled-view" }, { "language": "two", "via": "piece", "demand": true }]);
        let mut two = supported("two", ".two", 2);
        two["dialects"][0]["variant"] = json!("Two");
        let generated = Registry::new("demand-embeds", &[one, two]).generate();
        let body = |name: &str| {
            let start = generated
                .find(&format!("pub const fn {name}(self)"))
                .expect("generated");
            generated[start..]
                .split_once("Self::One => ")
                .expect("the host's arm")
                .1
                .split_once('\n')
                .expect("one line")
                .0
                .to_owned()
        };
        assert_eq!(
            body("embeds"),
            "&[(Via::CompiledView, GrammarDialect::Two)],"
        );
        assert_eq!(
            body("program_embeds"),
            "&[(Via::CompiledView, GrammarDialect::Two)],"
        );
        assert_eq!(
            body("demand_embeds"),
            "&[(Via::Piece, GrammarDialect::Two)],"
        );
    }

    /// Decision 0470 R1: a `call-argument` embed's places (a callee's qualified name, an argument's index) are
    /// generated per host dialect, with the embedding's `Via`.
    #[test]
    fn an_embed_lists_the_places_its_strings_hold_code() {
        let mut one = supported("one", ".one", 1);
        one["embeds"] = json!([{ "language": "two", "via": "call-argument", "places": [{ "callee": "a.b.c", "argument": 0 }, { "callee": "d", "argument": 2 }] }]);
        let mut two = supported("two", ".two", 2);
        two["dialects"][0]["variant"] = json!("Two");
        let generated = Registry::new("places", &[one, two]).generate();
        assert!(generated.contains("Self::One => &[(Via::CallArgument, GrammarDialect::Two, \"a.b.c\", 0), (Via::CallArgument, GrammarDialect::Two, \"d\", 2)],"), "{generated}");
        assert!(generated.contains("Self::Two => &[],"), "{generated}");
        // A string's code at a place is no program of the file's own: `program_embeds` leaves it out.
        let program = &generated[generated.find("pub const fn program_embeds").unwrap()..];
        assert!(
            program[..program.find("\n    }\n").unwrap()].contains("Self::One => &[],"),
            "{generated}"
        );
        assert!(
            generated.contains("Self::One => &[(Via::CallArgument, GrammarDialect::Two)],"),
            "{generated}"
        );
    }

    #[test]
    #[should_panic(expected = "is not a dotted name")]
    fn a_place_names_a_qualified_callee() {
        let mut one = supported("one", ".one", 1);
        one["embeds"] = json!([{ "language": "two", "via": "call-argument", "places": [{ "callee": "a..b", "argument": 0 }] }]);
        Registry::new("place-callee", &[one, supported("two", ".two", 2)]).generate();
    }

    #[test]
    #[should_panic(expected = "places belong to `call-argument`")]
    fn places_belong_to_a_call_argument_embed() {
        let mut one = supported("one", ".one", 1);
        one["embeds"] = json!([{ "language": "two", "via": "raw-text", "places": [{ "callee": "a", "argument": 0 }] }]);
        Registry::new("place-via", &[one, supported("two", ".two", 2)]).generate();
    }

    #[test]
    #[should_panic(expected = "places belong to `call-argument`")]
    fn a_call_argument_embed_has_places() {
        let mut one = supported("one", ".one", 1);
        one["embeds"] = json!([{ "language": "two", "via": "call-argument" }]);
        Registry::new("place-none", &[one, supported("two", ".two", 2)]).generate();
    }

    /// Decision 0466: a fragment starts at a node kind and has a tape tag of its own, which no dialect's is.
    #[test]
    fn a_fragment_names_a_start_kind_and_a_tag_of_its_own() {
        let mut one = supported("one", ".one", 1);
        one["fragments"] =
            json!([{ "name": "one-type", "dialect": "one", "start": "type", "tapeTag": 2 }]);
        let generated = Registry::new("fragment", &[one]).generate();
        assert!(
            generated.contains("(\"one-type\", GrammarDialect::One, \"type\", 2),"),
            "{generated}"
        );
    }

    #[test]
    #[should_panic(expected = "tape tag 1 is also")]
    fn a_fragment_does_not_share_a_dialects_tag() {
        let mut one = supported("one", ".one", 1);
        one["fragments"] =
            json!([{ "name": "one-type", "dialect": "one", "start": "type", "tapeTag": 1 }]);
        Registry::new("fragment-tag", &[one]).generate();
    }

    #[test]
    #[should_panic(expected = "which is not a node kind's name")]
    fn a_fragment_starts_at_a_kind_name() {
        let mut one = supported("one", ".one", 1);
        one["fragments"] =
            json!([{ "name": "one-type", "dialect": "one", "start": "Type!", "tapeTag": 2 }]);
        Registry::new("fragment-start", &[one]).generate();
    }

    /// Markdown's inline grammar (decision 0431 §4): a language embeds a dialect of its own it names, and a dialect
    /// never embeds itself.
    #[test]
    fn a_language_embeds_a_dialect_of_its_own_it_names() {
        let mut one = supported("one", ".one", 1);
        one["dialects"]
            .as_array_mut()
            .unwrap()
            .push(json!({ "label": "one-inline", "variant": "OneInline", "suffixes": [], "parser": "tree-sitter", "grammar": "vendored:one", "tapeTag": 2 }));
        one["embeds"] =
            json!([{ "language": "one", "via": "inline-content", "dialects": ["one-inline"] }]);
        let generated = Registry::new("self-embeds", &[one]).generate();
        assert!(
            generated.contains("Self::One => &[(Via::InlineContent, GrammarDialect::OneInline)],"),
            "{generated}"
        );
        assert!(generated.contains("Self::OneInline => &[],"), "{generated}");
    }

    #[test]
    #[should_panic(expected = "a language embeds itself only through dialects it names")]
    fn a_language_does_not_embed_itself_whole() {
        let mut one = supported("one", ".one", 1);
        one["embeds"] = json!([{ "language": "one", "via": "inline-content" }]);
        Registry::new("self-embeds-whole", &[one]).generate();
    }

    #[test]
    fn planned_embeddings_and_empty_via_are_not_generated() {
        let generated = Registry::new(
            "empty-embeds",
            &[supported("one", ".one", 1), planned("two", ".two")],
        )
        .generate();
        // Only the test-only via, which tests embed through (`test_embeds`).
        assert!(generated.contains(
            "pub enum Via {\n    /// Tests' own embedding (`embed::TestScript`), of the test-only grammars `test_embeds` names.\n    #[cfg(any(test, feature = \"test-hooks\"))]\n    TestScript,\n}\n"
        ));
        assert!(!generated.contains("GrammarDialect::Two"));
    }

    /// The ids of the registry files whose status is `planned`, in id order.
    fn planned_ids(directory: &Path) -> Vec<String> {
        let mut ids = std::fs::read_dir(directory)
            .expect("registry directory")
            .map(|file| file.expect("registry file").path())
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "json")
            })
            .map(|path| {
                serde_json::from_slice::<Value>(&std::fs::read(path).expect("registry file"))
                    .expect("registry entry")
            })
            .filter(|entry| entry["status"] == "planned")
            .map(|entry| entry["id"].as_str().expect("id").to_owned())
            .collect::<Vec<_>>();
        ids.sort();
        ids
    }

    fn quoted(ids: &[String]) -> String {
        ids.iter()
            .map(|id| format!("{id:?}"))
            .collect::<Vec<_>>()
            .join(", ")
    }

    #[test]
    fn a_language_left_out_of_the_build_keeps_its_tables_but_no_grammar() {
        let root = crate::source_tree::native();
        let vendored = [
            "python",
            "sql",
            "typescript",
            "tsx",
            "javascript",
            "vue",
            "markdown",
            "markdown-inline",
        ];
        let out = Registry::new("omitted", &[]);
        generate(
            &root.join("../languages"),
            None,
            &vendored,
            &["php".to_owned(), "sql".to_owned()],
            &out.0.join("out"),
        );
        let generated =
            std::fs::read_to_string(out.0.join("out/language_registry.rs")).expect("generated");
        // No grammar and no extern symbol for SQL, which is not built; Python keeps both.
        assert!(generated.contains("        GrammarDialect::Sql => None,"));
        assert!(!generated.contains("fn tree_sitter_sql()"));
        assert!(generated.contains("fn tree_sitter_python()"));
        assert!(generated.contains("            GrammarDialect::Sql => false,"));
        assert!(generated.contains("            GrammarDialect::Python => true,"));
        // ast-grep-language 0.51.2 names `SupportLang::Php` only with its parser's feature, which a build
        // without PHP leaves off: its dialect's pattern syntax names none. Rust, built, keeps its own.
        assert!(generated.contains("Self::Php => PatternSyntax::Micro,"));
        assert!(!generated.contains("SupportLang::Php"));
        assert!(generated.contains("Self::Rust => PatternSyntax::AstGrep(SupportLang::Rust),"));
        // PHP's family has no language in the build: its adapter is unreachable. Blade's still is.
        let dispatch =
            std::fs::read_to_string(out.0.join("out/with_adapter.rs")).expect("generated");
        assert!(dispatch.contains("Family::Php => unreachable!"));
        assert!(!dispatch.contains("Family::Blade => unreachable!"));
        // Nothing embeds SQL.
        assert!(!generated.contains("GrammarDialect::Sql)"));
    }

    #[test]
    fn the_repository_registry_generates_the_engine_tables() {
        let root = crate::source_tree::native();
        let vendored = [
            "python",
            "sql",
            "typescript",
            "tsx",
            "javascript",
            "vue",
            "markdown",
            "markdown-inline",
        ];
        let planned_ids = planned_ids(&root.join("../languages"));
        let planned = quoted(&planned_ids);
        let tested_planned = quoted(&[planned_ids, vec!["exemplar".to_owned()]].concat());
        let out = Registry::new("repository", &[]);
        generate(
            &root.join("../languages"),
            None,
            &vendored,
            &[],
            &out.0.join("out"),
        );
        let product =
            std::fs::read_to_string(out.0.join("out/language_registry.rs")).expect("generated");
        assert!(product.contains(&format!(
            "pub const PLANNED_LANGUAGES: &[&str] = &[{planned}];"
        )));
        assert!(!product.contains("exemplar"));

        generate(
            &root.join("../languages"),
            Some(&root.join("test-languages")),
            &vendored,
            &[],
            &out.0.join("out"),
        );
        let tested =
            std::fs::read_to_string(out.0.join("out/language_registry.rs")).expect("generated");
        assert!(tested.contains(&format!(
            "#[cfg(not(any(test, feature = \"test-hooks\")))]\npub const PLANNED_LANGUAGES: &[&str] = &[{planned}];"
        )));
        assert!(tested.contains(&format!(
            "#[cfg(any(test, feature = \"test-hooks\"))]\npub const PLANNED_LANGUAGES: &[&str] = &[{tested_planned}];"
        )));
        assert!(tested.contains(
            "#[cfg(any(test, feature = \"test-hooks\"))]\npub const TEST_PLANNED_LANGUAGES: &[&str] = &[\"exemplar\"];"
        ));
    }

    #[test]
    fn the_test_only_registry_holds_the_exemplar_and_changes_no_identity() {
        let root = crate::source_tree::native();
        let out = Registry::new("exemplar", &[]);
        let read = |test_directory: Option<&Path>| {
            generate(
                &root.join("../languages"),
                test_directory,
                &[
                    "python",
                    "sql",
                    "typescript",
                    "tsx",
                    "javascript",
                    "vue",
                    "markdown",
                    "markdown-inline",
                ],
                &[],
                &out.0.join("out"),
            )
        };
        let with_test = read(Some(&root.join("test-languages")));
        let without = read(None);
        assert_eq!(with_test, without);
        assert!(
            with_test
                .iter()
                .all(|(name, _)| name.starts_with("languages/"))
        );
        let exemplar: Value = serde_json::from_slice(
            &std::fs::read(root.join("test-languages/exemplar.json")).expect("exemplar"),
        )
        .expect("exemplar entry");
        assert_eq!(exemplar["status"], "planned");
        assert_eq!(exemplar["dialects"][0]["suffixes"], json!([".exemplar"]));
        assert!(exemplar["dialects"][0].get("tapeTag").is_none());
        assert_eq!(exemplar["suppressions"], json!([]));
        assert!(
            exemplar["capabilities"]
                .as_object()
                .expect("capabilities")
                .values()
                .all(|support| support == "not-supported-yet")
        );
    }

    #[test]
    fn a_test_only_language_is_listed_for_tests_alone() {
        let generated = Registry::new(
            "test-only",
            &[supported("one", ".one", 1), planned("two", ".two")],
        )
        .with_test_languages(&[planned("three", ".three")])
        .generate();
        assert!(generated.contains(
            "#[cfg(not(any(test, feature = \"test-hooks\")))]\npub const PLANNED_LANGUAGES: &[&str] = &[\"two\"];"
        ));
        assert!(generated.contains(
            "#[cfg(any(test, feature = \"test-hooks\"))]\npub const PLANNED_LANGUAGES: &[&str] = &[\"two\", \"three\"];"
        ));
        assert!(generated.contains("&[\"three\"];"));
        assert!(!generated.contains("label: \"three\""));
    }

    #[test]
    #[should_panic(
        expected = "native/test-languages/two.json: suffix .one is also languages/one.json's"
    )]
    fn a_test_only_language_cannot_reuse_a_suffix() {
        Registry::new("test-only-suffix", &[supported("one", ".one", 1)])
            .with_test_languages(&[planned("two", ".one")])
            .generate();
    }

    #[test]
    #[should_panic(expected = "native/test-languages/one.json: id one is also")]
    fn a_test_only_language_cannot_reuse_an_id() {
        Registry::new("test-only-id", &[supported("one", ".one", 1)])
            .with_test_languages(&[planned("one", ".two")])
            .generate();
    }

    #[test]
    #[should_panic(expected = "native/test-languages/two.json: dialect label one is also")]
    fn a_test_only_language_cannot_reuse_a_label() {
        let mut two = planned("two", ".two");
        two["dialects"][0]["label"] = json!("one");
        Registry::new("test-only-label", &[supported("one", ".one", 1)])
            .with_test_languages(&[two])
            .generate();
    }

    #[test]
    #[should_panic(expected = "a planned language supports no capability yet")]
    fn a_test_only_language_is_validated_like_any_entry() {
        let mut two = planned("two", ".two");
        two["capabilities"]["scope"] = json!("supported");
        Registry::new("test-only-invalid", &[supported("one", ".one", 1)])
            .with_test_languages(&[two])
            .generate();
    }

    #[test]
    #[should_panic(expected = "a test-only language is planned")]
    fn a_test_only_language_is_never_supported() {
        Registry::new("test-only-supported", &[supported("one", ".one", 1)])
            .with_test_languages(&[supported("two", ".two", 2)])
            .generate();
    }

    #[test]
    fn planned_languages_generate_no_dialect() {
        let generated = Registry::new(
            "planned",
            &[supported("one", ".one", 1), planned("two", ".two")],
        )
        .generate();
        assert!(generated.contains("label: \"one\""));
        assert!(!generated.contains("label: \"two\""));
        assert!(generated.contains("&[\"two\"]"));
    }

    #[test]
    fn each_family_dispatches_to_its_adapter() {
        let mut three = supported("three", ".three", 3);
        three["family"] = json!("one");
        let registry = Registry::new(
            "adapters",
            &[
                supported("one", ".one", 1),
                supported("two", ".two", 2),
                three,
                planned("four", ".four"),
            ],
        );
        let generated = registry.generate();
        assert!(generated.contains("macro_rules! with_adapter {\n    ($family:expr, $a:ident => $body:expr) => {\n        match $family {\n"));
        for family in ["One", "Two"] {
            assert_eq!(
                generated
                    .matches(&format!("            $crate::code_rule_dsl::language::Family::{family} => {{\n                type $a = $crate::code_rule_dsl::language::adapter::{}::{family};\n                $body\n            }}\n", family.to_lowercase()))
                    .count(),
                1,
                "{family}"
            );
        }
        assert!(!generated.contains("adapter::Three"));
        assert!(!generated.contains("adapter::Four"));
        // The registry's crate dispatches by no family: the macro is in `with_adapter.rs` alone.
        assert!(!registry.registry().contains("with_adapter"));
    }
    #[test]
    fn dialect_macro_generates_each_dialects_pattern_syntax() {
        let mut rust = supported("rust", ".rs", 1);
        rust["dialects"][0]["variant"] = json!("Rust");
        rust["dialects"][0]["grammar"] = json!("ast-grep:Rust");
        let mut one = supported("one", ".one", 2);
        one["dialects"][0]["variant"] = json!("One");
        one["dialects"][0]["grammar"] = json!("vendored:one");
        let mut script = supported("script", ".ts", 3);
        script["dialects"][0]["variant"] = json!("TypeScript");
        script["dialects"][0]["grammar"] = json!("vendored:one");
        let generated = Registry::new("dialect-macro", &[rust, one, script]).generate();
        assert!(generated.contains("Self::Rust => PatternSyntax::AstGrep(SupportLang::Rust),"));
        assert!(generated.contains("Self::One => PatternSyntax::Micro,"));
        assert!(generated.contains("Self::TypeScript => PatternSyntax::Dollar,"));
        assert!(generated.contains("macro_rules! grammar_dialect"));
    }

    #[test]
    fn every_family_is_listed_once_in_registry_order() {
        let mut three = supported("three", ".three", 3);
        three["family"] = json!("one");
        let generated = Registry::new(
            "families",
            &[
                supported("two", ".two", 2),
                three,
                supported("one", ".one", 1),
                planned("four", ".four"),
            ],
        )
        .generate();
        assert!(generated.contains("    pub const ALL: [Self; 2] = [Self::One, Self::Two];\n"));
    }

    #[test]
    #[should_panic(expected = "supported dialect one has no grammar")]
    fn a_supported_dialect_needs_a_grammar() {
        let mut entry = supported("one", ".one", 1);
        entry["dialects"][0]
            .as_object_mut()
            .expect("dialect")
            .remove("grammar");
        Registry::new("grammar", &[entry]).generate();
    }

    #[test]
    #[should_panic(expected = "suffix .one is also languages/one.json's")]
    fn suffixes_are_unique() {
        Registry::new(
            "suffixes",
            &[supported("one", ".one", 1), planned("two", ".one")],
        )
        .generate();
    }

    #[test]
    #[should_panic(expected = "tape tag 1 is also languages/one.json's")]
    fn tape_tags_are_unique() {
        let mut two = supported("two", ".two", 1);
        two["dialects"][0]["label"] = json!("two");
        Registry::new("tags", &[supported("one", ".one", 1), two]).generate();
    }

    #[test]
    #[should_panic(expected = "a planned language supports no capability yet")]
    fn a_planned_language_supports_nothing() {
        let mut entry = planned("two", ".two");
        entry["capabilities"]["scope"] = json!("supported");
        Registry::new("capability", &[entry]).generate();
    }
    #[test]
    #[should_panic(
        expected = "languages/one.json: embeds planned language two; a supported language embeds only supported ones"
    )]
    fn supported_languages_cannot_embed_planned_languages() {
        let mut one = supported("one", ".one", 1);
        one["embeds"] = json!([{ "language": "two", "via": "compiled-view" }]);
        Registry::new("planned-embed", &[one, planned("two", ".two")]).generate();
    }
}
