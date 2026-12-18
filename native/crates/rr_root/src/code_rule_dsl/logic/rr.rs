//! Rules in `.rerail`, the engine's rule language: Soufflé Datalog with the additions of
//! `docs/rule-syntax/lib/core.rerail` (decision 0043). Every rule the engine runs is read here.
//!
//! - `syntax`: tokens and statements as written;
//! - `lower`: statements to a program version (decision 0276), the form the planner, magic sets and the backends take;
//! - `print`: a version as `.rerail` text, read back as the same program;
//! - `check`: the checks of `docs/rule-syntax/site/check_rr.py` (grounded, declared once, stratified);
//! - `translate`: the earlier `.rdl` dialect's text in `.rerail`, comments kept, for the move and for the converter.
//!
//! `#include "x.rerail"` reads `docs/rule-syntax/lib/x.rerail`, or else `x.rerail` beside the including file; each file once.
//! A file read with `parse_file_version` has `core.rerail` before it, included or not. An included file's `.output`s are its own,
//! not the program's: they are left out (`python/calls.rerail`'s).

use super::profile::CarriedExt;
#[allow(unused_imports)]
use rerail_blocks::vector::Vector;
use rerail_store::Canonical as _;
pub use rerail_rr::code_rule_dsl::logic::rr::check;
// Its files are its test modules alone.
#[cfg_attr(any(test, feature = "test-hooks"), path = "rr/aggregate_demand")]
pub mod aggregate_demand {
    pub use rerail_rr::code_rule_dsl::logic::rr::aggregate_demand::*;
    #[cfg(any(test, feature = "test-hooks"))]
    pub mod tests;
    #[allow(unused_imports)]
    use std::collections::{BTreeMap, BTreeSet};
}
pub use rerail_rr::code_rule_dsl::logic::rr::from_tape;
pub use rerail_rr::code_rule_dsl::logic::rr::clause;
pub use from_tape::{code_body, string_value, syntax_error};
mod git_policy;
pub use git_policy::GitPolicyInputs;
/// The planner's (`program_text` keeps its images), plus rule file descriptions (`Descriptions`, decision 0724); the
/// store they are kept in is `images_store`, here.
pub mod images {
    pub use rerail_planner::code_rule_dsl::logic::rr::images::*;
    use crate::content_store::{ContentStore, HashKey};
    use std::path::Path;
    use std::sync::Arc;

    /// Rule files' descriptions (`describeRr`) as images (decision 0724), in the engine build's image store
    /// (`rr::image_store`), which a describe child keeps without a project's store: the catalog's reads of a pack after a
    /// restart read them, not the files' programs. A description is a function of the engine's build, its switches
    /// (`reuse::switches`), the path it was asked by, and the files its program reads: its include graph
    /// (`phase0::Graph::digest`: each module's path and digest, the file's own among them, and the includes between them)
    /// and the phase programs its graph reaches. Its key (`key`) holds all of these, so an edit to the file or to anything
    /// it includes is another key. Never exported to a bundle: it names the file's absolute path.
    pub struct Descriptions {
        store: Option<Arc<ContentStore>>,
        switches: Vec<u8>,
    }

    /// What the store's writer calls a description it keeps.
    const DESCRIPTION: &str = "a rule file's description";

    impl Descriptions {
        /// The engine build's descriptions, under the switches this process runs with.
        pub fn open() -> Descriptions {
            Descriptions { store: super::image_store(), switches: crate::code_rule_dsl::logic::plan::corpus::reuse::switches() }
        }

        /// The key of the description of the file asked for by `path`, whose include graph is `graph`.
        pub fn key(&self, path: &Path, graph: &crate::code_rule_dsl::logic::plan::corpus::phase0::Graph) -> HashKey {
            let mut bytes = b"rerail describe image 4\0".to_vec();
            bytes.extend_from_slice(crate::code_rule_dsl::build_ids::engine().as_bytes());
            bytes.push(0);
            bytes.extend_from_slice(&self.switches);
            bytes.extend_from_slice(path.as_os_str().as_encoded_bytes());
            bytes.push(0);
            bytes.extend_from_slice(&graph.digest());
            for (rule, digest) in &graph.rules {
                bytes.extend_from_slice(rule.as_os_str().as_encoded_bytes());
                bytes.push(0);
                bytes.extend_from_slice(digest);
            }
            HashKey::sha256(&bytes)
        }

        /// The description kept under `key`, its lease renewed.
        pub fn read(&self, key: HashKey) -> Option<Vec<u8>> {
            super::read_image(self.store.as_deref(), key)
        }

        /// `bytes`, the description of `key`, kept: written behind the caller by the store's writer.
        pub fn keep(&self, key: HashKey, bytes: Vec<u8>) {
            super::keep_image_here(self.store.as_deref(), DESCRIPTION, key, Arc::new(bytes));
        }

        /// Waits for the write of `key`'s description, while it is queued: for a test that reads it back.
        #[cfg(any(test, feature = "test-hooks"))]
        pub fn settle(&self, key: HashKey) {
            if let Some(store) = &self.store {
                store.settle(&super::image_write(DESCRIPTION, key));
            }
        }
    }
}
pub mod module_image;
pub use rerail_rr::code_rule_dsl::logic::rr::lower;
/// The text tests `.rerail` names, and the engine's test each lowers to (the coverage gate probes each).
pub use rerail_rr::code_rule_dsl::logic::rr::lower::TESTS as RR_TESTS;
pub use rerail_rr::code_rule_dsl::logic::rr::print::{self};
// The parser and the tape's tree, the `.rerail` parser crate's (`rerail_rr_syntax`).
use rerail_store::Canonical as _;
use rerail_rr_syntax::syntax;
pub use rerail_rr_syntax::tape;
use from_tape::{RrFile, S, Statements, Stmt};

/// `src` with each `.violation`'s message reduced to its placeholders (`lower::findings::message_skeleton`): the
/// text a program's keys are made of (`corpus::texts_digest`). Lowering reads a message's placeholders alone, and the
/// writer puts its texts in (decision 0225 §3), so an edit of a message's words is no edit of the program.
pub fn message_masked(src: &str) -> std::borrow::Cow<'_, str> {
    message_masked_of(src, None)
}

/// The parse `file` gives, when it is of `src` (the run's, `base::Texts::files`): a text is parsed once a run, where
/// masking it, and reading its templates and its seed, each parsed it again.
fn parse_of<'f>(src: &str, file: Option<&'f std::sync::Arc<RrFile>>) -> Option<&'f std::sync::Arc<RrFile>> {
    file.filter(|f| f.src() == src)
}

/// `message_masked`, off `file` when it is `src`'s parse.
pub fn message_masked_of<'s>(src: &'s str, file: Option<&std::sync::Arc<RrFile>>) -> std::borrow::Cow<'s, str> {
    if !src.contains(".violation") {
        return std::borrow::Cow::Borrowed(src);
    }
    let message = tape::Field::Message as u16;
    // The messages' spans, read off the file's tape in place.
    let parsed;
    let file: &RrFile = match parse_of(src, file) {
        Some(f) => f,
        None => {
            let Ok(f) = RrFile::parsed(src) else { return std::borrow::Cow::Borrowed(src) };
            parsed = f;
            &parsed
        }
    };
    let t = file.tape();
    let mut spans: Vec<(usize, usize)> = (0..t.len()).filter(|&i| t.field(i) == message && t.kind(i) != tape::ERROR).map(|i| (t.start(i), t.end(i))).collect();
    spans.sort();
    let mut out = String::with_capacity(src.len());
    let mut at = 0;
    for (start, end) in spans {
        let Some(literal) = src.get(start..end).filter(|l| start >= at && l.len() >= 2 && l.starts_with('"') && l.ends_with('"')) else { continue };
        let Ok(template) = syntax::unescape(&literal[1..literal.len() - 1]) else { continue };
        out.push_str(&src[at..start]);
        out.push_str(&quote(&lower::findings::message_skeleton(&template)));
        at = end;
    }
    out.push_str(&src[at..]);
    std::borrow::Cow::Owned(out)
}

/// The message templates a text gives its findings, by (policy, clause): its `.violation`s', and the `.message`
/// settings a printed program keeps them in (`lower::findings::MESSAGE`). The policy is the `.policy` setting's name,
/// as lowering names it in each finding.
pub fn message_templates(src: &str) -> Vec<(String, String, String)> {
    message_templates_of(src, None)
}

/// `message_templates`, off `file` when it is `src`'s parse.
pub fn message_templates_of(src: &str, file: Option<&std::sync::Arc<RrFile>>) -> Vec<(String, String, String)> {
    if !src.contains(".violation") && !src.contains(".message") {
        return Vec::new();
    }
    let file = match parse_of(src, file) {
        Some(f) => std::sync::Arc::clone(f),
        None => match RrFile::read(src) {
            Ok(f) => f,
            Err(_) => return Vec::new(),
        },
    };
    let statements = file.statements();
    let policy = policy_settings(&statements).next().unwrap_or_default();
    statements
        .iter()
        .filter_map(|s| match s.what()? {
            S::Violation(_) => {
                let (t, n) = s.tape();
                t.violation(n).ok().map(|(name, _, message)| (name, message))
            }
            S::Setting { key, text } if key == lower::findings::MESSAGE => setting_template(text),
            _ => None,
        })
        .map(|(clause, template)| (policy.clone(), clause, template))
        .collect()
}

/// The `.policy` IDs a text's own statements declare, in order, read without its includes or its lowering: what a
/// policy whose program does not load (a setting its lowering refuses) names in its failure. Empty when the text
/// does not parse.
pub fn declared_policies(src: &str) -> Vec<String> {
    let Ok(file) = RrFile::read(src) else { return Vec::new() };
    policy_settings(&file.statements()).collect()
}

/// The names the `.policy` settings among `statements` give, in order.
fn policy_settings(statements: &Statements) -> impl Iterator<Item = String> + '_ {
    statements.iter().filter_map(|s| match s.what()? {
        S::Setting { key: "policy", text } => text.split('"').nth(1).map(str::to_owned),
        _ => None,
    })
}

/// A `.message` setting's clause and template (`B101 "…"`).
pub fn setting_template(text: &str) -> Option<(String, String)> {
    let (clause, literal) = text.trim().split_once(' ')?;
    let literal = literal.trim();
    let body = literal.strip_prefix('"')?.strip_suffix('"')?;
    Some((clause.to_owned(), syntax::unescape(body).ok()?))
}

// Its files are its test modules alone.
#[cfg_attr(any(test, feature = "test-hooks"), path = "rr")]
pub mod tape_type {
    pub use rerail_rr::code_rule_dsl::logic::rr::tape_type::*;
    #[cfg(any(test, feature = "test-hooks"))]
    #[path = "tape_type_tests.rs"]
    pub mod tests;
    #[allow(unused_imports)]
    use std::collections::{BTreeMap, BTreeSet};
    #[allow(unused_imports)]
    use crate::code_rule_dsl::logic::front::Error;
}
pub mod token_reads;
pub use rerail_rr::code_rule_dsl::logic::rr::translate::{self};

// cratify: `tape_tests` is rerail-engine's (it mounts it)
// cratify: `tests` is rerail-engine's (it mounts it)

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub use super::front::Error;
#[cfg(any(test, feature = "test-hooks"))]
pub use lower::drop_unread_core;
pub use lower::is_core;
pub use lower::findings::{is_diagnostic, PLACED_VALUE, UNPLACED_DOC, UNPLACED_NODE, UNPLACED_THROUGH, UNPLACED_VALUE, HEAD as DIAGNOSTIC_HEAD, PLACED_LINE, PLACED_LINE_AT, UNPLACED};
pub use lower::{FILE_SYSTEM, SUPPRESS_TOOLS, WORLD, is_request, suppress_spec};
pub use print::print_version;
pub use syntax::quote;
pub use translate::translate;

/// The relations `core.rerail` declares: the engine's names (decision 0141). Empty when `core.rerail` does not read.
pub fn core_names() -> &'static std::collections::BTreeSet<String> {
    static CORE: std::sync::OnceLock<std::collections::BTreeSet<String>> = std::sync::OnceLock::new();
    CORE.get_or_init(|| {
        std::fs::read_to_string(library().join("core.rerail")).ok().and_then(|src| parse_version(&src).ok()).map(|v| v.declared_names().into_iter().collect()).unwrap_or_default()
    })
}

/// Each relation `core.rerail` declares with columns of type `node`, and those columns: a node's alone, never a span
/// or another location's (`loc`). The declarations' own types, read off its text: a version lowers `node`, `span` and
/// `loc` alike (`lower::ty`). Empty when `core.rerail` does not read.
pub fn core_node_columns() -> &'static std::collections::HashMap<String, Vec<usize>> {
    static NODES: std::sync::OnceLock<std::collections::HashMap<String, Vec<usize>>> = std::sync::OnceLock::new();
    NODES.get_or_init(|| std::fs::read_to_string(library().join("core.rerail")).map(|src| node_columns_declared(&src)).unwrap_or_default())
}

/// The columns of type `node` of each relation `.decl`ared in `src` (`.decl r(a: node, b: place)` gives `r: [0]`).
pub fn node_columns_declared(src: &str) -> std::collections::HashMap<String, Vec<usize>> {
    let mut out = std::collections::HashMap::new();
    for line in src.lines() {
        let Some(rest) = line.trim_start().strip_prefix(".decl ") else { continue };
        let Some((name, cols)) = rest.split_once('(') else { continue };
        let Some((cols, _)) = cols.split_once(')') else { continue };
        let nodes: Vec<usize> = cols.split(',').enumerate().filter(|(_, c)| c.split_once(':').is_some_and(|(_, t)| t.trim() == "node")).map(|(i, _)| i).collect();
        if !nodes.is_empty() {
            out.insert(name.trim().to_owned(), nodes);
        }
    }
    out
}

/// `core_names` less the relations decision 0174's rewrite adds (`lower::made_on_request`): what a program in
/// `core.rerail`'s shape declares whichever attributes it answers on request (a round may be undone, `lower::undo_round`).
pub fn core_shape() -> &'static std::collections::BTreeSet<String> {
    static SHAPE: std::sync::OnceLock<std::collections::BTreeSet<String>> = std::sync::OnceLock::new();
    SHAPE.get_or_init(|| core_names().iter().filter(|r| !lower::made_on_request(r)).cloned().collect())
}

/// The library `#include` reads from (`rerail-rr`'s: the JSON rules' translator reads it too, under the language).
pub use rerail_rr::code_rule_dsl::logic::rr::library::library;

/// The directory whose include resolution is part of a program read. Preserve a missing root as a distinct input.
pub fn library_root() -> PathBuf {
    let path = library();
    path.canonical().or_else(|_| std::path::absolute(&path)).unwrap_or(path)
}

/// A program's `.rerail` text. Its `#include`s name library files (decision 0089), read as `parse_file_version` reads
/// them: `core.rerail` first unless the text is in T's shape, each file once, includes first. A text that includes nothing
/// is read as it is, without `core.rerail`.
///
/// Kept as an image (decision 0246) under its text and its library files' digests (`parsed_key`), read as a base
/// version where the engine build's image store holds it: a phase's program (`sources.rerail`, read by every run's
/// phase 1) was lowered with every library file it includes in each process (13 ms of a warm run).
pub fn parse_version(src: &str) -> Result<std::sync::Arc<super::program_image::Version>, Error> {
    let text = read_text(src)?;
    let key = parsed_key(src, &text);
    let store = image_store();
    if let Some((bytes, id)) = images::read_image(store.as_deref(), key)
        && let Ok(version) = super::program_image::Version::open_shared(bytes)
    {
        if let (Some(store), Some(id)) = (store.as_deref(), id) {
            renew_image(store, id);
        }
        crate::code_rule_dsl::prof::count("rr.parsed_program_read", 1);
        return Ok(version);
    }
    let version = super::contexts::passes(&text.lower_version(true)?)?;
    // A base, as its image reads back: the same program, its atom and relation ids kept.
    let version = if version.base_bytes().is_some() { version } else { version.fold().map_err(Error::Syntax)? };
    if let Some(image) = version.own_image().filter(|_| version.base_bytes().is_some()) {
        keep_image(store.as_deref(), "a parsed program's image", key, image.clone());
    }
    Ok(version)
}

/// The alias a parsed program's image is kept under (`parse_version`): its text and each library file it includes,
/// by its path and its bytes' digest.
fn parsed_key(src: &str, text: &Text) -> crate::content_store::HashKey {
    let digest = crate::content_store::HashKey::sha256(src.as_bytes()).sha256_bytes().unwrap_or_default();
    let mut bytes = format!("rerail parsed program image {}\0{}\0", super::program_image::FORMAT, crate::code_rule_dsl::build_ids::engine()).into_bytes();
    switched(&mut bytes);
    bytes.extend_from_slice(&digest);
    bytes.push(0);
    if let Read::Modular { files, .. } = &text.0 {
        for (path, file, _) in files.iter() {
            bytes.extend_from_slice(path.as_os_str().as_encoded_bytes());
            bytes.push(0);
            bytes.extend_from_slice(file);
        }
    }
    crate::content_store::HashKey::sha256(&bytes)
}

/// A program's `.rerail` text as `parse_version` reads it, but with only its libraries' declarations, not their clauses:
/// what a run that holds the libraries once (decision 0089 §5) needs of a program that adds to no library relation.
/// Its own rules are lowered against the library's names; the library's rules are the run's, lowered once.
pub fn parse_own_version(src: &str) -> Result<std::sync::Arc<super::program_image::Version>, Error> {
    read_text(src)?.lower_version(false)
}

/// A program text read once (its tape, its statements, its includes resolved), for what a run needs of it: its
/// library modules (`modules`) and its program (`lower`). A run of a pack asks both of every program; each read of
/// a text makes its tape and resolves its includes again.
pub struct Text(Read);

enum Read {
    /// A text that includes nothing: read as it is.
    Plain(Statements),
    /// A text's library files (includes first: canonical path, bytes' digest, the file as `read` keeps it), its own
    /// statements, and its library's modules as phase 0 plans them (decision 0639 §1), in link order: empty while
    /// phase 0 itself runs, whose texts are lowered whole.
    Modular { files: SharedFiles, own: Statements, plan: Vec<PlannedModule> },
}

/// `src` read once, its includes resolved (`Text`).
pub fn read_text(src: &str) -> Result<Text, Error> {
    read_parsed(RrFile::read(src)?.statements())
}

/// `read_text` of statements already read.
pub(in crate::code_rule_dsl) fn read_parsed(statements: Statements) -> Result<Text, Error> {
    if !statements.iter().any(|s| is_include(&s)) {
        refuse_ungrounded(&statements, &BTreeSet::new())?;
        return Ok(Text(Read::Plain(statements)));
    }
    let (files, own, plan) = resolve_shared(statements)?;
    let given: BTreeSet<String> = files.iter().flat_map(|(_, _, f)| check::fix_relations(f)).collect();
    refuse_ungrounded(&own, &given)?;
    Ok(Text(Read::Modular { files, own, plan }))
}

/// A program's own rules must be grounded (`check::grounded`, which the library's files pass by test): every head
/// variable, and every variable a negation, comparison or aggregate reads from outside, bound by a positive literal
/// of the body. An ungrounded rule otherwise fails late and far from its cause — "unplaced literals", "$x is unbound
/// in SQL", a statement over SQLite's 65535 references — or, when no rule reads the unbound column, is silently
/// projected away.
fn refuse_ungrounded(statements: &Statements, given: &BTreeSet<String>) -> Result<(), Error> {
    // A program in T's shape (it declares `doc` itself: a lowered program printed and read again, `combine`) holds
    // the lowering's own rules, which are not source rules: only a source text is checked.
    if t_shape(statements) {
        return Ok(());
    }
    let bad = check::grounded(statements, given);
    if bad.is_empty() {
        return Ok(());
    }
    let lines: Vec<String> = bad.iter().take(8).map(|(line, vars)| format!("line {line}: {}", vars.join(", "))).collect();
    Err(Error::Syntax(format!(
        "{} ungrounded rule{} (a variable no positive body literal binds): {}{}",
        bad.len(),
        if bad.len() == 1 { "" } else { "s" },
        lines.join("; "),
        if bad.len() > 8 { "; …" } else { "" }
    )))
}

impl Text {
    /// The text's library modules (`modules`).
    pub fn modules(&self) -> Option<Modules> {
        let Read::Modular { files, own, .. } = &self.0 else { return None };
        let declares = |statements: &Statements| -> std::collections::BTreeSet<String> {
            statements
                .iter()
                .filter_map(|s| match s.what()? {
                    S::Decl(name) | S::Violation(name) => Some(name.to_owned()),
                    _ => None,
                })
                .collect()
        };
        let heads = own.iter().filter(|s| !s.has_edits()).flat_map(|s| s.heads().into_iter().map(str::to_owned).collect::<Vec<_>>()).collect();
        Some(Modules { files: files.iter().map(|(path, digest, file)| (path.clone(), *digest, declares(file))).collect(), heads, declared: declares(own) })
    }

    /// The text's header: its program without a clause of its own or of its libraries (their declarations, its
    /// directives, its findings' declarations), for what a batch reads of a policy before its run (decision 0168):
    /// its settings, `.policy`, `.language` and outputs, as its whole program has them, less `.global library` (which
    /// `read_file` writes) and the settings a clause makes. Lowering only that is a fraction of lowering its rules.
    pub fn header(self) -> Result<std::sync::Arc<super::program_image::Version>, Error> {
        // No rules, and so none of their join shapes (`.shape`).
        let header = |s: &Stmt| !matches!(s.what(), Some(S::Clause | S::Include(_) | S::Setting { key: "shape", .. }));
        match self.0 {
            Read::Plain(statements) => lower_statements_version(statements.into_iter().filter(header).collect()),
            Read::Modular { files, own, .. } => {
                let mut statements: Statements = files.iter().flat_map(|(_, _, f)| f.iter()).filter(header).collect();
                statements.extend(own.into_iter().filter(header));
                lower_statements_version(statements)
            }
        }
    }

    /// The text's own program as a version, with the library's cone it asks for. A text that asks nothing of the
    /// library is its own version; one that asks has its cone copied on the version (`plan::corpus::cone_on_version`),
    /// the library's tree never decoded.
    fn lowered_in_version(self, library: &Library, scoped: &Scoped) -> Result<Option<std::sync::Arc<super::program_image::Version>>, Error> {
        let Some(Own { version: own, asked, declared }) = self.lowered_own(scoped, Some(library))? else { return Ok(None) };
        if asked.is_empty() {
            return Ok(Some(own));
        }
        let _cone = crate::code_rule_dsl::logic::profile::span(|| "the library's cone copied".to_owned());
        super::plan::corpus::cone_on_version(&own, &library.version, &asked, declared).map(Some).map_err(Error::Syntax)
    }

    /// The text's own program, lowered and linked in its libraries' scope, and what it asks of the library: the
    /// library relations it adds to (decision 0089 §3), and every relation the library's files declare.
    /// `library`, the scope's library linked, gives the guarantees of its relations to the value cycles' check.
    fn lowered_own<'a>(self, scoped: &'a Scoped, library: Option<&Library>) -> Result<Option<Own<'a>>, Error> {
        let Read::Modular { files, own, .. } = self.0 else { return Ok(None) };
        let checked: Statements = own.iter().filter(|s| !(matches!(s.what(), Some(S::Clause)) && !s.has_body())).collect();
        let reads_core = files.first().is_some_and(|(path, _, _)| path.ends_with("core.rerail"));
        check_program_names(&checked, reads_core)?;
        scoped.check_closed(&files, &own)?;
        let own: Statements = own.into_iter().filter(|s| !is_include(s)).collect();
        let extra_edits = if own.iter().any(|s| s.has_edits()) {
            lower::edits::rules_of_statements(files.iter().flat_map(|(_, _, f)| f.iter()))
        } else {
            Default::default()
        };
        // Its rules written as a version in the walk (decision 0377 step 3).
        let linked = lower::link_seeded_parts(lower::lower_module_seeded_written_with_edits(own, &scoped.seeds, &extra_edits)?, &scoped.seeds)?;
        let version = link_seeded_version(linked, scoped, core_names(), library)?;
        // A text that adds to library relations asks of the library (decision 0089 §3): its request's cone, the library
        // relations that read what it adds, and the helpers they read, are copied from the linked library, made once
        // (decision 0246 §2: a cone is made at link time). The run's `own_part` then holds them as the request.
        let declared = scoped.declared(&files);
        // A fact adds as a rule does (`lit_repr_threshold(16384).`): left out, the library's readers read the library's
        // relation without it, and found nothing in a pack (PR #508's 363b91c0b, t47).
        let asked: BTreeSet<String> = version
            .rules()
            .map(|r| version.rel_name(r.head().rel()).to_owned())
            .chain(super::program_image::fields::ProgramFields::fact_names(&*version))
            .filter(|h| declared.contains(h) && !core_names().contains(h))
            .collect();
        Ok(Some(Own { version, asked, declared }))
    }

    /// The text's own program as its walk writes it (`lower::lower_module_seeded_written`) and its link leaves it: a
    /// test's view of decision 0377 step 3.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn own_written(self, scoped: &Scoped) -> Result<std::sync::Arc<super::program_image::Version>, Error> {
        let Read::Modular { own, .. } = self.0 else { return Err(Error::Syntax("not a modular text".to_owned())) };
        let own: Statements = own.into_iter().filter(|s| !is_include(s)).collect();
        Ok(lower::link_seeded_parts(lower::lower_module_seeded_written(own, &scoped.seeds)?, &scoped.seeds)?.own.version)
    }

    /// The text's own program, lowered as a module against the library's modules its includes reach and linked in
    /// their scope (`lower::link_in`, decision 0246 §2), without lowering the library's declarations again. A text
    /// that asks of the library has its request's part copied from the linked library (`with_cone_version`). `None`
    /// for a text that includes nothing. `store` holds it as a program image (decision 0246 §6) under its text `src`
    /// and its scope's keys: a store that holds it hands it on unread (decision 0281's path, step 7a-2); else the
    /// text is lowered, and its image kept.
    /// `found`: the image as the caller read it already (`images::read_images`, its lease renewed there), or `None` to
    /// read it here.
    pub fn lower_in_version(self, src: &str, library: &Library, scoped: &Scoped, store: Option<&crate::content_store::ContentStore>, found: Option<Option<images::ImageFound>>) -> Result<Option<std::sync::Arc<super::program_image::Version>>, Error> {
        if !matches!(self.0, Read::Modular { .. }) {
            return Ok(None);
        }
        let key = {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "a program's image key".into());
            program_key(src, &scoped.keys)
        };
        let read_here = found.is_none();
        let found = match found {
            Some(found) => found,
            None => {
                let _s = crate::code_rule_dsl::logic::profile::span(|| "a program's image, from the store".into());
                images::read_image(store, key)
            }
        };
        // Read where it is held (decision 0464): the bundle's mapping, a segment's, or its row loaded at 16 bytes.
        if let Some((bytes, id)) = found
            && let Ok(version) = super::program_image::Version::open_shared(bytes)
        {
            if read_here && let (Some(store), Some(id)) = (store, id) {
                renew_image(store, id);
            }
            crate::code_rule_dsl::prof::count("rr.program_image_read", 1);
            return Ok(Some(version));
        }
        let Some(version) = self.lowered_in_version(library, scoped)? else { return Ok(None) };
        let version = if version.base_bytes().is_some() {
            version
        } else {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "a program's version folded".into());
            version.fold().map_err(Error::Syntax)?
        };
        let _s = crate::code_rule_dsl::logic::profile::span(|| "a program's image kept".into());
        if keep_image(store, "a program image", key, version.own_image().filter(|_| version.base_bytes().is_some()).expect("a folded version is a base").clone()) {
            crate::code_rule_dsl::prof::count("rr.program_image_written", 1);
        }
        Ok(Some(version))
    }

    /// The text's program as a version, as `parse_version` (`clauses`) or `parse_own_version` reads it.
    pub fn lower_version(self, clauses: bool) -> Result<std::sync::Arc<super::program_image::Version>, Error> {
        let (files, own, plan) = match self.0 {
            Read::Plain(statements) => return lower_statements_version(statements),
            Read::Modular { files, own, plan } => (files, own, plan),
        };
        // The text's own rules and declarations; its facts may be the runner's (`env`, decision 0089 §1).
        let checked: Statements = own.iter().filter(|s| !(matches!(s.what(), Some(S::Clause)) && !s.has_body())).collect();
        // `core.rerail`'s names, unless the text is in T's shape and reads no `core.rerail` (`resolve`).
        let reads_core = files.first().is_some_and(|(path, _, _)| path.ends_with("core.rerail"));
        check_program_names(&checked, reads_core)?;
        closed_program(&files, &own)?;
        // Its library linked from its modules' images, and its own text lowered as one more module against them
        // (decision 0639): the walk over the library's clauses is each module's, made once.
        if clauses && !plan.is_empty() {
            return linked_from_plan(&plan, &files, own);
        }
        // Lowering reads one kind of clause statically: a kind set's (`fscope("module")`, `lfscope(k) :- fscope(k)`),
        // whose relation has one column. Those are kept; the rest are the run's. Only what is kept is copied.
        let all: Statements = files.iter().flat_map(|(_, _, f)| f.iter()).collect();
        let unary: std::collections::BTreeSet<String> = if clauses {
            Default::default()
        } else {
            all.iter()
                .filter(|s| matches!(s.what(), Some(S::Decl(_))))
                .filter_map(|s| {
                    let (t, n) = s.tape();
                    t.decl(n).ok().filter(|(_, cols, _)| cols.len() == 1).map(|(name, _, _)| name)
                })
                .collect()
        };
        // A rule's join shapes (`.shape` after it) are kept with it.
        let mut rule_kept = true;
        let kept = |s: &Stmt| match s.what() {
            Some(S::Include(_)) => false,
            Some(S::Clause) => {
                rule_kept = clauses || s.heads().iter().all(|h| unary.contains(*h));
                rule_kept
            }
            Some(S::Setting { key: "shape", .. }) => rule_kept,
            _ => true,
        };
        let mut statements: Statements = all.into_iter().filter(kept).collect();
        statements.extend(own);
        lower_statements_version(statements)
    }
}

/// A program text's library modules (decision 0089): the files its `#include`s name, as `parse_version` reads them, and
/// what the text itself declares and derives. `None` for a text that includes nothing (a printed program).
#[derive(Clone, Debug)]
pub struct Modules {
    /// Each library file, includes first: its canonical path, its bytes' digest and the relations it declares.
    pub files: Vec<(PathBuf, [u8; 32], std::collections::BTreeSet<String>)>,
    /// The relations the text's own clauses derive or state facts of.
    pub heads: std::collections::BTreeSet<String>,
    /// The relations the text itself declares.
    pub declared: std::collections::BTreeSet<String>,
}

pub fn modules(src: &str) -> Result<Option<Modules>, Error> {
    Ok(read_text(src)?.modules())
}

/// A modular text's plan and its own statements, its includes left out, as `Text::lower_version` links them (decision
/// 0639): `None` for a text that includes nothing.
#[cfg(any(test, feature = "test-hooks"))]
pub fn text_plan(src: &str) -> Result<Option<(Vec<PlannedModule>, Statements)>, Error> {
    let Read::Modular { own, plan, .. } = read_text(src)?.0 else { return Ok(None) };
    Ok(Some((plan, own.into_iter().filter(|s| !is_include(s)).collect())))
}

/// `modules` of many texts, in their order: every text's include graph derived by one run of phase 0 first, as a
/// corpus run reads its programs (`phase0::graphs`), not one nested run a text; then the texts read on the pool, each
/// finding its graph kept. A text that does not read gives its error in its place.
pub fn modules_of(srcs: &[&str]) -> Vec<Result<Option<Modules>, Error>> {
    use rayon::prelude::*;
    let seeds: Vec<_> = srcs.iter().filter_map(|src| read_seed(src).ok()?.seed).collect();
    if !seeds.is_empty() {
        // An error is left to the read that meets it, which reports it in its text's place.
        let _ = super::plan::corpus::phase0::graphs(&seeds);
    }
    // The caller's context on each job's thread (its observer and store, a test's own), as the corpus's reads carry it.
    let carry = super::run_state::Carry::here();
    super::profile::on_cores(|| {
        srcs.par_iter().carried()
            .map(|src| {
                let _in = carry.enter();
                modules(src)
            })
            .collect()
    })
}

/// A run's library (decision 0089): its modules, each with its files (canonical paths), and the program linked from
/// them. A program that asks nothing of the library is lowered against the modules its includes reach
/// (`Text::lower_in`), and the run holds the linked program once.
pub struct Library {
    pub modules: Vec<lower::Module>,
    pub files: Vec<Vec<PathBuf>>,
    /// Each module's key in the store (`module_key`).
    pub keys: Vec<crate::content_store::HashKey>,
    /// The linked library, as its image read from the store or made once (decision 0281's path, step 7a-2).
    pub version: std::sync::Arc<super::program_image::Version>,
    /// Its columns' spans (`lower::span_columns`), made when a program lowered in its scope first reads them (`spans`).
    spans: std::sync::OnceLock<std::sync::Arc<lower::SpanColumns>>,
    /// Its kind-set map and SHA-256 hash (`lowering_tail::KindSets`), computed once across all programs in its scope.
    kindsets: std::sync::OnceLock<std::sync::Arc<(std::collections::BTreeMap<String, Vec<String>>, [u8; 32])>>,
}

impl Text {
    /// The library files a modular text includes, as `Library::scope` reads them; `None` for a plain one.
    pub fn files(&self) -> Option<Vec<PathBuf>> {
        match &self.0 {
            Read::Modular { files, .. } => Some(files.iter().map(|(p, _, _)| p.clone()).collect()),
            Read::Plain(_) => None,
        }
    }
}

/// A scope of a library, seeded once for every program lowered in it (`Text::lower_in`): its modules' keys.
pub struct Scoped {
    pub keys: Vec<crate::content_store::HashKey>,
    seeds: lower::Seeds,
    /// The scope's program as a version (its seeds' header), made once: each program lowered in the scope starts from
    /// it (`link_seeded_version`).
    version: std::sync::OnceLock<std::sync::Arc<super::program_image::Version>>,
    /// Precomputed closed-heads table over the scope's library files, made once across all programs in the scope.
    open: std::sync::OnceLock<std::collections::HashMap<String, (PathBuf, bool)>>,
    /// Precomputed set of all relations declared or violated in the scope's library files, made once per scope.
    declared: std::sync::OnceLock<BTreeSet<String>>,
}

impl Scoped {
    /// The scope's program as a version, made on first use.
    fn version(&self) -> Result<std::sync::Arc<super::program_image::Version>, Error> {
        if let Some(v) = self.version.get() {
            return Ok(std::sync::Arc::clone(v));
        }
        let v = self.seeds.version()?;
        Ok(std::sync::Arc::clone(self.version.get_or_init(|| v)))
    }

    fn check_closed(&self, files: &SharedFiles, own: &Statements) -> Result<(), Error> {
        let open = self.open.get_or_init(|| {
            let mut m = std::collections::HashMap::new();
            for (path, _, file) in files {
                for (rel, ext) in declared_in(file) {
                    m.entry(rel).or_insert((path.clone(), ext));
                }
            }
            m
        });
        closed_heads_owned("the program", own, open)
    }

    fn declared(&self, files: &SharedFiles) -> &BTreeSet<String> {
        self.declared.get_or_init(|| {
            files
                .iter()
                .flat_map(|(_, _, f)| f.iter())
                .filter_map(|s| match s.what()? {
                    S::Decl(name) | S::Violation(name) => Some(name.to_owned()),
                    _ => None,
                })
                .collect()
        })
    }

    /// The alias a program of text `src` lowered in this scope is kept under as its image.
    pub fn program_image(&self, src: &str) -> crate::content_store::HashKey {
        program_key(src, &self.keys)
    }
}

impl Library {
    fn of(modules: Vec<lower::Module>, files: Vec<Vec<PathBuf>>, keys: Vec<crate::content_store::HashKey>, version: std::sync::Arc<super::program_image::Version>) -> Self {
        Library { modules, files, keys, version, spans: Default::default(), kindsets: Default::default() }
    }

    /// Its kind-set map and SHA-256 hash, cached once for `lowering_tail::KindSets` across all programs in its scope.
    pub fn kindsets(&self) -> std::sync::Arc<(std::collections::BTreeMap<String, Vec<String>>, [u8; 32])> {
        std::sync::Arc::clone(self.kindsets.get_or_init(|| {
            let map = self.version.kindset_map().unwrap_or_default();
            let shown = format!("{map:?}");
            let hash = crate::content_store::HashKey::sha256(shown.as_bytes()).sha256_bytes().unwrap_or_default();
            std::sync::Arc::new((map, hash))
        }))
    }

    /// Its columns' spans, which a program lowered in its scope reads of the library relations it does not derive
    /// (`lowering_tail::SpanPatterns`, PR #508's 4146acbd9). Made once; a library whose rules the analysis refuses
    /// gives none.
    pub fn spans(&self) -> std::sync::Arc<lower::SpanColumns> {
        std::sync::Arc::clone(self.spans.get_or_init(|| {
            let columns = super::plan::corpus::preparation::lowering_tail::with_span_program(&self.version, None, lower::span_columns);
            std::sync::Arc::new(columns.ok().and_then(Result::ok).unwrap_or_default())
        }))
    }

    /// The aliases the library's images are kept under: each module's, and the linked library's.
    pub fn image_keys(&self) -> Vec<crate::content_store::HashKey> {
        if self.modules.is_empty() {
            return Vec::new();
        }
        self.keys.iter().copied().chain([linked_key(&self.keys)]).collect()
    }

    /// The scope of a program whose library files are `files`, seeded.
    pub fn scoped(&self, files: &[PathBuf]) -> Scoped {
        let (scope, keys) = self.scope(files);
        Scoped { keys, seeds: lower::seeds(&scope), version: Default::default(), open: Default::default(), declared: Default::default() }
    }

    /// The modules a program whose library files are `files` reads: those all of whose files it includes, in order,
    /// with their keys.
    /// Both lists spelled once (`one_spelling`): a pack's table beside the library is `lib/../packs/…` as phase 0
    /// plans it and `packs/…` in a run's canonical list, and spelled two ways it was in no program's scope.
    pub fn scope(&self, files: &[PathBuf]) -> (Vec<&lower::Module>, Vec<crate::content_store::HashKey>) {
        let files: BTreeSet<PathBuf> = files.iter().map(|f| one_spelling(f)).collect();
        self.modules.iter().zip(&self.files).zip(&self.keys).filter(|((_, fs), _)| fs.iter().all(|f| files.contains(f))).map(|((m, _), k)| (m, *k)).unzip()
    }
}

/// `path` spelled once: its `.` and `..` taken out by its text, as the library's directory is canonical and only an
/// include's own `..` is left (`lib/../packs/…` is `packs/…`). A relative path is as written.
pub fn one_spelling(path: &Path) -> PathBuf {
    use std::path::Component;
    if !path.is_absolute() || !path.components().any(|c| matches!(c, Component::CurDir | Component::ParentDir)) {
        return path.to_path_buf();
    }
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    out
}

/// The library files `paths` (canonical, includes first, as `Modules::files` lists them) as one program, lowered
/// once for every program of a run that includes them (decision 0089). Kept for the process by the files' digests.
pub fn lower_library(paths: &[PathBuf], store: Option<&crate::content_store::ContentStore>) -> Result<std::sync::Arc<Library>, Error> {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock};
    #[derive(Default)]
    struct Libraries(Mutex<HashMap<Vec<(PathBuf, [u8; 32])>, Arc<Library>>>);
    let mut files = Vec::new();
    let mut key = Vec::new();
    for path in paths {
        let (statements, file) = read(path)?;
        key.push((path.clone(), file.sha256.unwrap_or_default()));
        files.push((path.clone(), statements.into_iter().filter(|s| !is_include(s)).collect()));
    }
    let cache_held = crate::code_rule_dsl::logic::profile::shared::<Libraries>();
    let cache = &cache_held.0;
    if let Some(library) = cache.lock().expect("the lowered libraries").get(&key) {
        crate::code_rule_dsl::prof::count("rr.library_reused", 1);
        return Ok(Arc::clone(library));
    }
    check_names(&files, false)?;
    let library = if std::env::var("RERAIL_LIBRARY_LOWERING").is_ok_and(|v| v == "whole") {
        let version = lower_statements_version(files.into_iter().flat_map(|(_, statements): (PathBuf, Statements)| statements).collect())?;
        Library::of(Vec::new(), Vec::new(), Vec::new(), version)
    } else {
        let (modules, members, keys) = library_modules_planned(paths)?;
        // The linked library is an image too (decision 0246 §2, §6), under its modules' keys: a store that holds it
        // reads it, and the whole-program half does not run again.
        let key = linked_key(&keys);
        // Read as its version, with no tree decoded (decision 0281's path, step 7a-2).
        let stored = images::read_image(store, key).and_then(|(bytes, id)| {
            let version = super::program_image::Version::open_shared(bytes).ok()?;
            if let (Some(store), Some(id)) = (store, id) {
                renew_image(store, id);
            }
            crate::code_rule_dsl::prof::count("rr.linked_library_read", 1);
            Some(version)
        });
        // Its declared kind sets are relations its includers may read (`lower::keep_declared_kind_sets`), whether
        // its image was kept before this or not.
        match stored {
            Some(version) => {
                let version = lower::keep_declared_kind_sets(&version, &modules)?;
                Library::of(modules, members, keys, version)
            }
            None => {
                // Linked on versions (decision 0377): the modules' rules are never a tree.
                let version = link_library_versions(modules.iter().map(lower::Module::clone).collect())?;
                let version = if version.base_bytes().is_some() { version } else { version.fold().map_err(Error::Syntax)? };
                let _s = crate::code_rule_dsl::logic::profile::span(|| "a linked library's image kept, its kind sets".into());
                if keep_image(store, "a linked library's image", key, version.own_image().filter(|_| version.base_bytes().is_some()).expect("a folded version is a base").clone()) {
                    crate::code_rule_dsl::prof::count("rr.linked_library_written", 1);
                }
                let version = lower::keep_declared_kind_sets(&version, &modules)?;
                Library::of(modules, members, keys, version)
            }
        }
    };
    let library = Arc::new(library);
    let mut kept = cache.lock().expect("the lowered libraries");
    if kept.len() >= 8 {
        kept.clear();
    }
    kept.insert(key, Arc::clone(&library));
    Ok(library)
}

/// Library files `paths` (canonical) as their modules, in link order (`library_modules_planned`), to be linked
/// (`link_library_versions`). A module is a file, or files that include each other (`python/names.rerail` and
/// `python/imports.rerail`: one unit, read together); `core.rerail` is in every other file's scope, as
/// `parse_version` reads a file with it first. `RERAIL_LIBRARY_LOWERING=whole` lowers them as one (`lower_library`),
/// to compare.
pub fn library_modules(paths: &[PathBuf]) -> Result<Vec<lower::Module>, Error> {
    Ok(library_modules_planned(paths)?.0)
}

/// The relations `statements` declare, and whether each is declared `extensible` (decision 0263).
fn declared_in(statements: &Statements) -> impl Iterator<Item = (String, bool)> + '_ {
    statements.iter().filter(|s| matches!(s.what(), Some(S::Decl(_)))).filter_map(|s| {
        let (t, n) = s.tape();
        let (name, _, tail) = t.decl(n).ok()?;
        Some((name, tail.iter().any(|w| w == "extensible")))
    })
}

/// A library's relations are closed (decision 0263): a file adds no rules or facts to a relation another file
/// declares, unless that declaration says `extensible`. `open`: the relations of the files `file` includes, with the
/// file declaring each and whether it is extensible.
fn closed_heads(file: &str, statements: &Statements, open: &std::collections::HashMap<String, (&Path, bool)>) -> Result<(), Error> {
    let own: BTreeSet<String> = declared_in(statements).map(|(n, _)| n).collect();
    // A relation `core.rerail` declares that one library file derives (`DERIVED_BY`, decision 0483:
    // `python/references.rerail`'s `reference_edge`) is that file's to derive, as `check_names` allows it.
    // Such a relation is `extensible` too (its table stated empty where nothing states it, decision 0677), but only
    // the files DERIVED_BY names derive it.
    let derives = |h: &str| DERIVED_BY.iter().any(|(rel, by)| *rel == h && library().join(by).canonical().is_ok_and(|by| by == Path::new(file)));
    let derived_by = |h: &str| DERIVED_BY.iter().any(|(rel, _)| *rel == h);
    for s in statements {
        for h in s.heads().into_iter().filter(|h| !own.contains(*h) && !derives(h)) {
            if let Some((home, extensible)) = open.get(h)
                && (!extensible || derived_by(h))
            {
                let why = if *extensible { "and derived only by the files `rr::DERIVED_BY` names (decision 0483)" } else { "and not `extensible`: a file that includes it adds no rules or facts to it (decision 0263)" };
                return Err(Error::Syntax(format!("{file}:{}: `{h}` is declared in {}, {why}", s.line(), home.display())));
            }
        }
    }
    Ok(())
}

fn closed_heads_owned(file: &str, statements: &Statements, open: &std::collections::HashMap<String, (PathBuf, bool)>) -> Result<(), Error> {
    let own: BTreeSet<String> = declared_in(statements).map(|(n, _)| n).collect();
    let derives = |h: &str| DERIVED_BY.iter().any(|(rel, by)| *rel == h && library().join(by).canonical().is_ok_and(|by| by == Path::new(file)));
    let derived_by = |h: &str| DERIVED_BY.iter().any(|(rel, _)| *rel == h);
    for s in statements {
        for h in s.heads().into_iter().filter(|h| !own.contains(*h) && !derives(h)) {
            if let Some((home, extensible)) = open.get(h)
                && (!extensible || derived_by(h))
            {
                let why = if *extensible { "and derived only by the files `rr::DERIVED_BY` names (decision 0483)" } else { "and not `extensible`: a file that includes it adds no rules or facts to it (decision 0263)" };
                return Err(Error::Syntax(format!("{file}:{}: `{h}` is declared in {}, {why}", s.line(), home.display())));
            }
        }
    }
    Ok(())
}

/// `closed_heads` for a program's own statements, over every library file it includes.
fn closed_program(files: &SharedFiles, own: &Statements) -> Result<(), Error> {
    let mut open = std::collections::HashMap::new();
    for (path, _, file) in files {
        for (rel, ext) in declared_in(file) {
            open.entry(rel).or_insert((path.as_path(), ext));
        }
    }
    closed_heads("the program", own, &open)
}

/// Library files `paths` (canonical) as modules, as phase 0 plans them over the files as seeds (decision 0639 §1,
/// a library or phase file seed is a module of its own), in link order, with each module's files and its key in the
/// image store; each read from its image, or lowered where phase 0 could not lower it, to give its error.
#[allow(clippy::type_complexity)]
pub fn library_modules_planned(paths: &[PathBuf]) -> Result<(Vec<lower::Module>, Vec<Vec<PathBuf>>, Vec<crate::content_store::HashKey>), Error> {
    let _span = crate::code_rule_dsl::logic::profile::span(|| format!("the library's modules, as phase 0 plans them ({} files)", paths.len()));
    let plan = planned_library(paths)?;
    let mut modules = Vec::with_capacity(plan.len());
    let mut files = Vec::with_capacity(plan.len());
    let mut keys = Vec::with_capacity(plan.len());
    for m in &plan {
        modules.push(m.module()?);
        // Spelled once, as `Library::scope` compares them.
        files.push(m.files.lines().map(|f| one_spelling(Path::new(f))).collect());
        keys.push(planned_key(&m.key).ok_or_else(|| Error::Syntax(format!("{}: no module key", m.key)))?);
    }
    Ok((modules, files, keys))
}

/// Phase 0's plan of library files `paths`, as seeds (a library or phase file is a module of its own): the modules of
/// every file's graph, each once, in link order (by rank, then by name).
pub fn planned_library(paths: &[PathBuf]) -> Result<Vec<PlannedModule>, Error> {
    use super::plan::corpus::phase0;
    // Each a module: a file outside the library and the phase programs as the text that includes it (`module_seed`).
    let dirs = phase0::Dirs::here();
    let seeds: Vec<phase0::Seed> = paths.iter().map(|p| p.canonical().unwrap_or_else(|_| p.clone())).map(|p| match &dirs {
        Some(dirs) => dirs.module_seed(p),
        None => phase0::Seed::File(p),
    }).collect();
    let graphs = phase0::graphs(&seeds).map_err(|e| Error::Syntax(format!("phase 0's plan of the library: {e}")))?;
    let mut whole = phase0::Graph::default();
    for g in &graphs {
        whole.digests.extend(g.digests.iter().map(|(p, d)| (p.clone(), *d)));
        whole.plan.extend(g.plan.iter().map(|(m, r)| (m.clone(), r.clone())));
    }
    plan_of(&whole)
}

/// Where the run's rule images are kept (decision 0264): the engine build's store, shared by every project
/// (`RERAIL_IMAGE_STORE`: a path, or `project` for the run's own store); a test's own store under test. `images_store`
/// opens it.
enum Where {
    Project,
    Path(std::path::PathBuf),
}

fn where_kept() -> Where {
    if cfg!(any(test, feature = "test-hooks")) {
        return Where::Project;
    }
    match std::env::var("RERAIL_IMAGE_STORE") {
        Ok(v) if v == "project" => Where::Project,
        Ok(v) => Where::Path(std::path::PathBuf::from(v)),
        Err(_) => Where::Path(crate::code_rule_dsl::logic::plan::corpus::build_store("rerail-images", None)),
    }
}

/// The path of the store `images_store` opens, found without opening it: the run's own store's (`tape_cache_path`),
/// or the images' own. A caller that keeps an image once a store (phase 0's graphs) names the store by it.
pub fn image_store_path() -> Option<std::path::PathBuf> {
    match where_kept() {
        Where::Project => crate::code_rule_dsl::logic::plan::corpus::tape_cache_path(),
        Where::Path(path) => Some(path),
    }
}

/// The store the run's rule images are kept in, where `where_kept` says (decision 0264). `image_store` reads
/// it, unless `RERAIL_MODULE_IMAGES=off`.
fn images_store() -> Option<std::sync::Arc<crate::content_store::ContentStore>> {
    match where_kept() {
        Where::Project => crate::code_rule_dsl::logic::plan::corpus::phases::reading_store(),
        Where::Path(path) => crate::content_store::ContentStore::open_images(&path).ok().map(std::sync::Arc::new),
    }
}

pub fn image_store() -> Option<std::sync::Arc<crate::content_store::ContentStore>> {
    if super::plan::corpus::keeps_store() && std::env::var("RERAIL_MODULE_IMAGES").map_or(true, |v| v != "off") { held_image_store(images_store) } else { None }
}

/// The image store a run opened, held while the run's call runs (`HoldImages`, one of the run's own values, decision
/// 0442): opened at each ask, it was opened and closed once a program text (phase 0's graphs, a text's header, its
/// guests' asks), and each close of its last connection made SQLite delete and make again its write-ahead log (1.9 s
/// of a 90 s run). Outside a run's call, opened at each ask. Held past the call, a test's store stayed open after its
/// run (`a_tests_store_is_a_copy_of_the_template_and_goes_with_its_test`).
#[derive(Default)]
struct HeldImageStore {
    store: std::sync::Mutex<Option<Option<std::sync::Arc<crate::content_store::ContentStore>>>>,
    calls: std::sync::atomic::AtomicUsize,
}

pub fn held_image_store(open: impl FnOnce() -> Option<std::sync::Arc<crate::content_store::ContentStore>>) -> Option<std::sync::Arc<crate::content_store::ContentStore>> {
    if crate::code_rule_dsl::logic::profile::run_own().is_none() {
        return open();
    }
    let held = crate::code_rule_dsl::logic::profile::local::<HeldImageStore>();
    if held.calls.load(std::sync::atomic::Ordering::Acquire) == 0 {
        return open();
    }
    held.store.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get_or_insert_with(open).clone()
}

/// The image store held while a run's call runs (`held_image_store`): the outermost call's guard lets it go.
pub struct HoldImages(Option<std::sync::Arc<HeldImageStore>>);

impl HoldImages {
    pub fn enter() -> HoldImages {
        if crate::code_rule_dsl::logic::profile::run_own().is_none() {
            return HoldImages(None);
        }
        let held = crate::code_rule_dsl::logic::profile::local::<HeldImageStore>();
        held.calls.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        HoldImages(Some(held))
    }
}

impl Drop for HoldImages {
    fn drop(&mut self) {
        if let Some(held) = &self.0
            && held.calls.fetch_sub(1, std::sync::atomic::Ordering::AcqRel) == 1
        {
            held.store.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
        }
    }
}

/// How long a module's or program's image stays in the store after the last run that read or wrote it
/// (`keep_image`): collection keeps a source while a pin's lease runs, as it keeps the combined program's entry before
/// a run names it (`combined::record_version`). Naming the images in the run's record is decision 0246 §6's.
const IMAGE_LEASE_SECS: i64 = 7 * 24 * 3600;

/// The owner of the images' pins.
const IMAGE_OWNER: &str = "rr images (decision 0246)";

fn image_lease() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64) + IMAGE_LEASE_SECS
}

/// Phase 0's request of a module's lowering (`bootstrap.rerail`'s `p0_lower_req`, decision 0639 §3), and its answer.
pub const LOWER_REQUEST: &str = "p0_lower_req";
/// The file system's request of a rule file's interface digest (`interface_digest`), and its answer: `core.rerail`'s
/// `file_interface(path, d)`, which phase 0's keys read (decision 0639 §4).
pub const INTERFACE_REQUEST: &str = "rr_interface_req";
pub const INTERFACE: &str = "file_interface";

/// The digest of a rule file's interface (decision 0639 §4): its statements as written, in order, but its rules with
/// a body and its includes. A module lowers to the same image against its scope's interfaces (T9), so its key names
/// its scope's files by this: an edit of a rule's body in its scope lowers it again no more.
pub fn interface_digest(path: &Path) -> Option<String> {
    use sha2::Digest as _;
    let (statements, _) = read(path).ok()?;
    let mut h = sha2::Sha256::new();
    for s in statements.iter().filter(|s| !s.has_body() && !is_include(s)) {
        h.update((s.text().len() as u64).to_le_bytes());
        h.update(s.text().as_bytes());
    }
    Some(rerail_prof::code_rule_dsl::prof::lower_hex(&h.finalize()[..]))
}
pub const LOWERED: &str = "p0_module_lowered";

/// The modules this process lowered or read for phase 0's plan, by the store they are kept in and their key, each with
/// its image's digest: the store's writer keeps an image behind the run, so the module a request made is read here
/// until the store holds it, and a module read once is decoded once.
#[derive(Default)]
struct PlannedModules(std::sync::Mutex<std::collections::HashMap<(Option<PathBuf>, crate::content_store::HashKey), (lower::Module, String, bool)>>);

/// How many libraries' unions this process made for the store the run reads (`linked_from_plan`).
#[cfg(any(test, feature = "test-hooks"))]
pub fn library_unions_made() -> usize {
    let at = image_store_path();
    crate::code_rule_dsl::logic::profile::shared::<LinkedLibraries>().0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).keys().filter(|(p, _)| *p == at).count()
}

/// Whether phase 0 lowered the module of plan key `key` in this process for the store the run reads
/// (`lower_planned_module`), not read: by its key, so tests that run beside it lower their own modules unseen.
#[cfg(any(test, feature = "test-hooks"))]
pub fn planned_module_made(key: &str) -> bool {
    let Some(k) = planned_key(key) else { return false };
    crate::code_rule_dsl::logic::profile::shared::<PlannedModules>().0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(&(image_store_path(), k)).is_some_and(|(_, _, made)| *made)
}

/// The plan keys' aliases (`planned_key`) of the modules phase 0 lowered in this process for the store the run reads,
/// so far: a test takes them before a step and counts what the step lowered since (the template, made in the test's
/// process when the build is new, lowers every module first).
#[cfg(any(test, feature = "test-hooks"))]
pub fn planned_modules_made() -> std::collections::HashSet<crate::content_store::HashKey> {
    let at = image_store_path();
    crate::code_rule_dsl::logic::profile::shared::<PlannedModules>().0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().filter(|((p, _), (_, _, made))| *p == at && *made).map(|((_, k), _)| *k).collect()
}

/// A plan's key (`p0_module_key`, 64 hex digits, which names the engine's build) as the store's alias, with the
/// image's format and the switches that change lowering (`switched`).
pub fn planned_key(key: &str) -> Option<crate::content_store::HashKey> {
    if key.len() != 64 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut bytes = format!("rerail module image v5 (helpers named by content) {}\0", super::program_image::FORMAT).into_bytes();
    switched(&mut bytes);
    bytes.push(0);
    bytes.extend_from_slice(key.as_bytes());
    Some(crate::content_store::HashKey::sha256(&bytes))
}

fn image_digest(bytes: &[u8]) -> String {
    use sha2::Digest as _;
    rerail_prof::code_rule_dsl::prof::lower_hex(&sha2::Sha256::digest(bytes)[..])
}

/// A tail key (`p0_tail_key`, 64 hex digits) as the store's alias: `planned_key`'s, of a module's tail.
pub fn planned_tail_key(tail: &str) -> Option<crate::content_store::HashKey> {
    let mut bytes = b"rerail module tail (decision 0639, 6a)\0".to_vec();
    bytes.extend_from_slice(&planned_key(tail)?.sha256_bytes().unwrap_or_default());
    Some(crate::content_store::HashKey::sha256(&bytes))
}

/// The module kept under alias `k` (a plan key's or a tail key's), with its image's digest, as this process made or
/// read it for the store the run reads, else the shipped bundle's, else as the store kept it where `images_ahead` found
/// it before the run: read in its segment, decoded, and held for the process. No statement: what phase 0's answers
/// read inside the waves (decision 0104).
fn made_module(k: crate::content_store::HashKey) -> Option<(lower::Module, String)> {
    let held = crate::code_rule_dsl::logic::profile::shared::<PlannedModules>();
    let at = image_store_path();
    if let Some((m, d, _)) = held.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(&(at.clone(), k)) {
        return Some((m.clone(), d.clone()));
    }
    let bytes: super::program_image::SharedBytes = match images::shipped_image(k) {
        Some(b) => b,
        None => {
            let (store, place) = {
                let ahead = crate::code_rule_dsl::logic::profile::shared::<ImagesAhead>();
                let ahead = ahead.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                let (store, found) = ahead.get(&at)?;
                (std::sync::Arc::clone(store), *found.get(&k)?)
            };
            let b = store.source_at(&place)?;
            renew_image_leased(&store, place.source, Some(place.lease_until));
            std::sync::Arc::new(b)
        }
    };
    let digest = image_digest((*bytes).as_ref());
    let m = module_image::decode(bytes).ok()?;
    crate::code_rule_dsl::prof::count("rr.module_image_read", 1);
    held.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert((at, k), (m.clone(), digest.clone(), false));
    Some((m, digest))
}

type ImagesAheadEntry = (
    std::sync::Arc<crate::content_store::ContentStore>,
    std::sync::Arc<std::collections::HashMap<crate::content_store::HashKey, crate::content_store::SourcePlace>>,
);

/// The image store's module images as a run of phase 0 found them before its first wave (`images_ahead`), by the
/// store's path: each image's alias, with where it lies in its segment and its lease.
#[derive(Default)]
struct ImagesAhead(std::sync::Mutex<std::collections::HashMap<Option<PathBuf>, ImagesAheadEntry>>);

/// Keeps `images_ahead()`'s entry in [`ImagesAhead`] only for the duration of the `phase0::derive` call so a long-lived
/// worker process does not pin an open `Arc<ContentStore>` handle to `rerail-images` forever.
pub struct ImagesAheadGuard {
    held: std::sync::Arc<ImagesAhead>,
    path: Option<PathBuf>,
    prev: Option<ImagesAheadEntry>,
}

impl Drop for ImagesAheadGuard {
    fn drop(&mut self) {
        let mut map = self.held.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        match self.prev.take() {
            Some(prev) => {
                map.insert(self.path.clone(), prev);
            }
            None => {
                map.remove(&self.path);
            }
        }
    }
}

/// Before phase 0's first wave (decision 0104: one read before it), the images its store keeps, by alias: its waves'
/// answers to `p0_lower_req` (`lower_planned_module`) read a module kept there in its segment, with no statement,
/// rather than lower it again. Without it, a process that had not made a module itself lowered every module of its
/// plan, though its store (a test's, copied from the template; a project's, from an earlier process) held them all.
pub fn images_ahead() -> Option<ImagesAheadGuard> {
    let store = image_store()?;
    let found = store.pinned_sources_by_alias(IMAGE_OWNER).ok()?;
    let held = crate::code_rule_dsl::logic::profile::shared::<ImagesAhead>();
    let path = image_store_path();
    let prev = held.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(path.clone(), (store, std::sync::Arc::new(found)));
    Some(ImagesAheadGuard { held, path, prev })
}

/// The module of plan key `key`, with its image's digest: made or read in this process, else read from the image
/// store (`image_store`) and decoded. `None` where no store holds it.
fn planned_module(key: &str) -> Option<(lower::Module, String)> {
    held_module(planned_key(key)?)
}

/// The module whose image is kept under alias `k` (a plan key's or a tail key's), as `planned_module` reads it.
fn held_module(k: crate::content_store::HashKey) -> Option<(lower::Module, String)> {
    if let Some(found) = made_module(k) {
        return Some(found);
    }
    let held = crate::code_rule_dsl::logic::profile::shared::<PlannedModules>();
    let at = (image_store_path(), k);
    let store = image_store();
    let (bytes, id) = images::read_image(store.as_deref(), k)?;
    if let (Some(store), Some(id)) = (store.as_deref(), id) {
        renew_image(store, id);
    }
    let digest = image_digest((*bytes).as_ref());
    let m = module_image::decode(bytes).ok()?;
    crate::code_rule_dsl::prof::count("rr.module_image_read", 1);
    held.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(at, (m.clone(), digest.clone(), false));
    Some((m, digest))
}

/// The modules of plan keys `keys` that the image store (or the shipped bundle) holds and this process does not, read
/// in one read of the store and decoded, so that phase 0's run, which answers its lowering requests inside its waves
/// and reads no store there, finds them held (`lower_planned_module`). Read before the run's first wave (decision
/// 0104); a key no store holds is left for the run to lower.
pub fn hold_planned_modules(keys: &[String]) {
    let held = crate::code_rule_dsl::logic::profile::shared::<PlannedModules>();
    let at = image_store_path();
    let mut asked: Vec<crate::content_store::HashKey> = {
        let map = held.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        keys.iter().filter_map(|k| planned_key(k)).filter(|k| !map.contains_key(&(at.clone(), *k))).collect()
    };
    asked.sort_by_key(|k| k.sha256_bytes());
    asked.dedup();
    if asked.is_empty() {
        return;
    }
    let store = image_store();
    let found = images::read_images(store.as_deref(), &asked);
    let mut read = Vec::new();
    for (k, f) in asked.into_iter().zip(found) {
        let Some((bytes, id)) = f else { continue };
        if let (Some(store), Some(id)) = (store.as_deref(), id) {
            renew_image(store, id);
        }
        let digest = image_digest((*bytes).as_ref());
        let Ok(m) = module_image::decode(bytes) else { continue };
        read.push(((at.clone(), k), (m, digest, false)));
    }
    crate::code_rule_dsl::prof::count("rr.module_image_read", read.len());
    held.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).extend(read);
}

/// Whether the image plan key `key` names is held: made in this process for the store the run reads, or in that
/// store (or the shipped bundle), mapped where it is and not decoded. What a reused run of phase 0 checks its answer
/// by (`World::observation`), and a graph by (`Graph::holds`): a key names its image's content.
pub fn planned_module_held(key: &str) -> bool {
    planned_modules_held(&[key])[0]
}

/// Whether the tail key `tail` names is held, as `planned_module_held`.
pub fn planned_tail_held(tail: &str) -> bool {
    planned_tails_held(&[tail])[0]
}

/// `planned_tail_held` of each of `tails`, in their order, asked as `planned_modules_held` asks.
pub fn planned_tails_held(tails: &[&str]) -> Vec<bool> {
    images_held(&tails.iter().map(|t| planned_tail_key(t)).collect::<Vec<_>>())
}

/// `planned_module_held` of each of `keys`, in their order: the store asked once for those the process and the bundle
/// do not hold, and only whether it holds each (its alias's source), not for the image mapped where it lies, which
/// was most of a graph's check (`phase0::Looks`).
pub fn planned_modules_held(keys: &[&str]) -> Vec<bool> {
    images_held(&keys.iter().map(|k| planned_key(k)).collect::<Vec<_>>())
}

/// Whether the image kept under each alias of `planned` (a plan key's or a tail key's) is held, in their order:
/// made or read in this process for the store the run reads, or in the shipped bundle, else the store asked once.
fn images_held(planned: &[Option<crate::content_store::HashKey>]) -> Vec<bool> {
    let at = image_store_path();
    let mut held: Vec<bool> = {
        let made = crate::code_rule_dsl::logic::profile::shared::<PlannedModules>();
        let made = made.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        planned.iter().map(|k| k.is_some_and(|k| made.contains_key(&(at.clone(), k)) || images::shipped_image(k).is_some())).collect()
    };
    let asked: Vec<usize> = (0..planned.len()).filter(|&i| !held[i] && planned[i].is_some()).collect();
    if asked.is_empty() {
        return held;
    }
    let Some(store) = image_store() else { return held };
    let aliases: Vec<crate::content_store::HashKey> = asked.iter().map(|&i| planned[i].expect("a planned key")).collect();
    if let Ok(ids) = store.sources_by_aliases(&aliases) {
        for (&i, id) in asked.iter().zip(ids) {
            held[i] = id.is_some();
        }
    }
    held
}

/// The statements of a module's files (`files`, paths one a line), their includes left out, each file checked to add to
/// no relation of the files its scope reaches (`reached`, one a line) but their `extensible` ones (decision 0263);
/// files that include each other are one module, and write each other's relations. `lower_planned_module`'s.
pub fn module_statements(files: &str, reached: &str) -> Result<Statements, Error> {
    let mut open = std::collections::HashMap::new();
    let reached: Vec<(PathBuf, Statements)> = reached.lines().filter(|f| !f.is_empty()).map(|f| Ok((PathBuf::from(f), read(Path::new(f))?.0))).collect::<Result<_, Error>>()?;
    for (path, statements) in &reached {
        for (rel, ext) in declared_in(statements) {
            open.entry(rel).or_insert((path.as_path(), ext));
        }
    }
    let mut own = Statements::default();
    for f in files.lines() {
        let statements = read(Path::new(f))?.0;
        closed_heads(f, &statements, &open)?;
        own.extend(statements.into_iter().filter(|s| !is_include(s)));
    }
    Ok(own)
}

/// Phase 0's answer to a module's lowering (`p0_lower_req`): the module of plan key `key`, whose files are `files`
/// (paths, one a line) and whose scope's keys are `scope` (comma-separated), lowered against its scope's images and
/// kept under its key; or found held by the process or the store. Its image's digest.
///
/// Answered inside the run's waves, so it runs no statement (decision 0104: SQL only before the first wave, writes
/// behind the run): a module the store keeps is read in its segment, where the run's read before its first wave
/// found it (`images_ahead`), and a module neither the process nor the store holds is lowered, its image kept behind
/// the run. Its scope's modules rank below it in the same wave's requests, answered first, so they are held.
pub fn lower_planned_module(key: &str, files: &str, scope: &str, reached: &str) -> Result<String, Error> {
    if let Some((_, digest)) = planned_key(key).and_then(made_module) {
        return Ok(digest);
    }
    let k = planned_key(key).ok_or_else(|| Error::Syntax(format!("{key}: no module key")))?;
    if std::env::var_os("RERAIL_PHASE0_TRACE").is_some() {
        eprintln!("rerail: phase 0 lowers module {key}: {}", files.lines().collect::<Vec<_>>().join(", "));
    }
    let _s = crate::code_rule_dsl::logic::profile::span(|| "a module lowered for phase 0's plan".to_owned());
    let scope_keys: Vec<String> = scope.split(',').filter(|s| !s.is_empty()).map(str::to_owned).collect();
    let seeds = cached_planned_seeds(&scope_keys, || {
        scope_keys
            .iter()
            .map(|s| planned_key(s).and_then(made_module).map(|(m, _)| m).ok_or_else(|| Error::Syntax(format!("module {key}: its scope's module {s} is not lowered"))))
            .collect()
    })?;
    let own = module_statements(files, reached)?;
    let m = lower::lower_module_seeded_written(own, &seeds).map_err(|e| match e {
        Error::Syntax(m) => Error::Syntax(format!("{}: {m}", files.lines().next().unwrap_or_default())),
        e => e,
    })?;
    let bytes: crate::content_store::record::Bytes = std::sync::Arc::new(module_image::encode(&m).map_err(Error::Syntax)?);
    let digest = image_digest((*bytes).as_ref());
    // The module held is its image, read where the image is (its block), as every other reader of it reads it: not
    // the lowering's own structures beside it.
    let m = module_image::decode(std::sync::Arc::clone(&bytes)).map_err(Error::Syntax)?;
    let store = image_store();
    keep_image(store.as_deref(), "a module image", k, bytes);
    crate::code_rule_dsl::prof::count("rr.module_lowered_for_the_plan", 1);
    crate::code_rule_dsl::logic::profile::shared::<PlannedModules>().0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert((image_store_path(), k), (m, digest.clone(), true));
    Ok(digest)
}

/// Phase 0's request of a module's tail (`bootstrap.rerail`'s `p0_tail_req`), and its answer.
pub const TAIL_REQUEST: &str = "p0_tail_req";
pub const TAILED: &str = "p0_module_tailed";

/// The tails this process made for phase 0's plan, by the store they are kept in and their alias (`tail_planned_module`).
#[derive(Default)]
struct TailsMade(std::sync::Mutex<std::collections::HashSet<(Option<PathBuf>, crate::content_store::HashKey)>>);

/// Whether phase 0 tailed the module of tail key `tail` in this process for the store the run reads
/// (`tail_planned_module`), not read.
#[cfg(any(test, feature = "test-hooks"))]
pub fn planned_tail_made(tail: &str) -> bool {
    let Some(k) = planned_tail_key(tail) else { return false };
    crate::code_rule_dsl::logic::profile::shared::<TailsMade>().0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).contains(&(image_store_path(), k))
}

/// The module of tail key `tail` tailed (`tail_module`), with its image's digest, as `planned_module` reads it.
fn planned_tailed(tail: &str) -> Option<(lower::Module, String)> {
    held_module(planned_tail_key(tail)?)
}

/// Phase 0's answer to a module's tail (`p0_tail_req`, decision 0639 §6a): the module of plan key `key` (lowered
/// first, as `lower_planned_module` lowers it, where it is not held), tailed (`tail_module`) over its scope's modules
/// in link order, whose keys are `linked`, less its scope's tails, whose tail keys are `scope_tails` (comma-separated),
/// and kept under tail key `tail`; or found held by the process. Answered inside the run's waves, as
/// `lower_planned_module` is, so it reads no store: its scope's tails rank below it, answered first.
#[allow(clippy::too_many_arguments)]
pub fn tail_planned_module(tail: &str, key: &str, files: &str, scope: &str, reached: &str, scope_tails: &str, linked: &str) -> Result<String, Error> {
    let k = planned_tail_key(tail).ok_or_else(|| Error::Syntax(format!("{tail}: no tail key")))?;
    if let Some((_, digest)) = made_module(k) {
        return Ok(digest);
    }
    lower_planned_module(key, files, scope, reached)?;
    let made = |key: &str| planned_key(key).and_then(made_module).map(|(m, _)| m);
    let m = made(key).ok_or_else(|| Error::Syntax(format!("module {key}: lowered, and not held")))?;
    let linked_keys: Vec<String> = linked.split(',').filter(|s| !s.is_empty()).map(str::to_owned).collect();
    let tail_keys: Vec<String> = scope_tails.split(',').filter(|s| !s.is_empty()).map(str::to_owned).collect();
    let scope_base = cached_tail_scope(&linked_keys, || {
        // Its scope's modules as lowered, in link order: by rank, then name, as a library's link orders them (a link reads
        // `docof`'s type from the last module that declares it).
        linked_keys
            .iter()
            .map(|s| made(s).ok_or_else(|| Error::Syntax(format!("module {key}: its scope's module {s} is not lowered"))))
            .collect()
    })?;
    let tail_union = cached_tail_union(&tail_keys, || {
        tail_keys
            .iter()
            .map(|s| {
                planned_tail_key(s)
                    .and_then(made_module)
                    .map(|(m, _)| m)
                    .ok_or_else(|| Error::Syntax(format!("module {key}: its scope's tail {s} is not made")))
            })
            .collect()
    })?;
    let m = tail_module_with_bases(&scope_base, &tail_union, m).map_err(|e| match e {
        Error::Syntax(m) => Error::Syntax(format!("{}: its tail: {m}", files.lines().next().unwrap_or_default())),
        e => e,
    })?;
    let bytes: crate::content_store::record::Bytes = std::sync::Arc::new(module_image::encode(&m).map_err(Error::Syntax)?);
    let digest = image_digest((*bytes).as_ref());
    keep_image(image_store().as_deref(), "a module's tail", k, bytes);
    crate::code_rule_dsl::prof::count("rr.module_tailed_for_the_plan", 1);
    let at = (image_store_path(), k);
    crate::code_rule_dsl::logic::profile::shared::<TailsMade>().0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(at.clone());
    crate::code_rule_dsl::logic::profile::shared::<PlannedModules>().0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(at, (m, digest.clone(), false));
    Ok(digest)
}

/// Keeps `bytes`, an image, in `store` under alias `key`, pinned for its lease: written by the store's writer, behind
/// the run (decisions 0104, 0240 §1), and dropped where its queue is full, as a tape is (the next run lowers it
/// again). Whether it was queued.
fn keep_image(store: Option<&crate::content_store::ContentStore>, what: &'static str, key: crate::content_store::HashKey, bytes: crate::content_store::record::Bytes) -> bool {
    images::export(key, (*bytes).as_ref());
    keep_image_here(store, what, key, bytes)
}

/// `keep_image`, not exported to a bundle (`images::export`): an image that names this machine's files, such as a
/// rule file's description (`images::Descriptions`), which names its absolute path.
fn keep_image_here(store: Option<&crate::content_store::ContentStore>, what: &'static str, key: crate::content_store::HashKey, bytes: crate::content_store::record::Bytes) -> bool {
    use crate::content_store::write_back::Syms;
    let Some(store) = store else { return false };
    // A record of its own (decision 0306), dropped where the queue is full: the image its piece, as its maker holds
    // it, placed in a segment by the writer and read there (decision 0464).
    fn apply(cx: &crate::content_store::record::Apply<'_>, body: crate::content_store::record::codec::Body) -> crate::content_store::StoreResult<()> {
        let key: crate::content_store::HashKey = crate::content_store::record::codec::from_body("an image", body)?;
        let hash = crate::content_store::HashKey::sha256(cx.bytes);
        let id = cx.store.put_sources_placed(&[(cx.bytes, hash, &[key])])?[0];
        cx.store.pin_source(id, IMAGE_OWNER, image_lease())
    }
    store.queue_record_held(Syms::None, what, vec![image_write(what, key)], &key, vec![bytes], apply, true)
}

/// The writer's key of the image `keep_image_here` keeps as `what` under `key`.
fn image_write(what: &str, key: crate::content_store::HashKey) -> crate::content_store::write_back::Key {
    crate::content_store::write_back::Key::of(&[what.as_bytes(), &key.sha256_bytes().unwrap_or_default()])
}

/// An image kept under `key` (a rule file's description, decision 0724): read from the shipped bundle, else `store`
/// (the engine build's, `image_store`), its lease renewed.
pub(in crate::code_rule_dsl) fn read_image(store: Option<&crate::content_store::ContentStore>, key: crate::content_store::HashKey) -> Option<Vec<u8>> {
    let (bytes, id) = images::read(store, key)?;
    if let (Some(store), Some(id)) = (store, id) {
        renew_image(store, id);
    }
    Some(bytes.into_owned())
}

/// The text tests' compiled groups of automata as images (decisions 0075, 0264): each under its key, read from the
/// shipped bundle, else the engine build's image store (`image_store`), so a project's first run reads the groups the
/// bundle or an earlier project determinized. A group's DFA is the build's (its bytes are regex-automata's, in the
/// build's byte order), as the other images are. An entry is a tag (1: a DFA follows; 0: the group does not
/// determinize within the limit) and the DFA's bytes.
pub struct ImageDfas(pub Option<std::sync::Arc<crate::content_store::ContentStore>>);

impl ImageDfas {
    fn key(group: &str) -> crate::content_store::HashKey {
        crate::content_store::HashKey::sha256(format!("rerail dfa group image 1\0{}\0{group}", crate::code_rule_dsl::build_ids::engine()).as_bytes())
    }
}

impl crate::code_rule_dsl::text::vocabulary::DfaCache for ImageDfas {
    fn get(&self, group: &str) -> Option<Option<Vec<u8>>> {
        let (bytes, id) = images::read(self.0.as_deref(), Self::key(group))?;
        if let (Some(store), Some(id)) = (self.0.as_deref(), id) {
            renew_image(store, id);
        }
        crate::code_rule_dsl::prof::count("rr.dfa_image_read", 1);
        match bytes.split_first() {
            Some((1, dfa)) => Some(Some(dfa.to_vec())),
            Some((0, _)) => Some(None),
            _ => None,
        }
    }

    fn put(&self, group: &str, dfa: Option<&[u8]>) {
        let mut entry = vec![u8::from(dfa.is_some())];
        entry.extend_from_slice(dfa.unwrap_or_default());
        crate::code_rule_dsl::logic::profile::work(crate::code_rule_dsl::logic::profile::Unit::Byte, entry.len() as u64);
        keep_image(self.0.as_deref(), "a group of automata", Self::key(group), std::sync::Arc::new(entry));
    }
}

/// The groups of automata a run's text tests compile to, their images read before its first wave (decision 0104:
/// the image store is SQL), so the tests compile where a string is first tested, inside the waves, from them: a run
/// that tests no string compiles none. A group not read here (a key the run did not know) is not cached, and is
/// determinized or run lazily as `Searchers::new` decides; a group's image made is kept as `ImageDfas` keeps it,
/// behind the run.
pub struct HeldDfas {
    read: std::collections::HashMap<String, Option<Vec<u8>>>,
    store: ImageDfas,
}

impl HeldDfas {
    /// The images of groups `keys` in `store`, read now.
    pub fn read(store: ImageDfas, keys: &[String]) -> Self {
        use crate::code_rule_dsl::text::vocabulary::DfaCache as _;
        let read = keys.iter().filter_map(|k| store.get(k).map(|dfa| (k.clone(), dfa))).collect();
        HeldDfas { read, store }
    }

    /// Whether a store is behind it (the image store).
    pub fn stored(&self) -> bool {
        self.store.0.is_some()
    }
}

impl crate::code_rule_dsl::text::vocabulary::DfaCache for HeldDfas {
    fn get(&self, group: &str) -> Option<Option<Vec<u8>>> {
        self.read.get(group).cloned()
    }

    fn put(&self, group: &str, dfa: Option<&[u8]>) {
        self.store.put(group, dfa);
    }
}

/// Phase 0's graphs the engine ships (decision 0264), of seeds `keys`, as images: each checked by `phase0::graphs`
/// before it takes it. A store keeps its graphs as kept facts (`graph_facts`), not images.
pub(in crate::code_rule_dsl) fn shipped_graph_images<T>(keys: &[crate::content_store::HashKey], decode: impl Fn(&[u8]) -> Option<T>) -> Vec<Option<T>> {
    keys.iter().map(|k| images::shipped().and_then(|b| b.get(*k)).and_then(&decode)).collect()
}

/// Whether the engine ships the graph image `key`.
pub(in crate::code_rule_dsl) fn graph_shipped(key: crate::content_store::HashKey) -> bool {
    images::shipped().is_some_and(|bundle| bundle.get(key).is_some())
}

/// The graphs a call of phase 0 made, exported as images for the bundle the engine ships (`images::export`).
pub(in crate::code_rule_dsl) fn export_graph_images(graphs: &[(crate::content_store::HashKey, Vec<u8>)]) {
    for (key, bytes) in graphs {
        images::export(*key, bytes);
    }
}

/// Phase 0's graphs as kept facts (t33 step 2: `bootstrap.rerail`'s include graph stored in K1): an entry a seed, a
/// partition of this space, held by a small source under the seed's key (`graph_holder`), which the store keeps by
/// a lease renewed by its readers, as an image was (decision 0250).
const GRAPHS: crate::code_rule_dsl::logic::plan::kept_entry::Entries = crate::code_rule_dsl::logic::plan::kept_entry::Entries::new("rerail.phase0-graph");

/// The text of the source that holds seed key `key`'s graph.
fn graph_holder(key: &crate::content_store::HashKey) -> String {
    format!("rerail/phase0-graph\0{}", key.sha256_bytes().map(|b| b.iter().map(|x| format!("{x:02x}")).collect::<String>()).unwrap_or_default())
}

fn graph_part(key: &crate::content_store::HashKey) -> i64 {
    crate::code_rule_dsl::logic::plan::kept_entry::Entries::part(&key.sha256_bytes().unwrap_or_default())
}

/// The graphs `store` keeps of seed keys `keys`, as their facts, read together: the holders by their aliases in one
/// statement, their leases renewed together, and the entries in one read of the space.
pub(in crate::code_rule_dsl) fn graph_facts(store: Option<&crate::content_store::ContentStore>, keys: &[crate::content_store::HashKey]) -> Vec<Option<crate::code_rule_dsl::logic::program_facts::Facts>> {
    let mut out: Vec<Option<crate::code_rule_dsl::logic::program_facts::Facts>> = keys.iter().map(|_| None).collect();
    let Some(store) = store else { return out };
    if keys.is_empty() {
        return out;
    }
    let Ok(holders) = ({ let _s = crate::code_rule_dsl::logic::profile::span(|| "the graphs' holders".into()); store.sources_by_aliases(keys) }) else { return out };
    let ids: Vec<crate::content_store::SourceId> = holders.iter().flatten().copied().collect();
    if ids.is_empty() {
        return out;
    }
    let mut entries = { let _s = crate::code_rule_dsl::logic::profile::span(|| "the graphs' entries, read".into()); GRAPHS.get_many(store, &keys.iter().zip(&holders).filter(|(_, h)| h.is_some()).map(|(k, _)| graph_part(k)).collect::<Vec<_>>()) };
    for (k, key) in keys.iter().enumerate() {
        if holders[k].is_some() {
            out[k] = entries.remove(&graph_part(key));
        }
    }
    { let _s = crate::code_rule_dsl::logic::profile::span(|| "the graphs' leases".into()); renew_images(store, &ids); }
    out
}

/// The graphs a process first reads for a store other than the one that keeps them: kept where this reader finds
/// them on restart, those kept already renewed.
pub(in crate::code_rule_dsl) fn retain_graph_facts(store: Option<&crate::content_store::ContentStore>, keys: Vec<crate::content_store::HashKey>, facts: impl Fn(usize) -> crate::code_rule_dsl::logic::program_facts::Facts) {
    let Some(store) = store else { return };
    let Ok(holders) = store.sources_by_aliases(&keys) else { return };
    let mut renew = Vec::new();
    let mut keep = Vec::new();
    for (i, (key, holder)) in keys.into_iter().zip(holders).enumerate() {
        match holder {
            Some(id) => renew.push(id),
            None => keep.push((key, facts(i))),
        }
    }
    renew_images(store, &renew);
    keep_graph_facts(Some(store), keep);
}

/// Keeps the graphs of one call of phase 0: each one's facts as its seed key's entry (in place of what the entry
/// kept: an edited library gives the same seed another graph), behind the run, and the holders not kept yet as one
/// record of the store's writer, each pinned by the images' lease.
pub(in crate::code_rule_dsl) fn keep_graph_facts(store: Option<&crate::content_store::ContentStore>, graphs: Vec<(crate::content_store::HashKey, crate::code_rule_dsl::logic::program_facts::Facts)>) {
    use crate::content_store::write_back::{Key, Syms};
    const WHAT: &str = "phase 0's graphs of seeds";
    let Some(store) = store else { return };
    if graphs.is_empty() {
        return;
    }
    let entries: Vec<(i64, [u8; 32], Option<[u8; 32]>, &crate::code_rule_dsl::logic::program_facts::Facts)> = graphs
        .iter()
        .map(|(key, facts)| {
            let holder = crate::content_store::HashKey::sha256(graph_holder(key).as_bytes()).sha256_bytes().expect("a sha256 key");
            (graph_part(key), holder, None, facts)
        })
        .collect();
    GRAPHS.put_many(store, &entries);
    // The keys the body, the holders' texts the pieces, in the same order.
    fn apply(cx: &crate::content_store::record::Apply<'_>, body: crate::content_store::record::codec::Body) -> crate::content_store::StoreResult<()> {
        let keys: Vec<crate::content_store::HashKey> = crate::content_store::record::codec::from_body(WHAT, body)?;
        if keys.len() != cx.pieces.len() {
            return Err(crate::content_store::StoreError::Invalid(format!("{WHAT}: {} keys, {} holders", keys.len(), cx.pieces.len())));
        }
        let mut new = Vec::with_capacity(keys.len());
        for (i, key) in keys.iter().enumerate() {
            if cx.store.source_by_alias(*key)?.is_none() {
                new.push(i);
            }
        }
        let aliases: Vec<[crate::content_store::HashKey; 1]> = new.iter().map(|&i| [keys[i]]).collect();
        let sources: Vec<(&[u8], crate::content_store::HashKey, &[crate::content_store::HashKey])> =
            new.iter().zip(&aliases).map(|(&i, a)| { let b: &[u8] = (*cx.pieces[i]).as_ref(); (b, crate::content_store::HashKey::sha256(b), &a[..]) }).collect();
        for id in cx.store.put_sources_placed(&sources)? {
            cx.store.pin_source(id, IMAGE_OWNER, image_lease())?;
        }
        Ok(())
    }
    let queued: Vec<Key> = graphs.iter().map(|(key, _)| Key::of(&[WHAT.as_bytes(), &key.sha256_bytes().unwrap_or_default()])).collect();
    let keys: Vec<crate::content_store::HashKey> = graphs.iter().map(|(k, _)| *k).collect();
    let pieces: Vec<crate::content_store::record::Bytes> = graphs.iter().map(|(k, _)| std::sync::Arc::new(graph_holder(k).into_bytes()) as crate::content_store::record::Bytes).collect();
    store.queue_record_held(Syms::None, WHAT, queued, &keys, pieces, apply, true);
}

/// The lease of image `id`, read by this run, renewed (`keep_image`) once more than half of it has run: a run that reads
/// images an earlier run kept or renewed within that writes nothing (decision 0250), and an image read at least
/// every half lease is never collected.
/// `renew_image` of many images, their leases read in one statement's hold.
pub(in crate::code_rule_dsl) fn renew_images(store: &crate::content_store::ContentStore, ids: &[crate::content_store::SourceId]) {
    let now = image_lease() - IMAGE_LEASE_SECS;
    let Ok(leases) = store.source_leases(ids, IMAGE_OWNER) else { return };
    for (id, until) in ids.iter().zip(leases) {
        if !until.is_some_and(|until| until - now > IMAGE_LEASE_SECS / 2) {
            renew_image(store, *id);
        }
    }
}

fn renew_image(store: &crate::content_store::ContentStore, id: crate::content_store::SourceId) {
    renew_image_leased(store, id, store.source_lease(id, IMAGE_OWNER).ok().flatten());
}

/// `renew_image` of an image whose lease ends at `until`, read already: no statement here, the renewal queued behind
/// the run.
fn renew_image_leased(store: &crate::content_store::ContentStore, id: crate::content_store::SourceId, until: Option<i64>) {
    let now = image_lease() - IMAGE_LEASE_SECS;
    if until.is_some_and(|until| until - now > IMAGE_LEASE_SECS / 2) {
        return;
    }
    queue_renewal(store, id);
}

/// Queues the renewal of image `id`'s lease to the store's writer, behind the run: no statement here.
fn queue_renewal(store: &crate::content_store::ContentStore, id: crate::content_store::SourceId) {
    use crate::content_store::write_back::Syms;
    fn apply(cx: &crate::content_store::record::Apply<'_>, body: crate::content_store::record::codec::Body) -> crate::content_store::StoreResult<()> {
        let id: crate::content_store::SourceId = crate::content_store::record::codec::from_body("an image's lease", body)?;
        cx.store.pin_source(id, IMAGE_OWNER, image_lease())
    }
    store.queue_record(Syms::None, "an image's lease", Vec::new(), &id, None, apply, true);
}

/// A text's own program lowered (`Text::lowered_own`), and what it asks of the library.
struct Own<'a> {
    version: std::sync::Arc<super::program_image::Version>,
    asked: BTreeSet<String>,
    declared: &'a BTreeSet<String>,
}

/// The relations of `library`'s cone for `asked` (`with_cone_version`'s): those reading what `asked` reaches, and the helpers
/// they read that `declared` and core leave the library's. Over the library's rules' heads and reads and its natives.
fn cone_of<'a>(heads_reads: &[(&'a str, Vec<&'a str>)], natives: &'a std::collections::BTreeMap<String, super::front::Native>, asked: &BTreeSet<String>, declared: &BTreeSet<String>) -> BTreeSet<String> {
    let mut cone: BTreeSet<String> = asked.clone();
    loop {
        let before = cone.len();
        for (head, reads) in heads_reads {
            if !cone.contains(*head) && reads.iter().any(|b| cone.contains(*b)) {
                cone.insert((*head).to_owned());
            }
        }
        for (rel, n) in natives {
            if !cone.contains(rel) && n.reads().iter().any(|b| cone.contains(*b)) {
                cone.insert(rel.clone());
            }
        }
        if cone.len() == before {
            break;
        }
    }
    let core = core_names();
    let mut take = cone;
    let mut work: Vec<String> = take.iter().cloned().collect();
    while let Some(rel) = work.pop() {
        let read: Vec<String> = heads_reads.iter().filter(|(h, _)| *h == rel).flat_map(|(_, r)| r.iter().map(|x| (*x).to_owned())).chain(natives.get(&rel).into_iter().flat_map(|n| n.reads().into_iter().map(str::to_owned))).collect();
        for b in read {
            if !declared.contains(&b) && !core.contains(&b) && !take.contains(&b) && (heads_reads.iter().any(|(h, _)| *h == b) || natives.contains_key(&b)) {
                take.insert(b.clone());
                work.push(b);
            }
        }
    }
    take
}

/// Adds to `program`, which derives library relations `asked`, the linked library's part a request copies (decision
/// 0089 §3): the library relations reading `asked`, through any rule or native, with `asked` themselves; and the
/// relations their rules read that no library file declares (lowering's helpers), with their own. Their rules,
/// declarations, natives, facts and lattices, as the library has them.
/// A program with the library's cone for `asked` (decision 0281's path, step 7b): the cone's relations by `cone_of`
/// over the library version's heads and reads, its rules copied (`Builder::copy`), and their declarations, natives,
/// facts and lattices set in the header.
pub(crate) fn with_cone_version(program: &std::sync::Arc<super::program_image::Version>, library: &std::sync::Arc<super::program_image::Version>, asked: &BTreeSet<String>, declared: &BTreeSet<String>) -> Result<std::sync::Arc<super::program_image::Version>, String> {
    use super::program_image::Lit;
    use super::program_image::fields::{FieldsMut, ProgramFields};
    use super::program_facts::Field;
    let lib_natives = ProgramFields::natives(&**library);
    // The library as written: the on-request rewrite's rules are the program's to make again over its cone.
    let written = |r: &super::program_image::RuleRef<'_>| !lower::on_request_rule(library.rel_name(r.head().rel()));
    let heads_reads: Vec<(&str, Vec<&str>)> = library
        .rules()
        .filter(written)
        .map(|r| {
            (
                library.rel_name(r.head().rel()),
                r.body()
                    .filter_map(|l| match l.view() {
                        Lit::Atom(a) | Lit::Agg { atom: a, .. } => Some(library.rel_name(a.rel())),
                        _ => None,
                    })
                    .collect(),
            )
        })
        .collect();
    let take = cone_of(&heads_reads, &lib_natives, asked, declared);
    let mut b = super::program_image::Builder::on(program);
    // A rule the program holds is not copied again: by its contents' hash (`RuleRef::hash`, of its texts), as
    // `manager::rebase` matches rules, where the tree's `contains` compares them.
    let mut held: std::collections::HashSet<u64> = program.rules().map(|r| r.hash()).collect();
    for r in library.rules().filter(written).filter(|r| take.contains(library.rel_name(r.head().rel()))) {
        if held.insert(r.hash()) {
            b.copy(library, r);
        }
    }
    // Their declarations, natives, facts and lattices, where the program has none of its own.
    for rel in library.declared_names().into_iter().filter(|r| take.contains(r)) {
        if !program.declares(&rel) {
            let cols = library.columns_of(&rel).unwrap_or_default();
            let pairs: Vec<(&str, &str)> = cols.iter().map(|(c, t)| (c.as_str(), t.as_str())).collect();
            FieldsMut::declare(&mut b.fields(), &rel, &pairs);
        }
    }
    let mut natives = ProgramFields::natives(&**program);
    let n = natives.len();
    for (rel, native) in lib_natives.iter().filter(|(r, _)| take.contains(*r)) {
        natives.entry(rel.clone()).or_insert_with(|| native.clone());
    }
    if natives.len() != n {
        b.fields().set_field(Field::Natives(&natives));
    }
    // A relation the program states facts of has the library's too, as the program read whole holds both.
    for rel in library.fact_names().into_iter().filter(|r| take.contains(r)) {
        let mut rows = program.fact_rows(&rel);
        let n = rows.len();
        for row in library.fact_rows(&rel) {
            if !rows.contains(&row) {
                rows.push(row);
            }
        }
        if rows.len() != n || !program.states_facts(&rel) {
            b.fields().set_facts(&rel, &rows);
        }
    }
    let mut lattice = ProgramFields::lattice(&**program);
    let n = lattice.len();
    for (rel, d) in ProgramFields::lattice(&**library).into_iter().filter(|(r, _)| take.contains(r)) {
        lattice.entry(rel).or_insert(d);
    }
    if lattice.len() != n {
        b.fields().set_field(Field::Lattice(&lattice));
    }
    // And its qualifiers: a library relation's placement (`cross_file`, `staged`, decision 0729) and `extensible` are its
    // declaration's, the program's copy's too. Without them a combined run's request copy (`q<k>_ratchet_sig`) was a
    // per-file output of no document (RR323) where the library declared it `cross_file`.
    let mut qualifiers = ProgramFields::qualifiers(&**program);
    let before = qualifiers.clone();
    for (rel, words) in ProgramFields::qualifiers(&**library).into_iter().filter(|(r, _)| take.contains(r)) {
        qualifiers.entry(rel).or_default().extend(words);
    }
    if qualifiers != before {
        b.fields().set_field(Field::Qualifiers(&qualifiers));
    }
    b.finish_overlay()
}

/// The module linked in `scoped` (`lower::link_seeded_parts`): the union of the scope's version and its own program
/// (decision 0639 §4), through the lowering's tail.
fn link_seeded_version(linked: lower::Linked, scoped: &Scoped, core: &BTreeSet<String>, library: Option<&Library>) -> Result<std::sync::Arc<super::program_image::Version>, Error> {
    let seeds = &scoped.seeds;
    let (union, lowered) = linked.union(&scoped.version()?)?;
    // Keep tail steps as lightweight overlays over the ~600-decl scope header; `unseed_to_base` strips seeded
    // declarations and folds into a single compact base image once at the end.
    let v = tail_steps_with(union, true, lowered, library, &TAIL, None, true, None)?.version;
    let _unseeding = crate::code_rule_dsl::logic::profile::span(|| "the scope's seeds taken out".to_owned());
    lower::unseed_to_base(&v, seeds, core, library.map(|l| &*l.version)).map_err(Error::Syntax)
}


/// `statements` lowered as one module, its rules written in the walk, and linked alone on versions
/// (`link_library_versions`).
pub fn lower_statements_version(statements: Statements) -> Result<std::sync::Arc<super::program_image::Version>, Error> {
    link_library_versions(vec![lower::lower_module_in_written(statements, &[])?])
}

/// A library's modules linked (decision 0639 §4): their union over their images (`lower::link_library`), then the
/// lowering's tail (`lowering_tail_on`) as edits of it. No rule of a module is copied; a caller that keeps the
/// program as an image folds it (`Version::fold`).
pub fn link_library_versions(modules: Vec<lower::Module>) -> Result<std::sync::Arc<super::program_image::Version>, Error> {
    let linked = {
        let _s = crate::code_rule_dsl::logic::profile::span(|| "the link: the modules' union (lower::link_library)".into());
        lower::link_library(modules)?.with(None)?
    };
    let _s = crate::code_rule_dsl::logic::profile::span(|| "the lowering's tail, all of it".into());
    lowering_tail_on(linked.version, false, linked.lowered, None)
}

/// The lowering's whole-program half on versions (`lower::whole` on a tree), over the linked program `start` (a
/// union of modules, decision 0639 §4): checked declared where `declared` (a text's link: `link_seeded`), then the
/// passes `whole` runs, in its order (`TAIL`), from what the lowerer knows of the modules (`lowered`).
fn lowering_tail_on(start: std::sync::Arc<super::program_image::Version>, declared: bool, lowered: lower::Lowered, library: Option<&Library>) -> Result<std::sync::Arc<super::program_image::Version>, Error> {
    tail_steps(start, declared, lowered, library, &TAIL)
}

/// A step of the lowering's tail (`lowering_tail_on`), each one pass or check (decision 0639 §6).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TailStep {
    /// A guest context's passes (decision 0597): made before the declarations are checked, since a `.from` name is
    /// declared by its pass.
    ContextPasses,
    CrossingCycles,
    /// A host's copies a made pass holds taken out (`contexts::HostCopiesOut`), where `ContextPasses` takes them out.
    HostCopiesOut,
    /// A made pass's `.pass` rows of one context as one (`contexts::PassesOnce`).
    PassesOnce,
    /// Only for a text's link (`declared`).
    Declared,
    ThreeValued,
    Findings,
    CoreDecls,
    SpanPatterns,
    GrammarNames,
    BuiltinsOut,
    /// `within` declared where a rule reads it, out where none does (`lowering_tail::WithinRead`).
    WithinRead,
    KindSets,
    Unit,
    BooleanRelations,
    ScopeGlobs,
    /// Both rounds of `lower::ON_REQUEST`.
    SourcesOnRequest,
    DeclareAxes,
    /// Each place read by its value's type (decision 0724 step 3), once the findings' and core's reads are written: its
    /// types inferred over every rule's heads, so the whole program's.
    TypedReads,
    /// `finish`'s checks, on the version.
    Checks,
    AggregateDemand,
    LiteralsOnce,
    DropSelfRules,
    DropRepeated,
    FactsOnce,
    /// The widening rounds, to a fixed point (16 at most).
    Widen,
}

/// The tail's steps in the order `whole` runs them.
pub const TAIL: [TailStep; 27] = {
    use TailStep::*;
    [ContextPasses, CrossingCycles, HostCopiesOut, PassesOnce, Declared, ThreeValued, Findings, CoreDecls, SpanPatterns, GrammarNames, BuiltinsOut, WithinRead, KindSets, Unit, BooleanRelations, ScopeGlobs, SourcesOnRequest, DeclareAxes, TypedReads, Checks, AggregateDemand, Unit, LiteralsOnce, DropSelfRules, DropRepeated, FactsOnce, Widen]
};

/// The tail's steps that read what the whole program reads (decision 0639 §6, downward), in `TAIL`'s order: those
/// that declare `Place::Downward` (§6a), with no list of their own.
pub fn downward_steps() -> Vec<TailStep> {
    let mut down: Vec<TailStep> = Vec::new();
    for s in TAIL.iter().copied().filter(|s| s.place() == Place::Downward) {
        if !down.contains(&s) {
            down.push(s);
        }
    }
    down
}

/// The relations whose rules or declarations the steps from `start` to `v` changed, read off the overlays and views
/// that made `v` (`Delta::of` of each, never a comparison of rules); `None` where a step made its version otherwise.
pub fn changed_since(start: &std::sync::Arc<super::program_image::Version>, v: &std::sync::Arc<super::program_image::Version>) -> Option<std::collections::BTreeSet<String>> {
    use super::program_image::{Version, manager::Delta};
    let mut changed = std::collections::BTreeSet::new();
    let mut at = std::sync::Arc::clone(v);
    while !std::sync::Arc::ptr_eq(&at, start) {
        let (Version::Overlay { parent, .. } | Version::View { parent, .. }) = &*at else { return None };
        let parent = std::sync::Arc::clone(parent);
        let d = Delta::of(&parent, &at);
        changed.extend(d.heads?);
        changed.extend(d.decls.iter().map(|r| at.rel_name(r).to_owned()));
        at = parent;
    }
    Some(changed)
}

/// The relations whose rules or declarations a derivation `b` of `a` changed, read off its rules' sources (§9): a
/// rule whose hash is not its source's (rewritten), one with no source (made), and each of `a`'s rules no rule came
/// from (dropped), by their heads; and each declaration whose hash differs. A copy kept as it was carries its
/// source's hash (`Encoder`). `None` where a source is not one of `a`'s rules: `b` is no derivation of `a`.
pub fn derived_changes(a: &super::program_image::Version, b: &super::program_image::Version) -> Option<std::collections::BTreeSet<String>> {
    let mut changed = std::collections::BTreeSet::new();
    let mut reached = std::collections::HashSet::new();
    for r in b.rules() {
        match r.source() {
            Some(s) => {
                let from = a.rule(s)?;
                reached.insert(s);
                if from.hash() != r.hash() {
                    changed.insert(a.rel_name(from.head().rel()).to_owned());
                    changed.insert(b.rel_name(r.head().rel()).to_owned());
                }
            }
            None => drop(changed.insert(b.rel_name(r.head().rel()).to_owned())),
        }
    }
    changed.extend(a.rules().filter(|r| !reached.contains(&r.id())).map(|r| a.rel_name(r.head().rel()).to_owned()));
    let decls = |v: &super::program_image::Version| -> std::collections::HashMap<String, u64> { v.decls().into_iter().map(|x| (v.text(x.name()).to_owned(), x.hash())).collect() };
    let (da, db) = (decls(a), decls(b));
    changed.extend(da.keys().chain(db.keys()).filter(|n| da.get(*n) != db.get(*n)).cloned());
    Some(changed)
}

/// The tail's `steps` over `start`, in their order (`lowering_tail_on` runs `TAIL`).
pub fn tail_steps(start: std::sync::Arc<super::program_image::Version>, declared: bool, lowered: lower::Lowered, library: Option<&Library>, steps: &[TailStep]) -> Result<std::sync::Arc<super::program_image::Version>, Error> {
    tail_steps_in(start, declared, lowered, library, steps, None).map(|t| t.version)
}

/// A tail's run (`tail_steps_in`).
pub struct Tailed {
    pub version: std::sync::Arc<super::program_image::Version>,
    /// The relations its checks were of; `None`, the whole program.
    pub touched: Option<std::collections::BTreeSet<String>>,
    /// The steps after the downward ones, run onto the program's link (`Pipeline::left_as_is`), each with whether its
    /// input was an edit of the link (`rebase` writes no edit of more than half of it: a step after one that made so
    /// much runs whole); none where they ran as the steps before them.
    pub onto: Vec<(super::program_image::manager::Stage, bool)>,
}

/// `tail_steps`; with `own`, of a program linked from tailed modules whose own module's relations are `own` (decision
/// 0639 §6a): its checks are of the components that hold those or what its steps changed (E14), the tails of its
/// library's modules having checked the others; and the steps after the downward ones run over what changed alone
/// (E16): the link's modules' tails ran them, so their last run left the link as it was (`Pipeline::left_as_is`).
pub fn tail_steps_in(start: std::sync::Arc<super::program_image::Version>, declared: bool, lowered: lower::Lowered, library: Option<&Library>, steps: &[TailStep], own: Option<&std::collections::BTreeSet<String>>) -> Result<Tailed, Error> {
    tail_steps_with(start, declared, lowered, library, steps, own, false, None)
}

#[allow(clippy::too_many_arguments)]
fn tail_steps_with(
    start: std::sync::Arc<super::program_image::Version>,
    declared: bool,
    lowered: lower::Lowered,
    library: Option<&Library>,
    steps: &[TailStep],
    own: Option<&std::collections::BTreeSet<String>>,
    keep_overlays: bool,
    checked_union: Option<(&TailUnionBase, &super::program_image::Version)>,
) -> Result<Tailed, Error> {
    use super::program_image::manager::Pipeline;
    use super::plan::corpus::preparation::{DropRepeated, lowering_tail, on_request::SourcesOnRequest};
    let lower::Lowered { sets, rewritten, docof_of_locs, findings, three, modal, .. } = lowered;
    // A program's relations its checks are of: its own module's, then each step's changes (`changed_since`).
    let mut touched: Option<std::collections::BTreeSet<String>> = own.cloned();
    let link = std::sync::Arc::clone(&start);
    // Onto the link, the version the steps' changes since are read from: the link, or the last fold or derivation of it.
    let mut since = std::sync::Arc::clone(&link);
    let last_down = own.and_then(|_| steps.iter().rposition(|s| s.place() == Place::Downward));
    // Once the steps run onto the link: the relations the program's checks are of before, and each stage since with
    // whether its input was an edit of the link.
    let mut onto: Option<(Option<std::collections::BTreeSet<String>>, Vec<bool>)> = None;
    let mut p = Pipeline::new("the lowering's tail", start);
    if keep_overlays {
        p = p.keep_overlays();
    }
    for (at, &step) in steps.iter().enumerate() {
        let _s = crate::code_rule_dsl::logic::profile::span(|| format!("the lowering's tail: {step:?}"));
        // A step of several passes (`SourcesOnRequest`'s rounds) has its changes read pass by pass: two passes' layers
        // (an overlay, then a fold of it) are neither one edit of the step's input nor one copy of it.
        let parts = match step {
            TailStep::SourcesOnRequest => lower::ON_REQUEST.len(),
            _ => 1,
        };
        for part in 0..parts {
            let on_link = match onto {
                Some(_) => super::program_image::manager::Delta::read_off(&link, p.current().map_err(Error::Syntax)?),
                None => false,
            };
            let before = match touched {
                Some(_) => Some(std::sync::Arc::clone(p.current().map_err(Error::Syntax)?)),
                None => None,
            };
            let stages = p.stages().len();
            match step {
                TailStep::ContextPasses => {
                    p.program(&mut super::contexts::Passes);
                }
                TailStep::CrossingCycles => {
                    p.program(&mut super::contexts::CrossingCycles);
                }
                TailStep::Declared if declared => {
                    p.program(&mut lowering_tail::Declared);
                }
                TailStep::Declared => {}
                TailStep::ThreeValued if three.is_empty() && modal.is_empty() => {}
                TailStep::ThreeValued => {
                    p.program(&mut lowering_tail::ThreeValued { three: three.clone(), modal: modal.clone() });
                }
                TailStep::Findings => {
                    p.program(&mut lowering_tail::Findings { pending: findings.clone(), library: library.map(|l| std::sync::Arc::clone(&l.version)) });
                }
                TailStep::CoreDecls => {
                    p.program(&mut lowering_tail::CoreDecls { docof_of_locs });
                }
                TailStep::SpanPatterns => {
                    let known = match checked_union {
                        Some((u, _)) if u.non_empty => {
                            let v = p.current().map_err(Error::Syntax)?;
                            let own_reads_rx = v.rel("rx_span").is_some_and(|rx| v.readers(rx).any(|(r, _)| !u.holds_rule(r.hash(), v.rel_name(r.head().rel()))));
                            let extends_union = v.rules().any(|r| {
                                let h = v.rel_name(r.head().rel());
                                !u.holds_rule(r.hash(), h) && u.decls.contains_key(h)
                            });
                            (!own_reads_rx && !extends_union).then_some(u)
                        }
                        _ => None,
                    };
                    if let Some(u) = known {
                        p.program(&mut lowering_tail::SpanPatternsKnown { rx_spans: u.rx_spans.clone(), ast_patterns: u.ast_patterns.clone() });
                    } else {
                        p.program(&mut lowering_tail::SpanPatterns { library: library.map(|l| (l.spans(), l.version.digest())) });
                    }
                }
                TailStep::GrammarNames => {
                    p.program(&mut lowering_tail::GrammarNames);
                }
                TailStep::BuiltinsOut => {
                    p.program(&mut lowering_tail::BuiltinsOut { rewritten: rewritten.clone() });
                }
                TailStep::KindSets => {
                    p.program(&mut lowering_tail::KindSets {
                        sets: sets.clone(),
                        library: library.map(|l| std::sync::Arc::clone(&l.version)),
                        library_sets: library.map(|l| l.kindsets()),
                        rules: kind_set_rules,
                    });
                }
                TailStep::WithinRead => {
                    p.program(&mut lowering_tail::WithinRead);
                }
                TailStep::PassesOnce => {
                    p.program(&mut super::contexts::PassesOnce);
                }
                TailStep::HostCopiesOut => {
                    p.program(&mut super::contexts::HostCopiesOut);
                }
                TailStep::Unit => {
                    p.program(&mut lowering_tail::Unit);
                }
                TailStep::BooleanRelations => {
                    p.program(&mut lowering_tail::BooleanRelations);
                }
                TailStep::ScopeGlobs => {
                    p.program(&mut lowering_tail::ScopeGlobs);
                }
                TailStep::SourcesOnRequest => {
                    p.program(&mut SourcesOnRequest { round: lower::ON_REQUEST[part] });
                }
                TailStep::DeclareAxes => {
                    p.program(&mut lowering_tail::DeclareAxes);
                }
                TailStep::TypedReads => {
                    p.program(&mut lowering_tail::TypedReads::single_only());
                }
                TailStep::Checks => {
                    let v = p.current().map_err(Error::Syntax)?;
                    match &touched {
                        Some(touched) => super::front::finish_checks_within(v, touched)?,
                        None => match checked_union {
                            Some((u, own_v)) if u.union_checked => {
                                let mut changed = std::collections::BTreeSet::new();
                                for r in v.rules() {
                                    let head = v.rel_name(r.head().rel());
                                    if !u.holds_rule(r.hash(), head) {
                                        changed.insert(head.to_owned());
                                    }
                                }
                                for d in own_v.decls() {
                                    changed.insert(own_v.text(d.name()).to_owned());
                                }
                                super::front::finish_checks_within(v, &changed)?;
                            }
                            _ => super::front::finish_checks_given(v, library.map(|l| &*l.version))?,
                        },
                    }
                }
                TailStep::AggregateDemand => {
                    p.program(&mut lowering_tail::AggregateDemand);
                }
                TailStep::LiteralsOnce => {
                    p.program(&mut lowering_tail::LiteralsOnce);
                }
                TailStep::DropSelfRules => {
                    p.program(&mut lowering_tail::DropSelfRules);
                }
                TailStep::DropRepeated => {
                    p.program(&mut DropRepeated::default());
                }
                TailStep::FactsOnce => {
                    p.program(&mut lowering_tail::FactsOnce);
                }
                TailStep::Widen => {
                    for _ in 0..16 {
                        let mut widen = lowering_tail::WidenCyclicContexts::default();
                        p.program(&mut widen);
                        p.current().map_err(Error::Syntax)?;
                        if !widen.changed {
                            break;
                        }
                    }
                }
            }
            // A step's changes: read off the overlays and views it made, or, where it made one fold or one derivation of
            // its input, off that version's rules' sources (`derived_changes`): a fold records them as a derivation does
            // (`Builder::folding_edit`), and which of the two a step's edit is depends only on its size against its input's
            // (an edit of a small program's own module, more than half its size, folds). Several passes' derivations or
            // folds leave them unread: the program is checked whole.
            // Onto the link, every step's output is an edit of it: what changed since is read off the one layer, or since
            // the last fold or derivation a step made of it, which the later steps' edits are of.
            if let Some((_, on)) = &mut onto {
                on.resize(on.len() + p.stages().len() - stages, on_link);
            }
            if let Some(before) = before {
                use super::program_image::manager::Form;
                let one_copy = p.stages().len() == stages + 1 && p.stages().last().is_some_and(|s| matches!(s.form, Form::Derived | Form::Folded));
                let now = p.current().map_err(Error::Syntax)?;
                let extend = |t: Option<std::collections::BTreeSet<String>>, c: Option<std::collections::BTreeSet<String>>| {
                    t.zip(c).map(|(mut t, c)| {
                        t.extend(c);
                        t
                    })
                };
                touched = match &mut onto {
                    Some((was, _)) => match changed_since(&since, now) {
                        Some(c) => extend(was.clone(), Some(c)),
                        None => {
                            let t = extend(touched, one_copy.then(|| derived_changes(&before, now)).flatten());
                            since = std::sync::Arc::clone(now);
                            was.clone_from(&t);
                            t
                        }
                    },
                    None => extend(touched, changed_since(&before, now).or_else(|| one_copy.then(|| derived_changes(&before, now)).flatten())),
                };
            }
        }
        if Some(at) == last_down {
            p.left_as_is(std::sync::Arc::clone(&link));
            if p.left().is_some() {
                onto = Some((touched.clone(), Vec::new()));
            }
        }
    }
    let _finishing = crate::code_rule_dsl::logic::profile::span(|| "the lowering's tail: its version made".to_owned());
    let (version, stages) = p.finish().map_err(Error::Syntax)?;
    let onto = onto.map(|(_, on)| stages[stages.len() - on.len()..].iter().cloned().zip(on).collect()).unwrap_or_default();
    Ok(Tailed { version, touched, onto })
}

/// Where a tail step runs (decision 0639 §6, §6a), by what it reads.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    /// A rule or a relation, with declarations: at module time.
    Local,
    /// A scope's results into a module (a context's instances, the three-valued closure, span columns, components):
    /// at module time, over the scope's tails.
    Upward,
    /// What the whole program reads (kind sets read, sources on request): per program.
    Downward,
    /// A helper rewritten by its readers, which other modules hold (aggregate demand narrows a shared `once` helper,
    /// widening widens a context's): per program, where every reader is (0639's Collisions 6).
    Across,
}

impl TailStep {
    /// Where the step runs.
    pub fn place(self) -> Place {
        use TailStep::*;
        match self {
            ContextPasses | CrossingCycles | ThreeValued | SpanPatterns | Checks => Place::Upward,
            KindSets | SourcesOnRequest | TypedReads => Place::Downward,
            // What a module holds, kept, dropped or stated by what other modules derive or read: a prelude's `within`,
            // which its readers read; a context's pass, which each module that reads it states as its scope makes it,
            // and the host's copies its instance, made in a reader, holds.
            AggregateDemand | Widen | WithinRead | PassesOnce | HostCopiesOut => Place::Across,
            Declared | Findings | CoreDecls | GrammarNames | BuiltinsOut | Unit | BooleanRelations | ScopeGlobs | DeclareAxes | LiteralsOnce | DropSelfRules | DropRepeated | FactsOnce => Place::Local,
        }
    }
}

/// The steps a module's tail runs at module time (decision 0639 §6a): `TAIL`'s local and upward ones.
pub fn module_steps() -> Vec<TailStep> {
    TAIL.iter().copied().filter(|s| matches!(s.place(), Place::Local | Place::Upward)).collect()
}

/// The steps a program runs over its link of tailed modules (decision 0639 §6a): the downward ones, then the steps
/// `TAIL` runs after the first of them. E13: a program's tail in this order is its tail in `TAIL`'s.
/// First, in `TAIL`'s order, what `TAIL` runs before the first downward step and `tail_module` leaves to the program:
/// core.rerail's declarations of what no module of the program declares (`CoreDecls`) and the steps across modules
/// (a host's copies out, a pass's rows as one, `within` where read), so the downward steps make nothing from what
/// the whole has taken out.
pub fn program_steps() -> Vec<TailStep> {
    let down = downward_steps();
    let first = TAIL.iter().position(|s| s.place() == Place::Downward).unwrap_or(TAIL.len());
    let before = TAIL[..first].iter().copied().filter(|s| *s == TailStep::CoreDecls || s.place() == Place::Across);
    let after = TAIL[first..].iter().copied().filter(|s| s.place() != Place::Downward);
    before.chain(down.iter().copied()).chain(after).collect()
}

/// Module `m` tailed (decision 0639 §6a): the module steps over its scope's modules as lowered, `scope`, linked with
/// `m`, stated as what they make beyond what its scope's tails `tails` hold together: their rules, declarations, facts, inputs, outputs and
/// `.about` rows (a setting, a context's declaration) that the union does not, so a link of tails states each once.
/// The rules of the helpers `m` names stay, as a link asks of every module that names one (`helper_conflict`). What
/// the steps make of its scope's rules for `m` (a context's instances, made at the module that declares the context)
/// is `m`'s. The steps run over lowered modules, as the whole library's do: a scope's tail has run the later steps
/// (`BuiltinsOut` derives `within`, which a context reads as a view), so steps run again over it meet a program the
/// whole never shows them. E12: the parts' union is the whole library's tail. Its parts (`Module::parts`) are `m`'s:
/// a program lowers its own module against its scope's lowered modules, not their tails.
/// Precomputed index of a scope's tailed modules' union (`tail_module_with_bases`), cached per unique scope tail set
/// so tailing hundreds of rules sharing one include scope links and indexes the library tails once instead of per rule.
struct TailUnionBase {
    held: rustc_hash::FxHashMap<u64, Vec<String>>,
    decls: rustc_hash::FxHashMap<String, Vec<(String, String)>>,
    facts: rustc_hash::FxHashSet<String>,
    inputs: rustc_hash::FxHashSet<String>,
    outputs: rustc_hash::FxHashSet<String>,
    held_about: crate::code_rule_dsl::logic::program_facts::Facts,
    held_about_sets: rustc_hash::FxHashMap<String, std::collections::HashSet<crate::code_rule_dsl::logic::front::List<crate::code_rule_dsl::logic::front::Value>>>,
    settings_counts: std::collections::HashMap<(String, String), usize>,
    rx_spans: BTreeSet<(super::front::SpanIn, String)>,
    ast_patterns: BTreeSet<String>,
    non_empty: bool,
    union_checked: bool,
}

impl TailUnionBase {
    fn from_version(union: std::sync::Arc<super::program_image::Version>, non_empty: bool) -> Self {
        use super::program_image::fields::ProgramFields;
        let mut held: rustc_hash::FxHashMap<u64, Vec<String>> = rustc_hash::FxHashMap::default();
        for r in union.rules() {
            let head = union.rel_name(r.head().rel());
            let entry = held.entry(r.hash()).or_default();
            if !entry.iter().any(|h| h == head) {
                entry.push(head.to_owned());
            }
        }
        let mut decls: rustc_hash::FxHashMap<String, Vec<(String, String)>> = rustc_hash::FxHashMap::default();
        for d in union.decls() {
            let rel = union.text(d.name()).to_owned();
            let cols = d.cols().map(|(c, t)| (union.text(c).to_owned(), union.text(t).to_owned())).collect();
            decls.insert(rel, cols);
        }
        let facts: rustc_hash::FxHashSet<String> = ProgramFields::fact_names(&*union).into_iter().collect();
        let inputs: rustc_hash::FxHashSet<String> = ProgramFields::input_names(&*union).into_iter().collect();
        let outputs: rustc_hash::FxHashSet<String> = ProgramFields::output_names(&*union).into_iter().collect();
        let program = |r: &str| !r.starts_with("module_");
        let held_about = union.about_kept(&program);
        let mut held_about_sets = rustc_hash::FxHashMap::default();
        for (name, there) in &held_about {
            if there.len() > 8 {
                held_about_sets.insert(name.clone(), there.iter().cloned().collect());
            }
        }
        let mut settings_counts: std::collections::HashMap<(String, String), usize> = std::collections::HashMap::new();
        for s in ProgramFields::settings(&*union) {
            *settings_counts.entry(s).or_insert(0) += 1;
        }
        let rx_spans = union.rx_spans().unwrap_or_default();
        let ast_patterns = union.ast_patterns().unwrap_or_default();
        // Check the union of `tails` once: any SCC wholly inside `union` is then known valid for every module tailed
        // over it, so `TailStep::Checks` only needs `finish_checks_within` on relations changed relative to `held`.
        let union_checked = non_empty && super::front::finish_checks_given(&union, None).is_ok();
        Self { held, decls, facts, inputs, outputs, held_about, held_about_sets, settings_counts, rx_spans, ast_patterns, non_empty, union_checked }
    }

    fn from_tails(tails: &[lower::Module]) -> Result<Self, Error> {
        if tails.is_empty() {
            let empty = super::program_image::Builder::base().base_version().map_err(Error::Syntax)?;
            Ok(Self::from_version(empty, false))
        } else {
            let union = lower::link_library(tails.to_vec())?.with(None)?.version;
            Ok(Self::from_version(union, true))
        }
    }

    fn holds_rule(&self, hash: u64, head: &str) -> bool {
        self.held.get(&hash).is_some_and(|hs| hs.iter().any(|h| h == head))
    }
}

type KeyedSlot<V> = std::sync::Arc<std::sync::Mutex<Option<std::sync::Arc<V>>>>;

fn get_or_build_keyed<V>(
    map: &std::sync::Mutex<std::collections::HashMap<(Option<PathBuf>, Vec<String>), KeyedSlot<V>>>,
    key: (Option<PathBuf>, Vec<String>),
    build: impl FnOnce() -> Result<V, Error>,
) -> Result<std::sync::Arc<V>, Error> {
    let slot = {
        let mut g = map.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        std::sync::Arc::clone(g.entry(key).or_default())
    };
    let mut guard = slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(hit) = guard.as_ref() {
        return Ok(std::sync::Arc::clone(hit));
    }
    let built = std::sync::Arc::new(build()?);
    *guard = Some(std::sync::Arc::clone(&built));
    Ok(built)
}

#[derive(Default)]
struct PlannedSeeds(std::sync::Mutex<std::collections::HashMap<(Option<PathBuf>, Vec<String>), KeyedSlot<lower::Seeds>>>);

fn cached_planned_seeds(keys: &[String], load: impl FnOnce() -> Result<Vec<lower::Module>, Error>) -> Result<std::sync::Arc<lower::Seeds>, Error> {
    let held = crate::code_rule_dsl::logic::profile::shared::<PlannedSeeds>();
    get_or_build_keyed(&held.0, (image_store_path(), keys.to_vec()), || {
        let mods = load()?;
        let refs: Vec<&lower::Module> = mods.iter().collect();
        Ok(lower::seeds(&refs))
    })
}

#[derive(Default)]
struct TailScopeBases(std::sync::Mutex<std::collections::HashMap<(Option<PathBuf>, Vec<String>), KeyedSlot<lower::LinkedLibrary>>>);

#[derive(Default)]
struct TailUnionBases(std::sync::Mutex<std::collections::HashMap<(Option<PathBuf>, Vec<String>), KeyedSlot<TailUnionBase>>>);

fn cached_tail_scope(keys: &[String], load: impl FnOnce() -> Result<Vec<lower::Module>, Error>) -> Result<std::sync::Arc<lower::LinkedLibrary>, Error> {
    let held = crate::code_rule_dsl::logic::profile::shared::<TailScopeBases>();
    get_or_build_keyed(&held.0, (image_store_path(), keys.to_vec()), || lower::link_library(load()?))
}

fn cached_tail_union(keys: &[String], load: impl FnOnce() -> Result<Vec<lower::Module>, Error>) -> Result<std::sync::Arc<TailUnionBase>, Error> {
    let held = crate::code_rule_dsl::logic::profile::shared::<TailUnionBases>();
    get_or_build_keyed(&held.0, (image_store_path(), keys.to_vec()), || TailUnionBase::from_tails(&load()?))
}

pub fn tail_module(scope: &[lower::Module], tails: &[lower::Module], m: lower::Module) -> Result<lower::Module, Error> {
    let scope_base = lower::link_library(scope.to_vec())?;
    let tail_union = TailUnionBase::from_tails(tails)?;
    tail_module_with_bases(&scope_base, &tail_union, m)
}

fn tail_module_with_bases(scope_base: &lower::LinkedLibrary, tail_union: &TailUnionBase, m: lower::Module) -> Result<lower::Module, Error> {
    use super::program_image::fields::ProgramFields;
    let _s = crate::code_rule_dsl::logic::profile::span(|| "a module's tail (decision 0639 §6a)".to_owned());
    let parts = m.parts();
    let own = std::sync::Arc::clone(m.version());
    let linked = scope_base.with(Some(m))?;
    let lowered = std::sync::Arc::clone(&linked.version);
    let v = tail_steps_with(linked.version, false, linked.lowered, None, &module_steps(), None, false, Some((tail_union, &own)))?.version;
    // core.rerail's declaration of a relation the link reads and no module of it declares, an input (`CoreDecls`): the
    // program's to make, where no module of it declares the relation (a reader may, `typing/calls.rerail`'s `docof`
    // and `env`), so the tail keeps it for its own steps and states none (`program_steps` runs `CoreDecls` first). One
    // `node` projects (`kind`, `docof`) the module derives, and states.
    let inputs_now_vec = ProgramFields::input_names(&*v);
    let inputs_now: rustc_hash::FxHashSet<&str> = inputs_now_vec.iter().map(String::as_str).collect();
    let fallback = |rel: &str| lower::core::is_core(rel) && !ProgramFields::declares(&*lowered, rel) && inputs_now.contains(rel);
    let helpers: BTreeSet<&str> = parts.helpers.iter().map(String::as_str).collect();
    let mut b = super::program_image::Builder::base();
    for r in v.rules() {
        let head = v.rel_name(r.head().rel());
        if helpers.contains(head) || !tail_union.holds_rule(r.hash(), head) {
            b.copy(&v, r);
        }
    }
    for d in v.decls() {
        let rel = v.text(d.name());
        if fallback(rel) {
            continue;
        }
        let same_as_union = tail_union.decls.get(rel).is_some_and(|ud| {
            ud.iter()
                .map(|(c, t)| (c.as_str(), t.as_str()))
                .eq(d.cols().map(|(c, t)| (v.text(c), v.text(t))))
        });
        if own.decl_of(rel).is_some() || !same_as_union {
            let pairs: Vec<(&str, &str)> = d.cols().map(|(c, t)| (v.text(c), v.text(t))).collect();
            b.fields().declare(rel, &pairs);
        }
    }
    for rel in ProgramFields::fact_names(&*v) {
        if ProgramFields::states_facts(&*own, &rel) || !tail_union.facts.contains(rel.as_str()) {
            b.fields().set_facts(&rel, &ProgramFields::fact_rows(&*v, &rel));
        }
    }
    for rel in &inputs_now_vec {
        if !tail_union.inputs.contains(rel.as_str()) && !fallback(rel) {
            b.fields().add_input(rel);
        }
    }
    for rel in ProgramFields::output_names(&*v) {
        if !tail_union.outputs.contains(rel.as_str()) {
            b.fields().add_output(&rel);
        }
    }
    let program = |r: &str| !r.starts_with("module_");
    let mut about = v.about_kept(&program);
    for (name, rows) in about.iter_mut() {
        if let Some(set) = tail_union.held_about_sets.get(name) {
            rows.retain(|row| !set.contains(row));
        } else if let Some(there) = tail_union.held_about.get(name) {
            rows.retain(|row| !there.contains(row));
        }
    }
    // Settings are a list, each row with its place in it (`setting(k, key, text)`), and the place depends on the
    // link's order: the tail states the settings its link holds beyond its scope's union, by key and text, each as
    // often as it is beyond. Compared as rows, a scope's `.cache` was stated again in each module that reads it, and
    // named twice where they are linked (`the_git_programs_read_their_library_once`).
    about.remove("setting");
    about.retain(|_, rows| !rows.is_empty());
    b.fields().set_about(&about);
    let mut there = tail_union.settings_counts.clone();
    let beyond: Vec<(String, String)> = ProgramFields::settings(&*v)
        .into_iter()
        .filter(|s| match there.get_mut(s) {
            Some(count) if *count > 0 => {
                *count -= 1;
                false
            }
            _ => true,
        })
        .collect();
    if !beyond.is_empty() {
        b.fields().set_field(super::program_facts::Field::Settings(&beyond));
    }
    lower::Module::of_parts(parts, b.base_version().map_err(Error::Syntax)?)
}

/// The alias the library linked from modules `keys` is kept under.
/// The values of the switches that change lowering (`plan::corpus::COMBINING`: `RERAIL_NODE_SOURCES` in
/// `on_request::SourcesOnRequest`, `RERAIL_NODE_IDS` in the ids a lowering reads), for an image's
/// key: an image lowered under one value is not another's. Only those set: an unset switch keeps the key every run
/// has had, and the engine's shipped images (decision 0264) with it.
fn switched(bytes: &mut Vec<u8>) {
    for switch in super::plan::corpus::COMBINING {
        if let Some(v) = crate::code_rule_dsl::logic::profile::var_os(switch) {
            bytes.extend_from_slice(format!("\0{switch}={}", v.to_string_lossy()).as_bytes());
        }
    }
}

fn linked_key(keys: &[crate::content_store::HashKey]) -> crate::content_store::HashKey {
    let mut bytes = format!("rerail linked library {}\0{}\0", super::program_image::FORMAT, crate::code_rule_dsl::build_ids::engine()).into_bytes();
    switched(&mut bytes);
    for k in keys {
        bytes.extend_from_slice(&k.sha256_bytes().unwrap_or_default());
    }
    crate::content_store::HashKey::sha256(&bytes)
}

/// The alias a program's image is kept under (`Text::lower_in`): its text and the keys of the modules in its scope.
fn program_key(src: &str, scope: &[crate::content_store::HashKey]) -> crate::content_store::HashKey {
    let digest = crate::content_store::HashKey::sha256(src.as_bytes()).sha256_bytes().unwrap_or_default();
    let mut bytes = format!("rerail program image {}\0{}\0", super::program_image::FORMAT, crate::code_rule_dsl::build_ids::engine()).into_bytes();
    switched(&mut bytes);
    bytes.extend_from_slice(&digest);
    bytes.push(0);
    for k in scope {
        bytes.extend_from_slice(&k.sha256_bytes().unwrap_or_default());
    }
    crate::content_store::HashKey::sha256(&bytes)
}

/// A program text read once for what a run needs of it besides its rules (`plan::corpus::run_with_options`): its
/// statements, and the seed phase 0 derives its include graph from. Once every text's graph is derived
/// (`phase0::graphs`, one run for all of them), [`TextRead::resolved`] gives its library files, the relations it
/// declares and the phase it names. The whole-run cutoff, its record and the texts' digest take these; none reads a
/// text again (each parsed a pack's 278 texts again, about eight times a process).
pub struct TextRead {
    /// `None` for a text that includes nothing, or while phase 0 itself runs (`text_seed`).
    pub seed: Option<super::plan::corpus::phase0::Seed>,
    pub(in crate::code_rule_dsl) statements: Statements,
}

/// What [`TextRead::resolved`] reads off a text: its library files (includes resolved, `core.rerail` first unless the
/// text is in T's shape, and the engine's own library programs), the relations it and its includes declare, and the
/// phase it names itself (`.phase`).
pub struct TextNames {
    pub included: Vec<PathBuf>,
    pub names: Vec<String>,
    pub phase: Option<String>,
}

/// `src` parsed, and its seed (`TextRead`).
pub fn read_seed(src: &str) -> Result<TextRead, Error> {
    read_seed_of(src, None)
}

/// `read_seed`, off `file` when it is `src`'s parse (the text's read made it, `text_seed_read`).
pub fn read_seed_of(src: &str, file: Option<&std::sync::Arc<RrFile>>) -> Result<TextRead, Error> {
    use super::plan::corpus::phase0;
    let statements = match parse_of(src, file) {
        Some(f) => f.statements(),
        None => RrFile::read(src)?.statements(),
    };
    let includes: Vec<(i64, String)> = include_names(&statements).into_iter().enumerate().map(|(k, (n, _))| (k as i64, n)).collect();
    let seed = (!includes.is_empty() && !phase0::active()).then(|| {
        phase0::Seed::Text { t_shape: t_shape(&statements), includes, phases: phases_named(&statements) }
    });
    Ok(TextRead { seed, statements })
}

impl TextRead {
    /// The text's parse: what its masking and its templates read (`message_masked_of`), `None` for an empty text.
    pub fn file(&self) -> Option<std::sync::Arc<RrFile>> {
        self.statements.first_file().cloned()
    }

    /// The text's library files, names and phase, its includes resolved in the graph phase 0 derived for its seed.
    pub fn resolved(self) -> Result<TextNames, Error> {
        let (files, own) = if self.statements.iter().any(|s| is_include(&s)) { resolve(self.statements)? } else { (Vec::new(), self.statements) };
        let (mut names, mut phase) = (Vec::new(), None);
        for s in files.iter().flat_map(|(_, st)| st.iter()).chain(own.iter()) {
            match s.what() {
                Some(S::Decl(name)) => names.push(name.to_owned()),
                Some(S::Setting { key, text }) if key == "phase" && phase.is_none() => phase = Some(text.trim().to_owned()),
                _ => {}
            }
        }
        names.sort();
        names.dedup();
        let mut included: Vec<PathBuf> = files.into_iter().map(|(p, _)| p).collect();
        // The engine's own library programs, which the runner adds to a run (decision 0076's components).
        included.extend(ENGINE_FILES.iter().filter_map(|f| library().join(f).canonical().ok()));
        Ok(TextNames { included, names, phase })
    }
}

impl TextNames {
    /// A program already read: the relations it declares and the phase it names, and the engine's library programs
    /// (it includes nothing of its own: its libraries are in it), as a print of it reads (decision 0249).
    pub fn of_program(prog: &(impl super::program_image::fields::ProgramFields + ?Sized)) -> TextNames {
        let names = prog.declared_names();
        let phase = prog.setting_values("phase").into_iter().next();
        let included = ENGINE_FILES.iter().filter_map(|f| library().join(f).canonical().ok()).collect();
        TextNames { included, names, phase }
    }
}

/// The library files a program's text reads (`TextNames::included`): what a record of the run must check besides
/// the text (phase 0, t23). For a text read alone; a run reads its programs once (`read_seed`).
pub fn included_files(src: &str) -> Result<Vec<PathBuf>, Error> {
    Ok(read_seed(src)?.resolved()?.included)
}

/// The relations a program's text declares, its includes' with its own, and the phase it names itself
/// (`TextNames`): for a text read alone (a phase program found by name, `corpus::phases::phase_files`).
pub fn declared_names(src: &str) -> Result<(Vec<String>, Option<String>), Error> {
    let t = read_seed(src)?.resolved()?;
    Ok((t.names, t.phase))
}

/// `statements`' `#include`s resolved in the library: its files (`core.rerail` first unless the statements are in T's
/// shape, each once, includes first) and the statements without the includes.
///
/// Phase 0 resolves them (`plan::corpus::phase0`): `bootstrap.rerail`'s run loads each file as a document, and the
/// files are read here off their stored tapes, in the graph's order.
fn resolve(statements: Statements) -> Result<(Files, Statements), Error> {
    let (files, own, _) = resolve_shared(statements)?;
    Ok((files.into_iter().map(|(path, _, statements)| (path, statements.into_iter().filter(|s| !is_include(s)).collect())).collect(), own))
}

/// `resolve`, each file's statements (its includes still in them) with its bytes' digest.
type SharedFiles = Vec<(PathBuf, [u8; 32], Statements)>;

fn resolve_shared(statements: Statements) -> Result<(SharedFiles, Statements, Vec<PlannedModule>), Error> {
    use super::plan::corpus::phase0;
    if phase0::active() {
        let (files, own) = builtin_resolve(statements)?;
        let mut out = Vec::new();
        for (path, statements) in files {
            let (_, file) = read_shared(&path)?;
            out.push((path, file.sha256.unwrap_or_default(), statements));
        }
        return Ok((out, own, Vec::new()));
    }
    let (includes, own): (Statements, Statements) = statements.into_iter().partition(is_include);
    let names: Vec<(i64, String, usize)> = include_names(&includes).into_iter().enumerate().map(|(k, (name, line))| (k as i64, name, line)).collect();
    let g = phase0::graph(&phase0::Seed::Text { t_shape: t_shape(&own), includes: names.iter().map(|(k, n, _)| (*k, n.clone())).collect(), phases: phases_named(&own) })?;
    if let Some((_, at, name)) = g.missing.iter().find(|(f, _, _)| f == phase0::TEXT) {
        let line = names.iter().find(|(k, _, _)| k == at).map_or(0, |(_, _, l)| *l);
        return Err(Error::Syntax(format!("line {line}: #include {name:?}: no such file in the library")));
    }
    let mut order = Vec::new();
    g.order(phase0::TEXT, &mut order)?;
    let files = order
        .into_iter()
        .map(|p| {
            let (rr_file, file) = read_shared(&p)?;
            Ok((p, file.sha256.unwrap_or_default(), rr_file.statements()))
        })
        .collect::<Result<Vec<_>, Error>>()?;
    let plan = plan_of(&g)?;
    // The plan holds every file the text reads, each in one module.
    let planned: BTreeSet<&Path> = plan.iter().flat_map(|m| m.files.lines().map(Path::new)).collect();
    if let Some((path, digest, _)) = files.iter().find(|(p, _, _)| !planned.contains(p.as_path())) {
        let hex: String = rerail_prof::code_rule_dsl::prof::lower_hex(&digest[..]);
        let modules: Vec<String> = g.plan.iter().map(|(name, m)| format!("{name} (rank {})", m.rank)).collect();
        return Err(Error::Syntax(format!(
            "{}: in no module of phase 0's plan (decision 0639 §1): its digest {hex}, the plan's modules {modules:?}, their files {planned:?}, the graph's digests of {:?}",
            path.display(),
            g.digests.keys().collect::<Vec<_>>()
        )));
    }
    Ok((files, own, plan))
}

/// A module of a text's or a library's plan (decision 0639 §1), as phase 0's lowering request names it: its key, its
/// files (paths, one a line, in its name's order), its scope's keys (comma-separated) and its scope's files.
#[derive(Clone, Debug)]
pub struct PlannedModule {
    pub key: String,
    pub files: String,
    pub scope: String,
    pub reached: String,
    /// Its tail key (`p0_tail_key`), and its scope's (comma-separated, in their key's order).
    pub tail: String,
    pub scope_tails: String,
    /// Its scope's keys in link order (`p0_scope_order`): by rank, then name.
    pub linked: String,
}

impl PlannedModule {
    /// The module: its image, read where phase 0 kept it, or lowered here, where phase 0 could not lower it, to give
    /// its error in the place of the program that reads it.
    pub fn module(&self) -> Result<lower::Module, Error> {
        if let Some((m, _)) = planned_module(&self.key) {
            return Ok(m);
        }
        lower_planned_module(&self.key, &self.files, &self.scope, &self.reached)?;
        planned_module(&self.key).map(|(m, _)| m).ok_or_else(|| Error::Syntax(format!("module {}: lowered, and not held", self.key)))
    }

    /// The module tailed (decision 0639 §6a), read where phase 0 kept it, or tailed here, as `module` lowers it.
    pub fn tailed(&self) -> Result<lower::Module, Error> {
        if let Some((m, _)) = planned_tailed(&self.tail) {
            return Ok(m);
        }
        tail_planned_module(&self.tail, &self.key, &self.files, &self.scope, &self.reached, &self.scope_tails, &self.linked)?;
        planned_tailed(&self.tail).map(|(m, _)| m).ok_or_else(|| Error::Syntax(format!("module {}: tailed, and not held", self.key)))
    }
}

/// Graph `g`'s modules in link order (decision 0639 §1: by rank, then by name), each as its lowering request names it.
fn plan_of(g: &super::plan::corpus::phase0::Graph) -> Result<Vec<PlannedModule>, Error> {
    use super::plan::corpus::phase0::PlanModule;
    let hex = |d: &[u8; 32]| rerail_prof::code_rule_dsl::prof::lower_hex(&d[..]);
    // Each digest's file, by path: a module's name lists its files' digests. One path per digest, so two spellings of
    // the same file (or two identical copies in one graph) never read its statements twice into one module.
    let mut at: std::collections::BTreeMap<String, &Path> = std::collections::BTreeMap::new();
    for (p, d) in &g.digests {
        at.entry(hex(d)).and_modify(|cur| {
            if p.as_path() < *cur {
                *cur = p.as_path();
            }
        }).or_insert(p.as_path());
    }
    let files_of = |name: &str| -> Result<Vec<(String, &Path)>, Error> {
        let digests: BTreeSet<&str> = PlanModule::members(name).collect();
        let mut out = Vec::new();
        for d in digests {
            let path = at.get(d).ok_or_else(|| Error::Syntax(format!("module {name}: no file of digest {d} in its graph")))?;
            out.push((d.to_owned(), *path));
        }
        Ok(out)
    };
    let lines = |fs: Vec<(String, &Path)>| fs.iter().map(|(_, p)| p.display().to_string()).collect::<Vec<_>>().join("\n");
    let mut order: Vec<(&String, &PlanModule)> = g.plan.iter().collect();
    order.sort_by(|(a, x), (b, y)| (x.rank, a).cmp(&(y.rank, b)));
    order
        .into_iter()
        .map(|(name, m)| {
            let scope: BTreeSet<&str> = m.scope.iter().map(|s| g.plan.get(s).map(|r| r.key.as_str()).ok_or_else(|| Error::Syntax(format!("module {name}: its scope's {s} is not planned")))).collect::<Result<_, _>>()?;
            let mut reached = Vec::new();
            for s in &m.scope {
                reached.extend(files_of(s)?);
            }
            reached.sort();
            let tails: BTreeSet<&str> = m.scope.iter().filter_map(|s| g.plan.get(s)).map(|r| r.tail.as_str()).collect();
            let mut linked: Vec<(i64, &str, &str)> = m.scope.iter().filter_map(|s| g.plan.get(s).map(|r| (r.rank, s.as_str(), r.key.as_str()))).collect();
            linked.sort();
            let linked = linked.into_iter().map(|(_, _, k)| k).collect::<Vec<_>>().join(",");
            Ok(PlannedModule { key: m.key.clone(), files: lines(files_of(name)?), scope: scope.into_iter().collect::<Vec<_>>().join(","), reached: lines(reached), tail: m.tail.clone(), scope_tails: tails.into_iter().collect::<Vec<_>>().join(","), linked })
        })
        .collect()
}

/// A text's own statements lowered as one module against its library's modules `plan`, read from their images, and
/// linked after them (decision 0639): the program `lower_statements_version` makes of them all, its library's walk
/// made once.
fn linked_from_plan(plan: &[PlannedModule], files: &SharedFiles, own: Statements) -> Result<std::sync::Arc<super::program_image::Version>, Error> {
    let scope_keys: Vec<String> = plan.iter().map(|m| m.key.clone()).collect();
    let mut loaded_modules: Option<Vec<lower::Module>> = None;
    let load_modules = |slot: &mut Option<Vec<lower::Module>>| -> Result<Vec<lower::Module>, Error> {
        if let Some(m) = slot.as_ref() {
            return Ok(m.clone());
        }
        let _s = crate::code_rule_dsl::logic::profile::span(|| "a text's modules, from their images".into());
        let mods: Vec<lower::Module> = plan.iter().map(PlannedModule::module).collect::<Result<_, _>>()?;
        *slot = Some(mods.clone());
        Ok(mods)
    };
    let seeds = cached_planned_seeds(&scope_keys, || load_modules(&mut loaded_modules))?;
    let own: Statements = own.into_iter().filter(|s| !is_include(s)).collect();
    let extra_edits = if own.iter().any(|s| s.has_edits()) {
        lower::edits::rules_of_statements(files.iter().flat_map(|(_, _, f)| f.iter()))
    } else {
        Default::default()
    };
    let own = {
        let _s = crate::code_rule_dsl::logic::profile::span(|| "a text's own module lowered".into());
        lower::lower_module_seeded_written_with_edits(own, &seeds, &extra_edits)?
    };
    // The library's union of its tails, made once for its modules in this process (decision 0639 §4).
    let tail_keys: Vec<String> = plan.iter().map(|m| m.tail.clone()).collect();
    let key = (image_store_path(), tail_keys.clone());
    let held = crate::code_rule_dsl::logic::profile::shared::<LinkedLibraries>();
    let library = held.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(&key).cloned();
    let library = match library {
        Some(l) => l,
        None => {
            let tailed: Vec<lower::Module> = {
                let _s = crate::code_rule_dsl::logic::profile::span(|| "a text's modules' tails, from their images".into());
                plan.iter().map(PlannedModule::tailed).collect::<Result<_, _>>()?
            };
            let _s = crate::code_rule_dsl::logic::profile::span(|| "a library's union of its modules' tails (lower::link_library)".into());
            let l = std::sync::Arc::new(lower::link_library(tailed)?);
            let mut g = held.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            std::sync::Arc::clone(g.entry(key).or_insert(l))
        }
    };
    let scope_base = cached_tail_scope(&scope_keys, || load_modules(&mut loaded_modules))?;
    drop(loaded_modules);
    let tail_union = {
        let uheld = crate::code_rule_dsl::logic::profile::shared::<TailUnionBases>();
        get_or_build_keyed(&uheld.0, (image_store_path(), tail_keys), || {
            if plan.is_empty() {
                let empty = super::program_image::Builder::base().base_version().map_err(Error::Syntax)?;
                Ok(TailUnionBase::from_version(empty, false))
            } else {
                let union = library.with(None)?.version;
                Ok(TailUnionBase::from_version(union, true))
            }
        })?
    };
    let own = tail_module_with_bases(&scope_base, &tail_union, own)?;
    // The own module's relations: its rules' heads and its declarations, whose components the program checks.
    let own_rels: std::collections::BTreeSet<String> = {
        let v = own.version();
        v.rules().map(|r| v.rel_name(r.head().rel()).to_owned()).chain(super::program_image::fields::ProgramFields::declared_names(&**v)).collect()
    };
    let linked = {
        let _s = crate::code_rule_dsl::logic::profile::span(|| "the link: a text's own module onto its library's union".into());
        library.with(Some(own))?
    };
    // The program's steps: the downward ones over the union, then those after them (E13, E16).
    let _s = crate::code_rule_dsl::logic::profile::span(|| "the lowering's tail: the program's steps".into());
    tail_steps_in(linked.version, false, linked.lowered, None, &program_steps(), Some(&own_rels)).map(|t| t.version)
}

/// Each library's union (`lower::LinkedLibrary`) made in this process, by the image store and its modules' plan keys.
#[derive(Default)]
struct LinkedLibraries(std::sync::Mutex<std::collections::HashMap<(Option<PathBuf>, Vec<String>), std::sync::Arc<lower::LinkedLibrary>>>);

/// The phase programs a text's own declarations name (`<phase>__<export>`, as `phases::phase_files` reads them): not
/// its own phase (`.phase`), a typing program's or the engine's (`typing_`, `rr_`). Phase 0 resolves them with its
/// includes (`p0_text_phase`), so the run's rule files are listed without reading a module again (decision 0246).
pub fn phases_named(statements: &Statements) -> Vec<String> {
    let own = statements.iter().find_map(|s| match s.what()? {
        S::Setting { key: "phase", text } => Some(text.trim().to_owned()),
        _ => None,
    });
    let mut out: Vec<String> = statements
        .iter()
        .filter_map(|s| match s.what()? {
            S::Decl(name) => name.split_once("__").map(|(phase, export)| (phase.to_owned(), export.is_empty())),
            _ => None,
        })
        .filter(|(phase, no_export)| !phase.is_empty() && !no_export && own.as_deref() != Some(phase.as_str()) && !phase.starts_with("typing_") && !phase.starts_with("rr_"))
        .map(|(phase, _)| phase)
        .collect();
    out.sort();
    out.dedup();
    out
}

/// The engine's own library programs a run is given besides its includes (`TextNames::included`), canonical.
pub fn engine_files() -> Vec<PathBuf> {
    ENGINE_FILES.iter().filter_map(|f| library().join(f).canonical().ok()).collect()
}

/// The seed phase 0 starts from for a program text: whether it is in T's shape, and the names it includes. `None`
/// for a text that includes nothing, or while phase 0 itself runs.
pub fn text_seed(src: &str) -> Result<Option<super::plan::corpus::phase0::Seed>, Error> {
    Ok(text_seed_read(src)?.0)
}

/// `text_seed`, and the text's parse where it made one: the run's read of the text takes it (`read_seed_of`), as its
/// masking and its templates do (`message_masked_of`), where each parsed the text again.
pub fn text_seed_read(src: &str) -> Result<(Option<super::plan::corpus::phase0::Seed>, Option<std::sync::Arc<RrFile>>), Error> {
    use super::plan::corpus::phase0;
    // An include is the lexer's `#include` (`syntax::Tok::Hash`): a text without those letters includes nothing.
    // A printed program, its includes resolved, is not read for it; its parse errors are its parse's to report.
    if phase0::active() || !src.contains("#include") {
        return Ok((None, None));
    }
    // Read once a run: the run hands its texts' graph digests to its combines (`corpus::run_handed`).
    read_text_seed(src)
}

fn read_text_seed(src: &str) -> Result<(Option<super::plan::corpus::phase0::Seed>, Option<std::sync::Arc<RrFile>>), Error> {
    use super::plan::corpus::phase0;
    // The letters may stand in a string, a pattern or a comment, which are not directives: the lexer's tokens say,
    // before another syntax tree is made for a program without includes.
    let lexed = syntax::lex(src);
    if lexed.error.is_none() && !lexed.toks.iter().any(|(t,_,_)| matches!(t, syntax::Tok::Hash(_))) {
        return Ok((None, None));
    }
    let file = RrFile::read(src)?;
    let statements = file.statements();
    let names: Vec<(i64, String)> = include_names(&statements).into_iter().enumerate().map(|(k, (n, _))| (k as i64, n)).collect();
    if names.is_empty() || phase0::active() {
        return Ok((None, Some(file)));
    }
    Ok((Some(phase0::Seed::Text { t_shape: t_shape(&statements), includes: names, phases: phases_named(&statements) }), Some(file)))
}

/// A program file's names, each with its place as `bootstrap.rerail` gives a loaded file's (`p0_names`: the include's
/// first byte in the text, its `node`'s start), whether it is in T's shape (it declares `doc`: no `core.rerail` of its own), and
/// the phase programs its declarations name: for phase 0's graph of the file made of its modules'
/// (`phase0::composed`).
pub(in crate::code_rule_dsl) fn includes_and_phases(src: &str) -> Result<(Vec<(i64, String)>, bool, Vec<String>), Error> {
    let file = RrFile::read(src)?;
    let statements = file.statements();
    let mut names = Vec::new();
    for st in &statements {
        if let Some(S::Include(name)) = st.what() {
            names.push((st.start() as i64, name));
        }
    }
    Ok((names, t_shape(&statements), phases_named(&statements)))
}

/// The program's module graph's digest (`phase0::Graph::digest`): what its text is a function of besides itself.
/// `None` for a text that includes nothing.
pub fn graph_digest(src: &str) -> Result<Option<[u8; 32]>, Error> {
    match text_seed(src)? {
        Some(seed) => Ok(Some(super::plan::corpus::phase0::graph(&seed)?.digest())),
        None => Ok(None),
    }
}

/// The resolution phase 0's own program (`bootstrap.rerail`) is read with: the library, then beside the includer.
fn builtin_resolve(statements: Statements) -> Result<(Files, Statements), Error> {
    let (includes, own): (Statements, Statements) = statements.into_iter().partition(is_include);
    let core = library().join("core.rerail").canonical().map_err(|e| Error::Syntax(format!("core.rerail: {e}")))?;
    let (mut out, mut read_files, mut seen) = (Vec::new(), Vec::new(), Vec::new());
    if t_shape(&own) {
        seen.push(core);
    } else {
        visit(&core, &mut out, &mut read_files, &mut seen, false, &mut |_, _| {})?;
    }
    for (name, line) in include_names(&includes) {
        let path = library().join(&name);
        if !path.exists() {
            return Err(Error::Syntax(format!("line {line}: #include {name:?}: no such file in the library")));
        }
        visit(&path, &mut out, &mut read_files, &mut seen, true, &mut |_, _| {})?;
    }
    Ok((out, own))
}


/// The compiler's named policy headers and settings, without reparsing rule source in a host adapter.
pub fn metadata(program: &(impl super::program_image::fields::ProgramFields + ?Sized)) -> Result<serde_json::Value, Error> {
    use syntax::Tok;
    let mut policies = program.policies();
    // A program's passes (decision 0597: `.context` and `.from` as written, `.pass` as made) are its structure, not
    // its metadata: a pack's member's header holds its library's as written, its run alone the made ones. So are its
    // relations' Rust forms (`.form`), which the passes make again for their instances (`contexts`).
    let settings: Vec<(String, String)> = program.settings().into_iter().filter(|(key, _)| !matches!(key.as_str(), "context" | "from" | "pass" | "form")).collect();
    for (_, text) in settings.iter().filter(|(key, _)| key == "policy") {
        let tokens = syntax::tokens(text)?;
        let Some((Tok::Str(id), _, _)) = tokens.first() else {
            return Err(Error::Syntax("policy metadata requires a quoted identifier".to_owned()));
        };
        let revision = tokens.windows(2).find_map(|pair| match (&pair[0].0, &pair[1].0) {
            (Tok::Id(key), Tok::Num(n)) if *key == "revision" => Some(*n),
            _ => None,
        });
        policies.push(serde_json::json!({"id": id, "revision": revision}));
    }
    Ok(serde_json::json!({"policies": policies, "settings": settings}))
}

/// A lowered program run over files a caller gives (a test's), not found by walking a repository: its
/// `.scope` filter on findings is taken out, as `.scope given` leaves it out when lowering.
pub fn files_given(v: &std::sync::Arc<super::program_image::Version>) -> Result<std::sync::Arc<super::program_image::Version>, Error> {
    use super::program_facts::Field;
    use super::program_image::{Builder, LitRef, Rewrite, fields::ProgramFields};
    const FILTER: [&str; 3] = ["rr_scope_drop", "rr_scope_in", "rr_report_in"];
    struct Unfiltered<'a>(&'a super::program_image::Version);
    impl Rewrite for Unfiltered<'_> {
        fn keep(&mut self, l: LitRef<'_>) -> bool {
            !l.atom().is_some_and(|a| FILTER.contains(&self.0.rel_name(a.rel())))
        }
    }
    let mut b = Builder::derive(v);
    for r in v.rules().filter(|r| !FILTER.contains(&v.rel_name(r.head().rel()))) {
        b.rewrite(v, r, &mut Unfiltered(v)).finish().map_err(Error::Syntax)?;
    }
    for f in FILTER.iter().filter(|f| v.declares(f)) {
        b.fields().undeclare(f);
    }
    let mut settings = ProgramFields::settings(&**v);
    settings.push(("scope".to_owned(), "given".to_owned()));
    b.fields().set_field(Field::Settings(&settings));
    b.fields().set_field(Field::DocScopes(None));
    Ok(b.finish().map_err(Error::Syntax)?.0)
}

/// A program's `.rerail` file, with what it includes.
pub fn parse_file_version(path: &Path) -> Result<std::sync::Arc<super::program_image::Version>, Error> {
    read_file(path).map(|(program, _)| program)
}

/// A library file a program read: decision 0044's seeded fact `library_file(path, hash)`. `sha256`
/// is of the file's bytes, or `None` where an `#include` looked and found no file (a file
/// appearing there changes what the program reads).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryFile {
    pub path: PathBuf,
    pub sha256: Option<[u8; 32]>,
}

impl LibraryFile {
    /// The file as it is now, by phase 0's observer: one `stat`, and a read only when it changed.
    pub fn now(path: &Path) -> Self {
        Self { path: path.to_owned(), sha256: super::plan::corpus::observe(|o| o.digest(path)) }
    }

    /// The seeded fact, for a file that exists.
    // Read by the runner's record when it seeds the store (0044 step 2).
    #[allow(dead_code)]
    pub fn fact(&self) -> Option<String> {
        let hash = self.sha256?;
        let hex = rerail_prof::code_rule_dsl::prof::lower_hex(&hash[..]);
        Some(format!("library_file({}, \"sha256:{hex}\").", quote(&self.path.to_string_lossy())))
    }
}

/// The program of a `.rerail` file and the library files it read or probed, in reading order (core.rerail, then
/// each file before what it includes).
///
/// The lowered program is a derivation of those files (0044 §4): it is kept for the process and
/// reused while every file it read hashes the same, so only an edit to a file it read (or a
/// file appearing where an include looked) reads and lowers it again.
/// The relations `core.rerail` declares for libraries to derive for the engine to read: the documents they load (t21 E2),
/// and the values a rule states its options take (`option_takes`, which `describeRr` reads; decision 0720 §1).
pub const LIBRARY_DERIVED: [&str; 2] = ["load", "option_takes"];
/// The relations `core.rerail` declares that one library file derives, and that file (decision 0483: the reference graph).
/// A definition's symbol (`reference_def`) is `python/references-defs.rerail`'s, and the graph itself is
/// `python/references.rerail`'s rules.
pub const DERIVED_BY: [(&str, &str); 3] = [
    ("reference_def", "python/references-defs.rerail"),
    ("reference_edge", "python/references.rerail"),
    ("reference_open", "python/references.rerail"),
];
/// The library's programs the engine adds to a run itself (decision 0076's import components).
const ENGINE_FILES: [&str; 1] = ["components.rerail"];

pub fn read_file(path: &Path) -> Result<(std::sync::Arc<super::program_image::Version>, Vec<LibraryFile>), Error> {
    read_file_after(path, None)
}

pub fn read_file_after(path: &Path, inspected: Option<&[LibraryFile]>) -> Result<(std::sync::Arc<super::program_image::Version>, Vec<LibraryFile>), Error> {
    let read = inspect_file_after(path, inspected)?;
    Ok((read.program, read.files))
}

/// A rule file's program as `inspect_file_after` reads it: its version, the library files it read, and, for a policy
/// read from a Git view, the inputs its include graph is kept under.
pub struct ReadProgram {
    pub program: std::sync::Arc<super::program_image::Version>,
    pub files: Vec<LibraryFile>,
    pub git: Option<GitPolicyInputs>,
}

/// A repeated inspection in the same catalog can use the reader's current in-process program.
/// Execution attaches the inspected graph to its destination store, including after collection.
pub fn inspect_file_after(path: &Path, inspected: Option<&[LibraryFile]>) -> Result<ReadProgram, Error> {
    if let Some(root) = crate::git_workspace::snapshot::view_root(path) {
        return git_policy::read(&root, path);
    }
    let (program, files) = read_worktree_file(path, inspected)?;
    Ok(ReadProgram { program, files, git: None })
}

fn read_worktree_file(path: &Path, inspected: Option<&[LibraryFile]>) -> Result<(std::sync::Arc<super::program_image::Version>, Vec<LibraryFile>), Error> {
    use std::collections::HashMap;
    use std::sync::Mutex;
    // The shared object's lowered programs (decision 0442).
    #[derive(Default)]
    struct Programs(Mutex<HashMap<(PathBuf, PathBuf), (Vec<LibraryFile>, std::sync::Arc<super::program_image::Version>)>>);
    let key = path.canonical().map_err(|e| Error::Syntax(format!("{}: {e}", path.display())))?;
    let cache_held = crate::code_rule_dsl::logic::profile::shared::<Programs>();
    let cache = &cache_held.0;
    let library = library_root();
    let entry = (key.clone(), library.clone());
    let cached = cache.lock().expect("the program cache").get(&entry)
        .filter(|(files, _)| crate::code_rule_dsl::prof::time("rr.inspect.inputs", || LibraryFile::inputs_match(files))).cloned();
    if let Some((files, program)) = cached {
        if inspected != Some(files.as_slice()) {
            retain_current_read(&key, &library, &files, &program);
        }
        files.iter().for_each(noted);
        crate::code_rule_dsl::prof::count("rr.program_reused", 1);
        return Ok((program, files));
    }
    // Decision 0275: rederived until a key hits. The file's sha (by its `stat` while that holds), then the entry kept
    // under its path and sha, taken while every file it read still reads as recorded (by `stat`, then sha).
    let kept = kept_program(&key, &library);
    if let Some((_, _, Some((program, files)))) = &kept {
        crate::code_rule_dsl::prof::count("rr.program_stored", 1);
        files.iter().for_each(noted);
        cache.lock().expect("the program cache").insert(entry, (files.clone(), program.clone()));
        return Ok((program.clone(), files.clone()));
    }
    // The kept statements alone copied from the process's (`read_shared`): each policy copied its libraries whole,
    // to drop most of them (`unreached_dropped`).
    let (shared, files) = program_shared(path)?;
    let own = path.canonical().unwrap_or_else(|_| path.to_owned());
    let statements = reached_statements(&own, &shared.iter().collect::<Vec<_>>());
    let program = lower_files_dropping(path, statements, false)?;
    // Kept behind the run (the store's writer), with what it read: the next run's check above.
    if let Some((entry, Some(store), None)) = kept {
        super::plan::corpus::combined::record_version(&store, "a rule file's program", &entry, &files, &program, &[]);
        super::plan::corpus::combined::read_before_the_run(entry);
    }
    cache.lock().expect("the program cache").insert(entry, (files.clone(), program.clone()));
    Ok((program, files))
}

/// `read_text(src)?.header()`, rederived until a key hits (decision 0275): the header kept under the text's bytes,
/// taken while every library file its includes read still reads as recorded (by `stat`, then sha). A batch reads
/// each policy's header before its run (`tools::policy_groups`): 44 policies parsed, checked and lowered again each
/// run, over the same libraries.
pub fn text_header(src: &str) -> Result<std::sync::Arc<super::program_image::Version>, Error> {
    use super::plan::corpus::combined;
    let (key, store, found) = kept_header(src);
    if let Some((program, files)) = found {
        crate::code_rule_dsl::prof::count("rr.header_stored", 1);
        files.iter().for_each(noted);
        combined::read_before_the_run(key);
        return Ok(program);
    }
    let text = read_text(src)?;
    let read: Vec<LibraryFile> = match &text.0 {
        Read::Plain(_) => Vec::new(),
        Read::Modular { files, .. } => files.iter().map(|(path, digest, _)| LibraryFile { path: path.clone(), sha256: Some(*digest) }).collect(),
    };
    let program = text.header()?;
    if let Some(store) = store {
        combined::record_version(&store, "a text's header", &key, &read, &program, &[]);
        combined::read_before_the_run(key);
    }
    Ok(program)
}

/// The entry of text `src`'s header: its key, the store it is kept in, and the header with its read record when the
/// store keeps one that still holds.
#[allow(clippy::type_complexity)]
fn kept_header(src: &str) -> ([u8; 32], Option<std::sync::Arc<crate::content_store::ContentStore>>, Option<(std::sync::Arc<super::program_image::Version>, Vec<LibraryFile>)>) {
    use super::plan::corpus::{combined, phases};
    let key = combined::text_header_key(src);
    let store = (super::plan::corpus::keeps_store() && !super::plan::corpus::phase0::active()).then(phases::reading_store).flatten();
    let found = store.as_ref().and_then(|store| {
        let _held = store.hold_collection().ok()?;
        store.settle(&combined::queued(&key));
        combined::lookup_read(store, &key).ok().flatten()
    });
    (key, store, found)
}

/// The header the store keeps for text `src`, when it still holds (`kept_header`): for the tests of decision 0275.
#[cfg(any(test, feature = "test-hooks"))]
pub fn kept_header_found(src: &str) -> Option<std::sync::Arc<super::program_image::Version>> {
    kept_header(src).2.map(|(program, _)| program)
}

/// The program and read record the store keeps for the rule file at `path` (canonical), when they still hold
/// (`kept_program`): for the tests of decision 0275.
#[cfg(any(test, feature = "test-hooks"))]
pub fn kept_program_found(path: &Path) -> Option<(std::sync::Arc<super::program_image::Version>, Vec<LibraryFile>)> {
    kept_program(path, &library_root()).and_then(|(_, _, found)| found)
}

/// Attach an inspected program to the store selected by its consumer. The inputs belong to that inspection.
pub fn retain_read_program(path: &Path, library: &Path, files: &[LibraryFile], program: &std::sync::Arc<super::program_image::Version>) {
    if LibraryFile::inputs_match(files) {
        retain_current_read(path, library, files, program);
    }
}

fn retain_current_read(path: &Path, library: &Path, files: &[LibraryFile], program: &std::sync::Arc<super::program_image::Version>) {
    use super::plan::corpus::combined;
    let Some(sha) = files.iter().find(|file| file.path == path).and_then(|file| file.sha256) else { return };
    let Some((key, Some(store))) = rule_file_store(path, library, &sha) else { return };
    let Ok(_held) = crate::code_rule_dsl::prof::time("rr.inspect.collection_lease", || store.hold_collection()) else { return };
    crate::code_rule_dsl::prof::time("rr.inspect.settle", || store.settle(&combined::queued(&key)));
    if !combined::retains_read(&store, &key, files).unwrap_or(false) {
        combined::record_version(&store, "a rule file's program", &key, files, program, &[]);
    }
    combined::read_before_the_run(key);
}

fn rule_file_store(path: &Path, library: &Path, sha: &[u8; 32]) -> Option<([u8; 32], Option<std::sync::Arc<crate::content_store::ContentStore>>)> {
    use super::plan::corpus::{combined, phases};
    if !super::plan::corpus::keeps_store() || super::plan::corpus::phase0::active() { return None; }
    Some((combined::rule_file_key(path, library, sha), crate::code_rule_dsl::prof::time("rr.inspect.store", phases::reading_store)))
}

/// The entry of the rule file at `path` and the program whose recorded inputs still hold.
#[allow(clippy::type_complexity)]
fn kept_program(path: &Path, library: &Path) -> Option<([u8; 32], Option<std::sync::Arc<crate::content_store::ContentStore>>, Option<(std::sync::Arc<super::program_image::Version>, Vec<LibraryFile>)>)> {
    use super::plan::corpus::combined;
    let sha = super::plan::corpus::observe(|o| o.digest(path))?;
    let (key, store) = rule_file_store(path, library, &sha)?;
    let found = if let Some(store) = &store {
        let _held = store.hold_collection().ok()?;
        store.settle(&combined::queued(&key));
        combined::lookup_read(store, &key).ok().flatten()
    } else {
        None
    };
    if found.is_some() {
        combined::read_before_the_run(key);
    }
    Some((key, store, found))
}

/// A file's program from its modules' statements (`program`): its names checked, its own rules grounded, and lowered,
/// as `read_file` reads it. Testing mode (`rr::testing`, decision 0130) gives the file's statements with a test's
/// spliced in.
pub fn lower_files(path: &Path, statements: Files) -> Result<std::sync::Arc<super::program_image::Version>, Error> {
    lower_files_dropping(path, statements, true)
}

/// `lower_files`, with the unreached clauses of included files dropped first (`drop`) or lowered too.
pub fn lower_files_dropping(path: &Path, statements: Files, drop: bool) -> Result<std::sync::Arc<super::program_image::Version>, Error> {
    let key = crate::git_workspace::snapshot::canonicalize(path).map_err(|e| Error::Syntax(format!("{}: {e}", path.display())))?;
    check_names(&statements, false)?;
    // The file's own rules grounded (`refuse_ungrounded`), its includes' `fix` relations given.
    let own_path = key.clone();
    let given: BTreeSet<String> = statements.iter().filter(|(p, _)| *p != own_path).flat_map(|(_, s)| check::fix_relations(s)).collect();
    for (_, own) in statements.iter().filter(|(p, _)| *p == own_path) {
        refuse_ungrounded(own, &given)?;
    }
    // The included files' clauses nothing in the program reaches: dropped before they are checked and lowered.
    let statements = if drop { unreached_dropped(&own_path, statements) } else { statements };
    token_reads::refuse(&statements)?;
    // The relations an included file declares are the library's: canonical, one copy however many policies of a
    // combined run include it (decision 0091). Printed as `.global library …`, so a program's text keeps that.
    let core = library().join("core.rerail").canonical().map_err(|e| Error::Syntax(format!("core.rerail: {e}")))?;
    let library: Vec<String> = statements
        .iter()
        .filter(|(file, _)| *file != core && *file != key)
        .flat_map(|(_, statements)| statements)
        .filter_map(|s| if let Some(S::Decl(name)) = s.what() { Some(name.to_owned()) } else { None })
        .collect();
    let program = lower_statements_version(statements.into_iter().flat_map(|(_, statements)| statements).collect())?;
    if library.is_empty() {
        return Ok(program);
    }
    let mut b = super::program_image::Builder::on(&program);
    b.fields().add_setting(super::front::GLOBAL, &format!("{} {}", super::front::LIBRARY, library.join(", ")));
    b.finish().map(|(v, _)| v).map_err(Error::Syntax)
}

/// `statements` less the included files' clauses that nothing in the program reaches. Of the 44 data-layer
/// policies' rules, 76% were lowered (with the libraries' whole) and then pruned (`preparation::Prune`): reading a policy
/// was the largest part of a batch's setup (`lower_files`, 16% of the main thread). Kept whole: the file itself,
/// `core.rerail` and the engine's files (lowering reads their relations by name), and every item but a clause. A clause
/// of another file is kept when one of its heads is reached: named by the file itself (each identifier of each of
/// its items, so none is missed), by another file's output, violation or setting, by the engine (`LIBRARY_DERIVED`),
/// by its own body when that makes a request (`asks`), or read by a kept clause. Every clause for a relation is kept with any, so a library relation is the same in each
/// program that reaches it (decision 0091). `preparation::Prune` of the program lowered from these is the same as of the whole
/// (`dropping_unreached_clauses_prunes_to_the_same_program`).
pub fn unreached_dropped(own: &Path, statements: Files) -> Files {
    reached_statements(own, &statements.iter().map(|(p, s)| (p, s.iter().collect())).collect::<Vec<_>>())
}

/// Whether a read of `name` makes a request when lowered (`lower`'s demands): the file system's relations (`WORLD`), a
/// guest's (`parsed`, `sub_tape`) and a tape operation's (`parse_of`, `splice_of`, and `@parse`, `@splice`, which
/// lower to them). What is asked for is made for every reader, not the asking clause alone.
fn asks(name: &str) -> bool {
    WORLD.iter().any(|(r, _)| *r == name) || matches!(name, "parsed" | "sub_tape" | "parse_of" | "splice_of" | "parse" | "splice")
}

/// `unreached_dropped` of statements held elsewhere (`read_shared`'s): only the kept are copied.
fn reached_statements(own: &Path, statements: &[(&PathBuf, Statements)]) -> Files {
    fn idents(text: &str, out: &mut BTreeSet<String>) {
        out.extend(text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).filter(|w| w.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')).map(str::to_owned));
    }
    // What a clause reads, off its tape: its body's and edits' names, or (`whole`) its heads' too.
    fn reads(s: &Stmt, whole: bool, out: &mut BTreeSet<String>) {
        let (t, n) = s.tape();
        if whole {
            t.names_in(n, out);
            return;
        }
        for c in t.all(n, tape::Field::Body).chain(t.all(n, tape::Field::Edit)) {
            t.names_in(c, out);
        }
    }
    let whole: Vec<PathBuf> = ["core.rerail"].iter().chain(ENGINE_FILES.iter()).filter_map(|f| library().join(f).canonical().ok()).chain(std::iter::once(own.to_owned())).collect();
    // The relations a library derives for the engine to read (`LIBRARY_DERIVED`: loads) are reached: no rule
    // reads them, and the corpus run makes them outputs (`corpus::run_observed`'s requests). Dropped, a library's
    // `load(…)` asked for no document, and no import was resolved.
    let mut reached: BTreeSet<String> = LIBRARY_DERIVED.iter().map(|r| (*r).to_owned()).collect();
    // Each other file's clauses by head: (file, statement) indices.
    let mut by_head: std::collections::HashMap<String, Vec<(usize, usize)>> = std::collections::HashMap::new();
    for (f, (file, items)) in statements.iter().enumerate() {
        let kept_whole = whole.contains(file);
        for (s, st) in items.iter().enumerate() {
            let st = &st;
            match st.what() {
                Some(S::Clause) if !kept_whole => {
                    let heads = st.heads();
                    heads.iter().for_each(|h| by_head.entry((*h).to_owned()).or_default().push((f, s)));
                    // A clause whose reads make requests (`asks`) is reached though nothing reads its heads: the engine
                    // answers its request for every reader (`python/modules.rerail`'s `py_listed` lists the directories the
                    // other rules read entries of).
                    let mut read = BTreeSet::new();
                    reads(st, false, &mut read);
                    if read.iter().any(|r| asks(r)) {
                        reached.extend(heads.iter().map(|h| (*h).to_owned()));
                    }
                }
                Some(S::Clause) => reads(st, true, &mut reached),
                // What another file declares reads nothing (`.decl`, `.input`, `.stored`, `.functor`, `.type`, `.edit`):
                // its relations are reached only when read. Its outputs, violations and settings are read.
                Some(S::Decl(_) | S::Functor(_) | S::Type(_) | S::Edit(_) | S::Lattice(_) | S::Include(_) | S::Io { output: false }) if !kept_whole => {}
                // A rule's join shape (`.shape`) reads nothing: it goes with the rule before it.
                Some(S::Setting { key: "shape", .. }) if !kept_whole => {}
                _ => idents(st.text(), &mut reached),
            }
        }
    }
    let mut keep: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut todo: Vec<String> = reached.iter().cloned().collect();
    while let Some(rel) = todo.pop() {
        // An answer read reaches its request: a request of several columns is a rule's (`c_pp_tu_req(tu, spec)`),
        // which nothing reads by name.
        for (_, req) in WORLD.iter().filter(|(a, _)| *a == rel) {
            if reached.insert((*req).to_owned()) {
                todo.push((*req).to_owned());
            }
        }
        for &(f, s) in by_head.get(rel.as_str()).into_iter().flatten() {
            if !keep.insert((f, s)) {
                continue;
            }
            let mut more = BTreeSet::new();
            reads(&statements[f].1.get(s).expect("a statement of the file"), true, &mut more);
            todo.extend(more.into_iter().filter(|r| reached.insert(r.clone())));
        }
    }
    statements
        .iter()
        .enumerate()
        .map(|(f, (file, items))| {
            let kept_whole = whole.contains(*file);
            // A rule's join shapes (`.shape` after it) are kept with it, and left out with it.
            let mut rule_kept = true;
            let items = items
                .iter()
                .enumerate()
                .filter(|(s, st)| {
                    kept_whole || match st.what() {
                        Some(S::Clause) => {
                            rule_kept = keep.contains(&(f, *s));
                            rule_kept
                        }
                        Some(S::Setting { key: "shape", .. }) => rule_kept,
                        _ => true,
                    }
                })
                .map(|(_, i)| i)
                .collect();
            ((*file).clone(), items)
        })
        .collect()
}

/// What a program asks guests of when it runs alone (decisions 0055, 0058 §1): a pack's programs make one set of
/// guests, and a rule that reaches a guest reads every one the run made (an annotation one program's library asked
/// for was every program's, `C408` in a `Literal["dict()"]`). Programs that ask the same run as one pack
/// (`tools::policy_groups`); the rest run in packs of their own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuestAsks {
    /// Its `.guests` settings: `guest_policy`'s facts, which a pack's programs share.
    pub settings: Vec<String>,
    /// `None` when no rule it reaches reads a guest: alone it makes none (`corpus`'s guest requests are no outputs).
    /// Else the library files whose clauses ask (`asks`): an included file's asking clauses are kept
    /// whatever reads them (`reached_statements`), so these files' clauses are what it asks for.
    pub files: Option<Vec<PathBuf>>,
    /// Its own clauses ask too: what it asks for is its own.
    pub own: bool,
}

/// Whether `src`'s own clauses add rules or facts to a relation a library file it includes declares, not `extensible`
/// (decision 0263, `closed_program`). Read alone (`read_file`), its program is its own, libraries and all, and the
/// clauses extend its copy; in a pack the libraries are held once for every program, and such a program is refused
/// (`tools::policy_groups` runs it alone, decision 0728).
pub fn adds_to_closed(src: &str) -> Result<bool, Error> {
    Ok(match read_text(src)?.0 {
        Read::Plain(_) => false,
        Read::Modular { files, own, .. } => closed_program(&files, &own).is_err(),
    })
}

/// What a batch reads of a policy's text before its run (`tools::policy_groups`): its header (`text_header`), its
/// guest requests (`guest_asks`), whether its own clauses add to a library's closed relation (`adds_to_closed`), and
/// each library file it includes with the relations that file declares, `core.rerail`'s left out: a pack holds its
/// libraries once, and refuses two files that declare one relation (decision 0788).
#[derive(Clone)]
pub struct Grouping {
    pub header: std::sync::Arc<super::program_image::Version>,
    pub asks: GuestAsks,
    pub alone: bool,
    pub libraries: Vec<(PathBuf, BTreeSet<String>)>,
}

/// Per-session cache of policy `Grouping`s, bound by `session::Handle::bind` (decision 0728).
#[derive(Clone, Default)]
pub struct GroupingCache(Option<std::sync::Arc<parking_lot::Mutex<std::collections::HashMap<[u8; 32], (Vec<LibraryFile>, Grouping)>>>>);

impl GroupingCache {
    pub fn new() -> Self {
        Self(Some(std::sync::Arc::new(parking_lot::Mutex::new(std::collections::HashMap::new()))))
    }

    pub fn bind(&self) -> crate::code_rule_dsl::logic::profile::Bound {
        crate::code_rule_dsl::logic::profile::bind(self.clone())
    }
}

/// `src`'s `Grouping`, kept by the thread's session (`GroupingCache`) by the text while every library file it includes
/// reads as it did (one `stat` each, `LibraryFile::now`): a resident session's every check reads the same policies, and
/// read each again, three times, at every check (decision 0728). Outside a session, read each time.
pub fn grouping(src: &str) -> Result<Grouping, Error> {
    use sha2::Digest as _;
    let key: [u8; 32] = sha2::Sha256::digest(src.as_bytes()).into();
    let cache = crate::code_rule_dsl::logic::profile::bound::<GroupingCache>().0;
    if let Some(cache) = &cache
        && let Some((files, kept)) = cache.lock().get(&key).cloned()
        && files.iter().all(|file| LibraryFile::now(&file.path) == *file)
    {
        return Ok(kept);
    }
    let text = read_text(src)?;
    let files: Vec<LibraryFile> = match &text.0 {
        Read::Plain(_) => Vec::new(),
        Read::Modular { files, .. } => files.iter().map(|(path, digest, _)| LibraryFile { path: path.clone(), sha256: Some(*digest) }).collect(),
    };
    let core = core_names();
    let libraries = text.modules().map_or_else(Vec::new, |m| m.files.into_iter().map(|(path, _, names)| (path, names.into_iter().filter(|n| !core.contains(n)).collect())).collect());
    let grouping = Grouping { header: text_header(src)?, asks: guest_asks(src)?, alone: adds_to_closed(src)?, libraries };
    if let Some(cache) = &cache {
        cache.lock().insert(key, (files, grouping.clone()));
    }
    Ok(grouping)
}

/// `src`'s guest requests (`GuestAsks`), read from its statements and its includes'.
pub fn guest_asks(src: &str) -> Result<GuestAsks, Error> {
    use super::plan::corpus::guests::READS;
    let text = read_text(src)?;
    let (files, own): (Vec<(&Path, &Statements)>, &Statements) = match &text.0 {
        Read::Plain(statements) => (Vec::new(), statements),
        Read::Modular { files, own, .. } => (files.iter().map(|(path, _, statements)| (path.as_path(), statements)).collect(), own),
    };
    let settings: Vec<String> = own.iter().filter_map(|st| match st.what() {
        Some(S::Setting { key: "guests", text }) => Some(text.to_owned()),
        _ => None,
    }).collect();
    // What a clause reads, off its tape, and whether it makes a guest request (a read `lower` makes a demand of): its
    // heads' arguments', its body's and its edits' names.
    let read = |st: &Stmt| -> BTreeSet<String> {
        let (t, n) = st.tape();
        let mut out = BTreeSet::new();
        for h in t.all(n, tape::Field::Head) {
            for a in t.kids(h).filter(|&a| t.field(a) != tape::Field::Relation as u16) {
                t.names_in(a, &mut out);
            }
        }
        for c in t.all(n, tape::Field::Body).chain(t.all(n, tape::Field::Edit)) {
            t.names_in(c, &mut out);
        }
        out
    };
    // A clause asks the run when it reads what the run answers (not the world's own). A head of the engine's to read
    // asked too while it named an embed; the embeds are gone (0450 §3), and `LIBRARY_DERIVED`'s loads ask nothing.
    let asking = |read: &BTreeSet<String>| read.iter().any(|r| asks(r) && !WORLD.iter().any(|(w, _)| w == r));
    let reads_guest = |read: &BTreeSet<String>| read.iter().any(|r| READS.contains(&r.as_str()) || r == "parse" || r == "splice");
    let mut by_head: std::collections::HashMap<String, Vec<BTreeSet<String>>> = std::collections::HashMap::new();
    let mut asking_files: Vec<PathBuf> = Vec::new();
    for (path, statements) in &files {
        for st in statements.iter().filter(|st| matches!(st.what(), Some(S::Clause))) {
            let (heads, r) = (st.heads(), read(&st));
            if asking(&r) && !asking_files.iter().any(|p| p == path) {
                asking_files.push(path.to_path_buf());
            }
            heads.iter().for_each(|h| by_head.entry((*h).to_owned()).or_default().push(r.clone()));
        }
    }
    // The program's own clauses read what its findings reach; a guest read among what they reach makes its requests.
    let (mut own_asks, mut reads) = (false, false);
    let mut reached: BTreeSet<String> = BTreeSet::new();
    for st in own.iter().filter(|st| matches!(st.what(), Some(S::Clause))) {
        let (heads, r) = (st.heads(), read(&st));
        own_asks |= asking(&r);
        reads |= reads_guest(&r);
        reached.extend(heads.iter().map(|h| (*h).to_owned()));
        reached.extend(r);
    }
    let mut todo: Vec<String> = reached.iter().cloned().collect();
    while let Some(rel) = todo.pop().filter(|_| !reads) {
        for r in by_head.get(rel.as_str()).into_iter().flatten() {
            reads |= reads_guest(r);
            todo.extend(r.iter().filter(|n| reached.insert((*n).clone())).cloned());
        }
    }
    asking_files.sort();
    Ok(GuestAsks { settings, files: reads.then_some(asking_files), own: reads && own_asks })
}

/// Fast path of `check_names` for an in-memory `<program>` (never `core.rerail`, never in `ENGINE_FILES`):
/// zero filesystem `canonical()` syscalls and zero `core_names()` `BTreeSet<String>` clones.
fn check_program_names(statements: &Statements, core_unlisted: bool) -> Result<(), Error> {
    let core = core_names();
    for s in statements {
        let check_one = |name: &str, check_core: bool| -> Result<(), Error> {
            if check_core && core_unlisted && core.contains(name) && !LIBRARY_DERIVED.contains(&name) {
                return Err(Error::Syntax(format!("<program>:{}: {name} is core.rerail's: a program reads it and cannot declare or derive it", s.line())));
            }
            if name.starts_with(super::front::RESERVED) {
                return Err(Error::Syntax(format!("<program>:{}: {name}: names starting `{}` are the engine's", s.line(), super::front::RESERVED)));
            }
            Ok(())
        };
        match s.what() {
            Some(S::Decl(name)) => check_one(name, true)?,
            Some(S::Violation(name)) => check_one(name, false)?,
            Some(S::Clause) => {
                for name in s.heads() {
                    check_one(name, true)?;
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// The names a program's files may not declare or derive: `core.rerail`'s, but in `core.rerail` (decision 0141), and names
/// starting `rr_`, but in the engine's own library programs.
fn check_names(statements: &Files, core_unlisted: bool) -> Result<(), Error> {
    // `core.rerail`'s relations are the engine's (decision 0141): no other file declares or derives one.
    let core = library().join("core.rerail").canonical().map_err(|e| Error::Syntax(format!("core.rerail: {e}")))?;
    // From `core.rerail` among the files, else (`core_unlisted`: the program reads it) as `core_names` reads it.
    let listed = statements.iter().any(|(file, _)| *file == core);
    let engine: std::collections::BTreeSet<String> = statements
        .iter()
        .filter(|(file, _)| *file == core)
        .flat_map(|(_, statements)| statements)
        .filter_map(|s| if let Some(S::Decl(name)) = s.what() { Some(name.to_owned()) } else { None })
        .chain(core_names().iter().filter(|_| core_unlisted && !listed).cloned())
        .filter(|name| !LIBRARY_DERIVED.contains(&name.as_str()))
        .collect();
    for (file, statements) in statements.iter().filter(|(file, _)| *file != core) {
        for s in statements {
            let names: Vec<&str> = match s.what() {
                Some(S::Decl(name)) => vec![name],
                Some(S::Clause) => s.heads(),
                _ => Vec::new(),
            };
            // A relation one library file derives (`DERIVED_BY`) that file's clauses may derive; it declares none.
            let derives = |n: &str| {
                DERIVED_BY.iter().any(|(rel, by)| *rel == n && library().join(by).canonical().is_ok_and(|by| by == **file))
            };
            if let Some(name) = names.into_iter().find(|n| engine.contains(*n) && !(matches!(s.what(), Some(S::Clause)) && derives(n))) {
                return Err(Error::Syntax(format!("{}:{}: {name} is core.rerail's: a program reads it and cannot declare or derive it", file.display(), s.line())));
            }
        }
    }
    // Names starting `rr_` are the engine's (`front::RESERVED`): its helpers, axes and places. The engine's own
    // library programs (`ENGINE_FILES`, which the runner adds; no rule includes them) may use them.
    let own: Vec<PathBuf> = ENGINE_FILES.iter().filter_map(|f| library().join(f).canonical().ok()).collect();
    for (file, statements) in statements.iter().filter(|(file, _)| !own.contains(file)) {
        for s in statements {
            let names: Vec<&str> = match s.what() {
                Some(S::Decl(name) | S::Violation(name)) => vec![name],
                Some(S::Clause) => s.heads(),
                _ => Vec::new(),
            };
            if let Some(name) = names.into_iter().find(|n| n.starts_with(super::front::RESERVED)) {
                return Err(Error::Syntax(format!("{}:{}: {name}: names starting `{}` are the engine's", file.display(), s.line(), super::front::RESERVED)));
            }
        }
    }
    Ok(())
}

thread_local! {
    /// The library files read or probed while `recording` runs on this thread.
    static READS: std::cell::RefCell<Option<Vec<LibraryFile>>> = const { std::cell::RefCell::new(None) };
}

/// `f`'s result and every library file it read or probed, misses included, each once in reading order: what a
/// program read from the library, so a later run can tell whether reading it again would read the same (decision
/// 0094 §6: the loader records what it read).
pub(in crate::code_rule_dsl) fn recording<T>(f: impl FnOnce() -> T) -> (T, Vec<LibraryFile>) {
    let outer = READS.with(|r| r.borrow_mut().replace(Vec::new()));
    let out = f();
    let read = READS.with(|r| std::mem::replace(&mut *r.borrow_mut(), outer)).unwrap_or_default();
    // An enclosing recording sees what this one read too.
    READS.with(|r| {
        if let Some(outer) = r.borrow_mut().as_mut() {
            outer.extend(read.iter().cloned());
        }
    });
    let mut seen = std::collections::HashSet::new();
    (out, read.into_iter().filter(|f| seen.insert(f.path.clone())).collect())
}

/// `f` run on another thread for a caller inside `recording`: its result, and the library files it read, which
/// `replay` notes on the caller's thread, in the order the caller's own reading would have noted them.
pub(in crate::code_rule_dsl) fn recorded_on_worker<T>(f: impl FnOnce() -> T) -> (T, Vec<LibraryFile>) {
    let outer = READS.with(|r| r.borrow_mut().replace(Vec::new()));
    let out = f();
    let read = READS.with(|r| std::mem::replace(&mut *r.borrow_mut(), outer)).unwrap_or_default();
    (out, read)
}

/// The files a worker read (`recorded_on_worker`), noted on this thread as if it had read them.
pub(in crate::code_rule_dsl) fn replay(files: Vec<LibraryFile>) {
    READS.with(|r| {
        if let Some(read) = r.borrow_mut().as_mut() {
            read.extend(files);
        }
    });
}

fn noted(file: &LibraryFile) {
    READS.with(|r| {
        if let Some(read) = r.borrow_mut().as_mut() {
            read.push(file.clone());
        }
    });
}

/// Whether library file `path` still reads as of digest `sha256` (`LibraryFile::unchanged`): what a text's kept
/// modules (`Modules::files`) need, to stand for reading the text again.
pub(in crate::code_rule_dsl) fn file_holds(path: &Path, sha256: &[u8; 32]) -> bool {
    LibraryFile { path: path.to_owned(), sha256: Some(*sha256) }.unchanged()
}

/// The library files of a text's kept modules noted as read, in their order, as reading the text notes them
/// (`resolve_shared`): a run that takes the modules kept records the same reads.
pub(in crate::code_rule_dsl) fn note_files(modules: &Modules) {
    for (path, sha256, _) in &modules.files {
        noted(&LibraryFile { path: path.clone(), sha256: Some(*sha256) });
    }
}

impl LibraryFile {
    pub(in crate::code_rule_dsl) fn inputs_match(files: &[Self]) -> bool {
        files.iter().all(Self::unchanged)
    }

    /// Whether the file still reads as recorded: the same bytes, or still no file.
    pub fn unchanged(&self) -> bool {
        Self::now(&self.path) == *self
    }
}

pub fn read(path: &Path) -> Result<(Statements, LibraryFile), Error> {
    read_shared_for(path, false).map(|(rr_file, file)| (rr_file.statements(), file))
}

/// Diagnostic label for an included file: library-relative path (e.g. `tsx/eslint-a-common.rerail`) for bundled
/// libraries, or the file's basename (e.g. `helper.rerail`) for local `#include`s; `None` for the root rule file so
/// the outer error wrapper does not repeat the rule file's own path.
fn shared_file_label(path: &Path, included: bool) -> Option<String> {
    let lib = library();
    if let Ok(rel) = path.strip_prefix(&lib) {
        return Some(rel.to_string_lossy().replace('\\', "/"));
    }
    if let (Ok(canon_lib), Ok(canon_path)) = (lib.canonicalize(), path.canonicalize())
        && let Ok(rel) = canon_path.strip_prefix(&canon_lib)
    {
        return Some(rel.to_string_lossy().replace('\\', "/"));
    }
    included.then(|| path.file_name().map(|n| n.to_string_lossy().into_owned())).flatten()
}

/// A library file as kept for the process (its text and tape), and the file as read.
fn read_shared(path: &Path) -> Result<(std::sync::Arc<RrFile>, LibraryFile), Error> {
    read_shared_for(path, true)
}

fn read_shared_for(path: &Path, included: bool) -> Result<(std::sync::Arc<RrFile>, LibraryFile), Error> {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};
    let label = shared_file_label(path, included);
    let read_rr = |src: String| match label.clone() {
        Some(label) => RrFile::read_named(src, label),
        None => RrFile::read(src),
    };
    // A file of a Git revision is read from its tree (bounded), not the checkout.
    if crate::git_workspace::snapshot::contains(path) {
        use sha2::Digest as _;
        let bytes = crate::git_workspace::snapshot::read_bounded(path, 1024 * 1024)
            .map_err(|error| Error::Syntax(format!("{}: {error}", path.display())))?;
        let file = LibraryFile { path: path.to_owned(), sha256: Some(sha2::Sha256::digest(&bytes).into()) };
        noted(&file);
        let src = String::from_utf8(bytes).map_err(|error| Error::Syntax(format!("{}: {error}", path.display())))?;
        return Ok((read_rr(src).map_err(|e| Error::Syntax(format!("{}: {e}", path.display())))?, file));
    }
    // Each file's statements, kept for the process by its path and bytes' digest: programs that include one library
    // (the Python pack's files) parse it once, not once per program. Phase 0's observer gives the digest by a `stat`
    // while the file is unchanged, so a kept file is not read again. Held shared: a reader copies what it keeps.
    #[derive(Default)]
    struct ParsedFiles(Mutex<HashMap<(PathBuf, Option<String>), ([u8; 32], Arc<RrFile>)>>);
    let cache_held = crate::code_rule_dsl::logic::profile::shared::<ParsedFiles>();
    let cache = &cache_held.0;
    let key = (path.to_owned(), label.clone());
    if let Some(digest) = super::plan::corpus::observe(|o| o.digest(path))
        && let Some((kept, statements)) = cache.lock().expect("the parsed files").get(&key)
        && *kept == digest
    {
        crate::code_rule_dsl::prof::count("rr.file_reused", 1);
        let file = LibraryFile { path: path.to_owned(), sha256: Some(digest) };
        noted(&file);
        return Ok((Arc::clone(statements), file));
    }
    let (bytes, digest) = super::plan::corpus::observe(|o| o.read(path)).ok_or_else(|| Error::Syntax(format!("{}: cannot read the file", path.display())))?;
    let file = LibraryFile { path: path.to_owned(), sha256: Some(digest) };
    noted(&file);
    let src = String::from_utf8(bytes).map_err(|e| Error::Syntax(format!("{}: {e}", path.display())))?;
    let statements = read_rr(src).map_err(|e| Error::Syntax(format!("{}: {e}", path.display())))?;
    cache.lock().expect("the parsed files").insert(key, (digest, Arc::clone(&statements)));
    Ok((statements, file))
}

/// A program's files, each its path and the statements of it the program reads (positions in its tape).
pub type Files = Vec<(PathBuf, Statements)>;

/// The rules `KindSets` takes sets out by (`rr/kind-sets.rerail`, decision 0701 §5.1): a constant of the engine's
/// files, lowered at its first run.
pub fn kind_set_rules() -> &'static super::plan::corpus::preparation::rules_pass::RulesProgram {
    use super::plan::corpus::preparation::rules_pass::RulesProgram;
    static RULES: std::sync::OnceLock<RulesProgram> = std::sync::OnceLock::new();
    RULES.get_or_init(|| RulesProgram::new(rules_pass_text("rr/kind-sets.rerail"), |text| parse_version(text).map_err(|e| e.to_string())))
}

/// A rules pass's program (decision 0701 §5.1): library file `file` after the files it includes, each once, as one
/// text without `core.rerail` and without its `#include`s, so the program is lowered alone.
fn rules_pass_text(file: &str) -> Result<String, String> {
    // Each file after those it includes, each once: its path and statements, less its `#include`s.
    fn add(file: &str, seen: &mut BTreeSet<String>, out: &mut Files) -> Result<(), String> {
        if !seen.insert(file.to_owned()) {
            return Ok(());
        }
        let path = library().join(file);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{file}: {e}"))?;
        let statements = RrFile::read(text.as_str()).map_err(|e| format!("{file}: {e}"))?.statements();
        for (name, _) in include_names(&statements) {
            add(&name, seen, out)?;
        }
        out.push((path, statements.filtered(|s| !is_include(s))));
        Ok(())
    }
    let mut files = Files::new();
    add(file, &mut BTreeSet::new(), &mut files)?;
    // The included files' clauses no output of the pass reaches are dropped, as a program file's are when it is read
    // (`unreached_dropped`): the view's rules a pass does not read derive nothing in its every run.
    let own = library().join(file);
    let kept = unreached_dropped(&own, files);
    Ok(kept.iter().flat_map(|(_, statements)| statements.iter().map(|s| s.text().to_owned()).collect::<Vec<_>>()).collect::<Vec<_>>().join("\n"))
}

/// Whether a statement is an `#include`.
fn is_include(s: &Stmt) -> bool {
    matches!(s.what(), Some(S::Include(_)))
}

/// Whether statements are in T's shape: they declare `doc` themselves (a lowered program printed and read again).
fn t_shape(statements: &Statements) -> bool {
    statements.iter().any(|s| s.what() == Some(S::Decl("doc")))
}

/// Each `#include`'s name and line, in order.
fn include_names(statements: &Statements) -> Vec<(String, usize)> {
    statements.iter().filter_map(|s| if let Some(S::Include(name)) = s.what() { Some((name, s.line())) } else { None }).collect()
}

/// `path` and what it includes, each once (`seen`), includes first, added to `out`; every library file read or
/// probed, to `read_files`. An `included` file's `.output`s are left out, as are those of what it includes.
fn visit(requested: &Path, out: &mut Files, read_files: &mut Vec<LibraryFile>, seen: &mut Vec<PathBuf>, included: bool, resolved: &mut impl FnMut(&Path, &Path)) -> Result<(), Error> {
    use crate::git_workspace::snapshot as source;
    let path = source::canonicalize(requested).map_err(|e| Error::Syntax(format!("{}: {e}", requested.display())))?;
    resolved(requested, &path);
    if seen.contains(&path) {
        return Ok(());
    }
    seen.push(path.clone());
    let (rr_file, file) = read_shared_for(&path, included)?;
    let statements = rr_file.statements();
    read_files.push(file);
    let (includes, mut rest): (Statements, Statements) = statements.into_iter().partition(is_include);
    if included {
        rest = rest.filtered(|s| s.what() != Some(S::Io { output: true }));
    }
    for (name, line) in include_names(&includes) {
        let pinned = source::contains(&path);
        if pinned && Path::new(&name).is_absolute() {
            return Err(Error::Syntax(format!("{}:{line}: #include {name:?} must be relative for a Git policy", path.display())));
        }
        let in_library = library().join(&name);
        let beside = path.parent().map(|d| d.join(&name)).unwrap_or_default();
        let bundled = if pinned {
            in_library.canonical().ok().is_some_and(|file| {
                library().canonical().is_ok_and(|root| file.starts_with(root))
            })
        } else {
            in_library.exists()
        };
        let found = if bundled {
            in_library
        } else {
            let miss = LibraryFile { path: in_library, sha256: None };
            noted(&miss);
            read_files.push(miss);
            beside
        };
        if !source::is_file(&found) || pinned && !bundled && !source::contains(&found) {
            return Err(Error::Syntax(format!("{}:{line}: #include {name:?}: no such file", path.display())));
        }
        visit(&found, out, read_files, seen, true, resolved)?;
    }
    out.push((path, rest));
    Ok(())
}

/// The files of `path`'s program, each once, includes first (`path` last); and every library file read or probed,
/// in reading order.
fn program_order(path: &Path) -> Result<(Vec<PathBuf>, Vec<LibraryFile>), Error> {
    use super::plan::corpus::phase0;
    let path = path.canonical().map_err(|e| Error::Syntax(format!("{}: {e}", path.display())))?;
    let g = phase0::graph(&phase0::Seed::File(path.clone()))?;
    let mut order = Vec::new();
    g.order(&path.to_string_lossy(), &mut order)?;
    order.retain(|p| *p != path);
    order.push(path.clone());
    // The files in reading order, as `LibraryFile`s check them: `core.rerail` (an include at offset -1), then the
    // file, then each include, its library probe first where it was found beside the file.
    let library = library();
    let mut files = Vec::new();
    let mut seen = Vec::new();
    let key = path.to_string_lossy().into_owned();
    let (first, rest): (Vec<_>, Vec<_>) = g.includes.get(&key).cloned().unwrap_or_default().into_iter().partition(|(at, _, _)| *at < 0);
    for (_, _, target) in first {
        trace(&g, &library, &target, &mut files, &mut seen);
    }
    seen.push(path.clone());
    files.push(LibraryFile { path: path.clone(), sha256: g.digests.get(&path).copied() });
    for (_, name, target) in rest {
        probe(&library, &name, &target, &mut files);
        trace(&g, &library, &target, &mut files, &mut seen);
    }
    Ok((order, files))
}

/// The files of each program of `paths` (canonical), each once, includes first (the program last), as `program_order`
/// gives them, of their graphs found in one call; `None` for one whose graph is not found.
fn included_first(paths: &[PathBuf]) -> Vec<Option<Vec<PathBuf>>> {
    use super::plan::corpus::phase0;
    let seeds: Vec<phase0::Seed> = paths.iter().map(|p| phase0::Seed::File(p.clone())).collect();
    let Ok(graphs) = phase0::graphs(&seeds) else { return vec![None; paths.len()] };
    paths.iter().zip(graphs).map(|(path, g)| {
        let mut order = Vec::new();
        g.order(&path.to_string_lossy(), &mut order).ok()?;
        order.retain(|p| p != path);
        order.push(path.clone());
        Some(order)
    }).collect()
}

/// Index authored clause heads for the current CLI profile. Shared library names survive
/// combination; private heads also have the policy prefix assigned by the combiner.
pub fn profile_join_sources(paths: &[&Path]) -> Option<super::profile::author_joins::Sources> {
    use super::profile::author_joins::{Locations, Sources};
    if !super::profile::on() { return None; }
    let mut locations = Locations::default();
    let mut indexed = BTreeSet::new();
    // Each program's files in reading order, of the programs' graphs found in one call (`phase0::graphs`, each file
    // looked at once): asked a program at a time (`program_order`, with its read record), every program's graph had
    // each of its files looked at again, 0.67 s of a 317-file pack's profiled edit.
    let owns: Vec<Option<PathBuf>> = paths.iter().map(|root| (!root.extension().is_some_and(|e| e == "json")).then(|| root.canonical().unwrap_or_else(|_| root.to_path_buf()))).collect();
    let orders = included_first(&owns.iter().flatten().cloned().collect::<Vec<_>>());
    let mut orders = orders.into_iter();
    for (i, own) in owns.iter().enumerate() {
        let Some(own) = own else { continue };
        let files = orders.next().flatten().unwrap_or_else(|| vec![own.clone()]);
        for file in files {
            if file != *own && !indexed.insert(file.clone()) { continue; }
            let Ok((rr_file, _)) = read_shared(&file) else { continue };
            for s in rr_file.statements() {
                if s.what() != Some(S::Clause) || !s.has_body() { continue; }
                let line = s.line();
                let mut reads = Vec::new();
                check::clause_reads(&rr_file, &check::clause_body(&rr_file, s.node()), &mut reads);
                for name in s.heads() {
                    let name = &name.to_owned();
                    let key = if file == *own && paths.len() > 1 { format!("p{i}_{name}") } else { name.clone() };
                    for read in &reads {
                        locations.reads.entry((key.clone(), read.clone())).or_default().insert((file.clone(), line));
                    }
                    locations.definitions.entry(key).or_insert_with(|| (name.clone(), BTreeSet::new())).1.insert((file.clone(), line));
                }
            }
        }
    }
    Some(Sources::enter(locations))
}

/// A file and everything it includes, each once, includes first: (path, statements without the
/// includes, the included files' `.output`s left out); and every library file read or probed, in reading order.
pub fn program(path: &Path) -> Result<(Files, Vec<LibraryFile>), Error> {
    let (shared, files) = program_shared(path)?;
    Ok((shared.iter().map(|(p, s)| (p.clone(), s.clone())).collect(), files))
}

/// The modules of a program (`program_order`), each its statements as the process holds them (`read_shared`) and
/// those a program reads of them: without its includes, and an included file without its `.output`s (its own, not
/// the program's; `core.rerail` is the prelude, read as the file is).
struct Shared(Vec<(PathBuf, Statements)>);

impl Shared {
    fn iter(&self) -> impl Iterator<Item = (&PathBuf, Statements)> {
        let core = library().join("core.rerail").canonical().ok();
        let own = self.0.last().map(|(p, _)| p.clone());
        self.0.iter().map(move |(p, statements)| {
            let included = Some(p) != own.as_ref() && Some(p) != core.as_ref();
            (p, statements.iter().filter(|s| !is_include(s) && !(included && s.what() == Some(S::Io { output: true }))).collect())
        })
    }
}

fn program_shared(path: &Path) -> Result<(Shared, Vec<LibraryFile>), Error> {
    if super::plan::corpus::phase0::active() {
        let (modules, files) = builtin_program(path)?;
        return Ok((Shared(modules), files));
    }
    if super::json_rules::is_policy_path(path) {
        return json_program_shared(path);
    }
    let (order, files) = program_order(path)?;
    let root = order.last().cloned();
    let modules = order
        .into_iter()
        .map(|p| {
            let included = Some(&p) != root.as_ref();
            Ok((p.clone(), read_shared_for(&p, included)?.0.statements()))
        })
        .collect::<Result<Vec<_>, Error>>()?;
    Ok((Shared(modules), files))
}

/// A JSON policy (`rerail.policy/v1`, decision 0175), read as the `.rerail` file it translates to: its text translated
/// as it is read (`json_rules`), its `#include`s (library files only) resolved as a text's are (`resolve_shared`).
/// The modules and the files read are in `program_shared`'s order: includes first and the file last; `core.rerail`, the
/// file (its JSON bytes' digest, so an edit reads it again), then the rest.
fn json_program_shared(path: &Path) -> Result<(Shared, Vec<LibraryFile>), Error> {
    let path = path.canonical().map_err(|e| Error::Syntax(format!("{}: {e}", path.display())))?;
    let (bytes, digest) = super::plan::corpus::observe(|o| o.read(&path)).ok_or_else(|| Error::Syntax(format!("{}: cannot read the file", path.display())))?;
    let file = LibraryFile { path: path.clone(), sha256: Some(digest) };
    noted(&file);
    let json = String::from_utf8(bytes).map_err(|e| Error::Syntax(format!("{}: {e}", path.display())))?;
    let id = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let src = super::json_rules::Translator::new().translate_text(&json, &id).map_err(|e| Error::Syntax(format!("{}: {e}", path.display())))?;
    let statements = RrFile::read(src).map_err(|e| Error::Syntax(format!("{}: {e}", path.display())))?.statements();
    let (modules, own, _) = resolve_shared(statements)?;
    let core = library().join("core.rerail").canonical().ok();
    let (first, rest): (Vec<_>, Vec<_>) = modules.iter().partition(|(p, _, _)| Some(p) == core.as_ref());
    let mut files: Vec<LibraryFile> = first.iter().map(|(p, d, _)| LibraryFile { path: p.clone(), sha256: Some(*d) }).collect();
    files.push(file);
    files.extend(rest.iter().map(|(p, d, _)| LibraryFile { path: p.clone(), sha256: Some(*d) }));
    let mut shared: Vec<(PathBuf, Statements)> = modules.into_iter().map(|(p, _, s)| (p, s)).collect();
    shared.push((path, own));
    Ok((Shared(shared), files))
}

/// `path` and what it includes, each once, as phase 0 found them: the reading order of the builtin reader.
fn trace(g: &super::plan::corpus::phase0::Graph, library: &Path, path: &Path, files: &mut Vec<LibraryFile>, seen: &mut Vec<PathBuf>) {
    if seen.iter().any(|p| p == path) {
        return;
    }
    seen.push(path.to_path_buf());
    files.push(LibraryFile { path: path.to_path_buf(), sha256: g.digests.get(path).copied() });
    for (_, name, target) in g.includes.get(&*path.to_string_lossy()).cloned().unwrap_or_default() {
        probe(library, &name, &target, files);
        trace(g, library, &target, files, seen);
    }
}

/// The library candidate an include probed and did not find, when its file is the one beside the includer.
fn probe(library: &Path, name: &str, target: &Path, files: &mut Vec<LibraryFile>) {
    let in_library = library.join(name);
    if in_library.canonical().ok().as_deref() != Some(target) {
        files.push(LibraryFile { path: in_library, sha256: None });
    }
}

/// `program` for phase 0's own reads.
fn builtin_program(path: &Path) -> Result<(Files, Vec<LibraryFile>), Error> {
    builtin_program_resolved(path, &mut |_, _| {})
}

fn builtin_program_resolved(path: &Path, resolved: &mut impl FnMut(&Path, &Path)) -> Result<(Files, Vec<LibraryFile>), Error> {
    let (mut out, mut read_files) = (Vec::new(), Vec::new());
    // `core.rerail` is every program's prelude (the base relations and built-ins), included or not; except a program in
    // T's shape (decision 0046), which declares its base relations itself (`doc` among them), and whose libraries
    // read only the relations both shapes have.
    let t_shape = read(&crate::git_workspace::snapshot::canonicalize(path).map_err(|e| Error::Syntax(format!("{}: {e}", path.display())))?)?
        .0
        .iter()
        .any(|s| s.what() == Some(S::Decl("doc")));
    if !t_shape {
        visit(&library().join("core.rerail"), &mut out, &mut read_files, &mut Vec::new(), false, resolved)?;
    }
    let prelude = library().join("core.rerail");
    let core = prelude.canonical().map_err(|e| Error::Syntax(format!("core.rerail: {e}")))?;
    resolved(&prelude, &core);
    let mut seen = vec![core];
    visit(path, &mut out, &mut read_files, &mut seen, false, resolved)?;
    Ok((out, read_files))
}

pub use crate::code_rule_dsl::facts::vtab::syntax::core_rr::single_metavars;

#[cfg(test)]
mod key_tests {
    use super::*;

    /// An image lowered under a switch that changes lowering (`plan::corpus::COMBINING`) is kept under another key than
    /// the default's, and an unset switch keeps the key (the engine's shipped images, decision 0264, are found).
    #[test]
    fn an_image_lowered_under_a_lowering_switch_is_keyed_apart() {
        let scope = [crate::content_store::HashKey::sha256(b"a module")];
        let plan = "07".repeat(32);
        // The unset switches' keys, read as a run reads the switches (`reading`): a test of this binary that sets one
        // (aggregate_demand's `RERAIL_ASOF`) waits until they are read.
        let unset = || {
            let _reading = crate::code_rule_dsl::logic::plan::corpus::switches::reading();
            (program_key("x(1).", &scope), planned_key(&plan).unwrap(), linked_key(&scope))
        };
        let default = unset();
        // The keys as they were before switches were keyed: an unset switch adds nothing.
        let mut bytes = format!("rerail linked library {}\0{}\0", crate::code_rule_dsl::logic::program_image::FORMAT, crate::code_rule_dsl::build_ids::engine()).into_bytes();
        bytes.extend_from_slice(&scope[0].sha256_bytes().unwrap_or_default());
        assert_eq!(default.2, crate::content_store::HashKey::sha256(&bytes));
        for switch in ["RERAIL_NODE_SOURCES", "RERAIL_NODE_IDS"] {
            let _set = crate::code_rule_dsl::logic::plan::corpus::switches::set(&[(switch, "eager")]);
            assert_ne!(program_key("x(1).", &scope), default.0, "{switch}");
            assert_ne!(planned_key(&plan).unwrap(), default.1, "{switch}");
            assert_ne!(linked_key(&scope), default.2, "{switch}");
        }
        assert_eq!(unset(), default);
    }
}
