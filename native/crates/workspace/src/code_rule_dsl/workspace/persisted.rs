//! Stored per-file results: engine and grammar identities, the local-result encoding, restoring a
//! file from the store, and publishing evaluated files.

#[cfg(any(test, feature = "test-hooks"))]
use super::TEST_ENGINE_BUILD_ID;
use super::calls_state::Consumers;
use super::crossfile::CrossFileScheduler;
use super::documents;
use super::evaluate::candidate_grammar;
use super::ingest::candidate_dispatch;
use super::storage::{StorageContext, unix_seconds};
use super::{CLAUSE_WORK_BUDGET_EXCEEDED, ClauseId, FileState, LocalFailure};
use crate::code_rule_dsl::eval::file_language;
use crate::code_rule_dsl::json::{hex_digest, invalid, json_error};
use crate::code_rule_dsl::language::GrammarDialect;
use crate::code_rule_dsl::logic::profile::CarriedExt;
use crate::code_rule_dsl::matcher::UtilLimit;
use crate::code_rule_dsl::model::{ClauseKind, CompiledCodeRule, FileInput, Query};
use crate::code_rule_dsl::placement::placement_identity;
#[cfg(feature = "code-rule-profile")]
use crate::code_rule_dsl::profile;
use crate::code_rule_dsl::soundness::{SYNTAX_ERRORS, UNREAD};
use crate::code_rule_dsl::violations::{Captures, Span, Witness};
use crate::code_rule_dsl::{language, tape};
use crate::content_store::{
    BusyRetries, CandidateCatalogIdentity, CandidateClause, DocumentPayload, HashKey,
    OverlayFilePublication, PublicationResult, StoreError, StoredFile, TapePayload,
    WorkspaceResults,
};
use napi::Result;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};

#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    /// Runs on the apply's thread once `persist_files` has published its files, before it
    /// promotes them and renews the lease: a test takes the store there.
    pub static AFTER_FILES_PUBLISHED: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::RefCell::new(None) };
    /// Lease renewals `persist_files` attempted on this thread: a test shows a busy promotion
    /// leaves the renewal unattempted.
    pub static LEASE_RENEWAL_ATTEMPTS: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
}

/// Fill `file` with its stored results. `None` unless every eligible clause has a decodable one:
/// a partial result set is never presented as the file's result.
pub fn restore_complete_results(
    file: &mut FileState,
    code_rules: &[Arc<CompiledCodeRule>],
    persisted: &[crate::content_store::StoredLocalResult],
) -> Option<HashSet<ClauseId>> {
    let expected = file
        .candidates
        .regex
        .iter()
        .chain(&file.candidates.ast)
        .copied()
        .collect::<HashSet<_>>();
    let identities = candidate_identities(code_rules);
    let mut restored = HashSet::new();
    for result in persisted {
        let Some(&id) = identities.get(&result.candidate) else {
            continue;
        };
        if !expected.contains(&id) {
            continue;
        }
        let (witnesses, failure, syntax) = decode_local_result(&result.bytes, &file.input.path)?;
        file.witnesses.insert(id, witnesses);
        if let Some(failure) = failure {
            file.failures.insert(id, failure);
        }
        if syntax.is_some() {
            file.syntax = syntax;
        }
        restored.insert(id);
    }
    (restored == expected).then_some(restored)
}

/// The stored per-file result encoding. A stored result of any other version is a cache miss.
/// A marked witness (`Witness::ignored`) carries `"ignored": true`; another omits the key. A
/// witness without a span (`Witness::span`) omits `span`.
const LOCAL_RESULT_VERSION: u64 = 4;

/// A stored local result as `encode_local_result` writes it, borrowing its witnesses. Fields are
/// in key order, as a JSON object of the same keys serializes.
#[derive(Serialize)]
struct LocalResultEncoding<'a> {
    failure: Option<(&'a str, &'a str)>,
    syntax: Option<&'a str>,
    version: u64,
    #[serde(serialize_with = "serialize_witnesses")]
    witnesses: &'a [Witness],
}

#[derive(Serialize)]
struct WitnessEncoding<'a> {
    captures: &'a Captures,
    fix: &'a Option<Value>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    ignored: bool,
    message: &'a Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    span: Option<&'a Span>,
}

fn serialize_witnesses<S: serde::Serializer>(
    witnesses: &&[Witness],
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    serializer.collect_seq(witnesses.iter().map(|witness| WitnessEncoding {
        captures: &witness.captures,
        fix: &witness.fix,
        ignored: witness.ignored,
        message: &witness.message,
        span: witness.span.as_ref(),
    }))
}

pub fn encode_local_result(
    witnesses: &[Witness],
    failure: Option<LocalFailure>,
    syntax: Option<&str>,
) -> Result<Vec<u8>> {
    serde_json::to_vec(&LocalResultEncoding {
        failure,
        syntax,
        version: LOCAL_RESULT_VERSION,
        witnesses,
    })
    .map_err(json_error)
}

/// The static failure a stored failure names: every failure file evaluation records, including
/// each engine limit. Anything else (another build's vocabulary) is a cache miss, not an error.
fn persisted_failure(code: &str, message: &str) -> Option<LocalFailure> {
    const CODES: [&str; 5] = [
        "budget-exceeded",
        crate::code_rule_dsl::model::WITNESS_LIMIT,
        crate::code_rule_dsl::model::INPUT_LIMIT,
        "adapter-error",
        "source-incomplete",
    ];
    const MESSAGES: [&str; 13] = [
        "file input budget exceeded",
        "file match budget exceeded",
        "file line index could not be built",
        "file grammar cannot be taped",
        SYNTAX_ERRORS,
        UNREAD,
        "file parsing time budget exceeded",
        "file tape encoding failed",
        "file tape revision mismatch",
        "file tape restoration failed",
        "file witness budget exceeded",
        "file AST work budget exceeded",
        CLAUSE_WORK_BUDGET_EXCEEDED,
    ];
    let code = CODES.into_iter().find(|known| *known == code)?;
    let message = MESSAGES
        .into_iter()
        .chain(
            [
                UtilLimit::Depth,
                UtilLimit::Work,
                UtilLimit::Scope,
                UtilLimit::Value,
            ]
            .map(UtilLimit::message),
        )
        .find(|known| *known == message)?;
    Some((code, message))
}

/// A stored result, or `None` when it is from another encoding or cannot be read: a cache miss
/// the caller answers by evaluating.
pub fn decode_local_result(
    bytes: &[u8],
    path: &str,
) -> Option<(Vec<Witness>, Option<LocalFailure>, Option<String>)> {
    let value: Value = serde_json::from_slice(bytes).ok()?;
    if value.get("version").and_then(Value::as_u64) != Some(LOCAL_RESULT_VERSION) {
        return None;
    }
    let failure = match value.get("failure") {
        None | Some(Value::Null) => None,
        Some(failure) => {
            let [code, message] = failure.as_array()?.as_slice() else {
                return None;
            };
            Some(persisted_failure(code.as_str()?, message.as_str()?)?)
        }
    };
    let witnesses = value
        .get("witnesses")?
        .as_array()?
        .iter()
        .map(|witness| {
            Some(Witness {
                sql_violation: None,
                path: path.to_owned(),
                span: match witness.get("span") {
                    None => None,
                    Some(span) => Some(Span::deserialize(span).ok()?),
                },
                captures: Captures::from_value(witness.get("captures")?)?,
                message: witness
                    .get("message")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
                fix: witness.get("fix").filter(|fix| !fix.is_null()).cloned(),
                ignored: witness
                    .get("ignored")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let syntax = value
        .get("syntax")
        .and_then(Value::as_str)
        .map(str::to_owned);
    Some((witnesses, failure, syntax))
}

pub(super) fn restore_persisted_file(
    stored_documents: &documents::StoredDocuments,
    store: &crate::content_store::ContentStore,
    file: &mut FileState,
    grammars: &mut BTreeMap<String, Arc<tape::Grammar>>,
    code_rules: &[Arc<CompiledCodeRule>],
    persisted_results: Option<&[crate::content_store::StoredLocalResult]>,
    source_hash: HashKey,
) -> Result<()> {
    let Some(stored) = stored_documents.objects.get(&source_hash) else {
        return Ok(());
    };
    let source_id = stored.source;

    let identities = candidate_identities(code_rules);
    let eligible = file
        .candidates
        .regex
        .iter()
        .chain(&file.candidates.ast)
        .copied()
        .collect::<HashSet<_>>();
    let mut restored = HashSet::new();
    for result in persisted_results.into_iter().flatten() {
        let Some(&id) = identities.get(&result.candidate) else {
            continue;
        };
        if !eligible.contains(&id) {
            continue;
        }
        let Some((witnesses, failure, syntax)) =
            decode_local_result(&result.bytes, &file.input.path)
        else {
            continue;
        };
        file.witnesses.insert(id, witnesses);
        if let Some(failure) = failure {
            file.failures.insert(id, failure);
        }
        if syntax.is_some() {
            file.syntax = syntax;
        }
        restored.insert(id);
    }
    if !restored.is_empty() {
        let selected = file
            .candidates
            .regex
            .iter()
            .chain(&file.candidates.ast)
            .filter(|id| !restored.contains(id))
            .copied()
            .collect();
        file.candidates = Arc::new(candidate_dispatch(
            file_language(&file.input),
            selected,
            code_rules,
            &file.input,
        ));
        file.restored_local_results += restored.len();
        file.restored_result_ids.extend(restored);
    }
    let Some(language) = file_language(&file.input) else {
        file.stored = Some(StoredFile {
            source: source_id,
            tape: None,
        });
        return Ok(());
    };
    if file.candidates.ast.is_empty() {
        file.stored = Some(StoredFile {
            source: source_id,
            tape: None,
        });
        return Ok(());
    }
    let grammar_id = grammar_id(language);
    let tape_id = stored.tapes.get(&grammar_id).copied();
    let Some(tape_id) = tape_id else {
        file.stored = Some(StoredFile {
            source: source_id,
            tape: None,
        });
        return Ok(());
    };
    file.stored = Some(StoredFile {
        source: source_id,
        tape: Some(tape_id),
    });
    let grammar = if let Some(grammar) = grammars.get(&file.input.language) {
        Arc::clone(grammar)
    } else {
        let grammar = tape::Grammar::new(language).map_err(invalid)?;
        grammars.insert(file.input.language.clone(), Arc::clone(&grammar));
        grammar
    };
    let derived = stored_documents
        .derived
        .get(&tape_id)
        .map_or(&[][..], Vec::as_slice);
    // A failed, stale, or absent selector read is deliberately a cache miss. Do not make an
    // index availability problem a code-rule verdict. Evidence producers and unrestricted anchors
    // likewise require ordinary evaluation. A clause over a derived document (`ast.embedded`)
    // reads that document's own tape index, whose kind codes are its grammar's.
    let lookups = file
        .candidates
        .ast
        .iter()
        .map(|&id| {
            let clause = &code_rules[id.0].clauses[id.1];
            if !clause.violation.project.is_empty() {
                return None;
            }
            let matcher = candidate_grammar(&code_rules[id.0], id.1, &file.input);
            let (tape_id, matcher) = match matcher.document {
                None => (tape_id, matcher),
                Some(via) => {
                    let (tape_id, dialect) = derived_selector_tape(derived, via)?;
                    // The clause's matcher of that document's dialect, as evaluation picks it
                    // (`document_matcher`).
                    let ClauseKind::Forbid(Query::Ast { matchers, .. }) = &clause.kind else {
                        return None;
                    };
                    let matcher = matchers.iter().find(|matcher| {
                        matcher.document == Some(via) && matcher.language == dialect
                    })?;
                    // A clause that crosses to another document is bound by that document's
                    // syntax errors too, which this index does not hold.
                    (!matcher.crosses).then_some((tape_id, matcher))?
                }
            };
            let kinds = matcher.anchors.root_kinds()?;
            Some(crate::content_store::SearchKindLookup {
                tape_id,
                index_version: crate::code_rule_dsl::search_index::POSITIONAL_INDEX_VERSION,
                kind_tokens: kinds
                    .iter()
                    .map(|&kind| {
                        crate::code_rule_dsl::search_index::kind_index_token(matcher.language, kind)
                    })
                    .collect::<Option<_>>()?,
            })
        })
        .collect::<Option<Vec<_>>>();
    // The presence stored with the file's tape decides where it can (decision 0434 step 6), else the search index.
    let by_presence = presence_selects(store, source_id, grammar_id, file, code_rules);
    file.selector_skipped = by_presence.unwrap_or_else(|| {
        lookups.is_some_and(|lookups| {
            !lookups.is_empty()
                && store
                    .get_search_kind_presence_bulk(&lookups)
                    .is_ok_and(|selections| {
                        selections.iter().all(|selection| {
                            matches!(selection, crate::content_store::StoredKindPresence::Absent)
                        })
                    })
        })
    });
    if file.selector_skipped {
        for &id in &file.candidates.ast {
            file.witnesses.insert(id, Vec::new());
        }
        return Ok(());
    }
    documents::attach_stored_tape(store, tape_id, derived, file, &grammar);
    Ok(())
}

/// Whether the presence stored after the file's tape (decision 0434 §4, step 6), read in place in the tape's stored
/// frame by the tape's read (`tape_has_kind`, the kernels' too), rules out every candidate clause: none of a clause's
/// root kinds is in the tape, as the search index's `Absent` says. A tape with an error node (its kind `ERROR_CODE`'s
/// bit) rules out none, as the index's syntax errors do not. `None` where the presence cannot tell and the search index
/// is asked: a tape that holds none (a store's from before layout 5), a clause over a derived
/// document, a clause with project evidence, or one with no root kinds.
fn presence_selects(
    store: &crate::content_store::ContentStore,
    source: crate::content_store::SourceId,
    grammar_id: i64,
    file: &FileState,
    code_rules: &[Arc<CompiledCodeRule>],
) -> Option<bool> {
    let frames = store
        .tape_frames_for(
            &[source],
            grammar_id,
            grammar_version(),
            i64::from(tape::formats::stored_version()),
        )
        .ok()?;
    let frame = frames.into_iter().next()??;
    let presence = tape::stored_presence(frame.in_place(), u8::try_from(grammar_id).ok()?)?;
    let has = |kind: u16| presence.has_kind(u32::MAX, kind);
    if has(tape::ERROR_CODE) {
        return Some(false);
    }
    for &id in &file.candidates.ast {
        let clause = &code_rules[id.0].clauses[id.1];
        if !clause.violation.project.is_empty() {
            return None;
        }
        let matcher = candidate_grammar(&code_rules[id.0], id.1, &file.input);
        if matcher.document.is_some() {
            return None;
        }
        // An ERROR root's kind is `ERROR_CODE` in the presence (`presence_kind`).
        if matcher
            .anchors
            .root_kinds()?
            .iter()
            .any(|&kind| has(tape::presence_kind(kind)))
        {
            return Some(false);
        }
    }
    Some(!file.candidates.ast.is_empty())
}

/// The tape whose selector index tells whether a clause over `via`'s program has a witness root
/// in this file, with that program's dialect: the one document the file derives through `via`
/// from its own. `None` where the index cannot tell: the document is read through host errors,
/// which its index does not hold, or the file derives no such document, or several.
fn derived_selector_tape(
    derived: &[crate::content_store::StoredDocument],
    via: language::Via,
) -> Option<(crate::content_store::TapeId, GrammarDialect)> {
    let code = tape::via_code(via);
    let mut documents = derived
        .iter()
        .filter(|document| document.parent_ordinal == 0 && document.via_id == code);
    let document = documents.next()?;
    if documents.next().is_some() || !document.host_errors.is_empty() {
        return None;
    }
    Some((document.tape, document.grammar_id.and_then(tape_dialect)?))
}

pub(super) fn grammar_id(language: GrammarDialect) -> i64 {
    i64::from(language::tape_tag(language).expect("supported workspace grammar"))
}

/// A derived document's tape grammar id: its dialect's tape tag, marked derived (bit 8), with a
/// fingerprint of the placeholders its source map omits in the bits above (0 where it omits none).
/// A derived tape is its text's tree less those placeholders (`SegmentMap::omissions`): the same
/// text under two maps omitting different ones has two tapes, and none need be the tape a file of
/// that text parses to. The id keeps each its own row, never a primary's, while texts with the same
/// omissions share one.
pub(super) fn document_grammar_id(dialect: GrammarDialect, omissions: &[u8]) -> i64 {
    tape::derived_grammar_id(dialect, omissions)
}

/// The dialect of a stored tape's grammar id, a primary's (`grammar_id`) or a derived
/// document's (`document_grammar_id`).
pub(super) fn tape_dialect(grammar_id: i64) -> Option<GrammarDialect> {
    u8::try_from(grammar_id & 0xff)
        .ok()
        .and_then(language::from_tape_tag)
}

/// A derived document's persisted parts (`DocumentPayload`), besides the text its image holds.
struct DerivedBytes {
    grammar_id: i64,
    tape: Vec<u8>,
    source_map: Vec<u8>,
    host_errors: Vec<u8>,
}

impl DerivedBytes {
    fn of(document: &tape::DerivedImage) -> std::result::Result<Self, String> {
        let source_map = document.source_map_bytes();
        Ok(Self {
            grammar_id: document_grammar_id(document.dialect(), &document.omission_bytes()),
            tape: document.tape.to_bytes()?,
            source_map,
            host_errors: document.host_error_bytes(),
        })
    }
}

/// A clause's stored identity, given its code rule's (`rule_hash`). `select_when` leaves are
/// synthetic copies of their clause and share its id, so each is told apart by its position in the
/// code rule.
fn candidate_clause(
    rule_hash: HashKey,
    code_rule: &CompiledCodeRule,
    clause_index: usize,
) -> CandidateClause {
    let clause = &code_rule.clauses[clause_index];
    CandidateClause {
        rule: rule_hash,
        clause: if clause.synthetic {
            format!("{}\0leaf\0{clause_index}", clause.id)
        } else {
            clause.id.clone()
        },
    }
}

/// Each code rule's stored identity, by code rule index.
fn rule_hashes(code_rules: &[Arc<CompiledCodeRule>]) -> Vec<HashKey> {
    code_rules
        .iter()
        .map(|code_rule| HashKey::sha256(code_rule.id.as_bytes()))
        .collect()
}

fn candidate_identities(
    code_rules: &[Arc<CompiledCodeRule>],
) -> HashMap<CandidateClause, ClauseId> {
    code_rules
        .iter()
        .zip(rule_hashes(code_rules))
        .enumerate()
        .flat_map(|(code_rule_index, (code_rule, rule_hash))| {
            (0..code_rule.clauses.len()).map(move |clause_index| {
                (
                    candidate_clause(rule_hash, code_rule, clause_index),
                    (code_rule_index, clause_index),
                )
            })
        })
        .collect()
}

/// The engine build a stored clause result was computed by (see `build.rs`): any engine source or
/// dependency change can change a clause's violations, so it changes the result catalog.
fn engine_build_id() -> &'static str {
    #[cfg(any(test, feature = "test-hooks"))]
    if let Some(engine) = TEST_ENGINE_BUILD_ID.get() {
        return engine;
    }
    crate::code_rule_dsl::build_ids::engine()
}

/// The stored tapes' grammar version column: the grammar build identity as a positive integer.
pub use crate::code_rule_dsl::build_ids::grammar_version;

pub(super) fn grammar_set() -> HashKey {
    HashKey::sha256(crate::code_rule_dsl::build_ids::grammar().as_bytes())
}

/// The inputs besides source content that one file's clause results depend on: its path (and so
/// its dialect), language, Python module and nearest `package.json`. Stored results are keyed by
/// content and this.
pub(super) fn file_context(input: &FileInput) -> HashKey {
    let module = input
        .module
        .as_deref()
        .map(|module| format!("{module:?}"))
        .unwrap_or_default();
    let package = input
        .package
        .as_deref()
        .map(|package| format!("\0package\0{}", hex_digest(package.digest())))
        .unwrap_or_default();
    HashKey::sha256(
        format!(
            "rerail-file-context-v1\0{}\0{}\0{module}{package}",
            input.language, input.path
        )
        .as_bytes(),
    )
}

/// Recent code rule sets' catalogs, by their code rules' allocations: a code rule is not changed in place
/// while a weak reference to it is held (`Arc::make_mut` moves it), so a set whose every code rule is
/// still the one recorded has the recorded catalog.
type CatalogMemo = (
    &'static str,
    Vec<Weak<CompiledCodeRule>>,
    CandidateCatalogIdentity,
);
#[derive(Default)]
struct Catalogs(parking_lot::Mutex<Vec<CatalogMemo>>);

/// The result catalog of `code_rules`: every apply reads it, so it is hashed once per code-rule set.
pub fn candidate_catalog(code_rules: &[Arc<CompiledCodeRule>]) -> Result<CandidateCatalogIdentity> {
    let engine = engine_build_id();
    let same = |(known_engine, known, _): &CatalogMemo| {
        *known_engine == engine
            && known.len() == code_rules.len()
            && known
                .iter()
                .zip(code_rules)
                .all(|(known, code_rule)| std::ptr::eq(known.as_ptr(), Arc::as_ptr(code_rule)))
            && known.iter().all(|known| known.strong_count() > 0)
    };
    let held_ = crate::code_rule_dsl::logic::profile::shared::<Catalogs>();
    if let Some((_, _, catalog)) = held_.0.lock().iter().find(|memo| same(memo)) {
        return Ok(*catalog);
    }
    let catalog = hash_candidate_catalog(engine, code_rules)?;
    let held_ = crate::code_rule_dsl::logic::profile::shared::<Catalogs>();
    let mut catalogs = held_.0.lock();
    catalogs.retain(|(_, known, _)| known.iter().all(|known| known.strong_count() > 0));
    if catalogs.len() >= 16 {
        catalogs.remove(0);
    }
    catalogs.push((
        engine,
        code_rules.iter().map(Arc::downgrade).collect(),
        catalog,
    ));
    Ok(catalog)
}

fn hash_candidate_catalog(
    engine: &str,
    code_rules: &[Arc<CompiledCodeRule>],
) -> Result<CandidateCatalogIdentity> {
    let mut bytes = format!("rerail-local-result-v{LOCAL_RESULT_VERSION}\0{engine}\0").into_bytes();
    for code_rule in code_rules {
        bytes.extend_from_slice(code_rule.id.as_bytes());
        bytes.push(0);
        bytes.extend_from_slice(code_rule.digest.as_bytes());
        bytes.push(0xfe);
        bytes.extend_from_slice(code_rule.capabilities.raw.to_string().as_bytes());
        bytes.push(0xfd);
        for clause in &code_rule.clauses {
            bytes.extend_from_slice(clause.id.as_bytes());
            bytes.push(0xff);
        }
        // Results under one placement carry its modes and folders; another placement never
        // reuses them. An unplaced code rule keeps its earlier identity.
        if let Some(placement) = &code_rule.scope.placement {
            bytes.push(0xfc);
            bytes.extend_from_slice(&placement_identity(placement));
        }
    }
    CandidateCatalogIdentity::new(
        HashKey::sha256(&bytes),
        grammar_set(),
        3,
        i64::from(tape::formats::stored_version()),
    )
    .map_err(|error| invalid(error.to_string()))
}

/// What publishing a chunk of files did.
pub(super) enum Persisted {
    /// The files are stored. `busy_during` says which write after the publication (sharing the
    /// files with the snapshot, or renewing the lease) found the store busy past its write
    /// deadline. A busy snapshot promotion is skipped and only costs snapshot reuse for those
    /// files; maintenance redoes a lease renewal. The store is busy.
    Published {
        result: PublicationResult,
        busy_during: Option<&'static str>,
    },
    /// The store stayed busy past its write deadline and nothing was published; `retries` is
    /// what the publication spent waiting.
    Busy { retries: BusyRetries },
}

/// Publishes `paths`' evaluated files; `Persisted::Busy` when the store stayed busy past its
/// write deadline and nothing was published. The store is a cache: the caller keeps the files
/// resident, so the evaluation's results stand and only their reuse is lost.
pub(super) fn persist_files(
    storage: &StorageContext,
    paths: &[String],
    files: &BTreeMap<String, FileState>,
    code_rules: &[Arc<CompiledCodeRule>],
    consumers: &Consumers,
    closed: &AtomicBool,
) -> Result<Persisted> {
    let catalog = candidate_catalog(code_rules)?;
    let rule_hashes = rule_hashes(code_rules);
    let candidate = |&(code_rule_index, clause_index): &ClauseId| {
        candidate_clause(
            rule_hashes[code_rule_index],
            &code_rules[code_rule_index],
            clause_index,
        )
    };
    // Each file's payloads (tape bytes, encoded local results, blob alias) are
    // independent of every other file's, so they are built on the worker pool.
    let mut prepared = crate::code_rule_dsl::logic::profile::on_cores(|| {
        paths
            .par_iter()
            .carried()
            .map(|path| {
                let file = files
                    .get(path)
                    .ok_or_else(|| invalid(format!("missing file for persistence: {path}")))?;
                let tape_bytes = {
                    #[cfg(feature = "code-rule-profile")]
                    let _timer = profile::PhaseTimer::start(profile::Phase::TapeSerialize);
                    file.tape
                        .as_ref()
                        .map(|(_, image)| {
                            Ok::<_, String>((
                                image.primary.to_bytes()?,
                                image
                                    .derived
                                    .iter()
                                    .map(DerivedBytes::of)
                                    .collect::<std::result::Result<Vec<_>, String>>()?,
                            ))
                        })
                        .transpose()
                        .map_err(invalid)?
                };
                let local_result_ids = file
                    .witnesses
                    .keys()
                    .chain(file.failures.keys())
                    .chain(&file.candidates.regex)
                    .chain(&file.candidates.ast)
                    .copied()
                    .collect::<BTreeSet<_>>();
                let context = file_context(&file.input);
                let stamped = CrossFileScheduler::stamped_context(file, context);
                // The file's results under each of its contexts, each one entry written whole (`results.rs`): its
                // restored results too. None when the evaluation was transient, or every result was restored.
                let summary = if file.transient_failure {
                    None
                } else {
                    CrossFileScheduler::summary_publication(file)?
                };
                let stored = local_result_ids
                    .iter()
                    .filter(|id| !file.unstored.contains(id));
                let fresh = !file.transient_failure
                    && (stored
                        .clone()
                        .any(|id| !file.restored_result_ids.contains(id))
                        || (summary.is_some() && !file.crossfile.summary_stored));
                let mut groups = BTreeMap::<HashKey, Vec<(CandidateClause, Vec<u8>)>>::new();
                if fresh {
                    for id in stored {
                        let Some(context) = (if consumers.contains_key(id) {
                            stamped
                        } else {
                            Some(context)
                        }) else {
                            continue;
                        };
                        let witnesses = file.witnesses.get(id).map(Vec::as_slice).unwrap_or(&[]);
                        let bytes = encode_local_result(
                            witnesses,
                            file.failures.get(id).copied(),
                            file.syntax.as_deref(),
                        )?;
                        groups
                            .entry(context)
                            .or_default()
                            .push((candidate(id), bytes));
                    }
                    if let Some((clause, context, bytes)) = summary {
                        groups.entry(context).or_default().push((clause, bytes));
                    }
                }
                let source = HashKey::from_sha256_digest(file.source_digest);
                let local_results = groups
                    .into_iter()
                    .map(|(context, results)| WorkspaceResults {
                        source,
                        context,
                        results,
                    })
                    .collect::<Vec<_>>();
                let grammar_id = file_language(&file.input).map_or(0, grammar_id);
                let aliases = clean_blob_alias(storage, file)
                    .into_iter()
                    .collect::<Vec<_>>();
                Ok((file, tape_bytes, grammar_id, aliases, local_results))
            })
            .collect::<Result<Vec<_>>>()
    })?;
    // Each file's derived documents, borrowing the bytes built above and the texts its image holds.
    let documents = prepared
        .iter()
        .map(|(file, tape_bytes, _, _, _)| {
            let (Some((_, image)), Some((_, derived))) = (&file.tape, tape_bytes) else {
                return Vec::new();
            };
            image
                .derived
                .iter()
                .zip(derived)
                .map(|(document, bytes)| DocumentPayload {
                    parent_ordinal: i64::from(document.parent),
                    role_id: document.role.code(),
                    via_id: tape::via_code(document.via),
                    source: document.text.as_bytes(),
                    grammar_id: bytes.grammar_id,
                    tape: &bytes.tape,
                    source_map: &bytes.source_map,
                    host_errors: &bytes.host_errors,
                    at: document.at,
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    // Whether each file's documents are its whole record of programs (`programs_are_the_parse`), so the store keeps
    // their count with its tape (decision 0431 step 6), as the engine's writer does.
    let whole: Vec<bool> = prepared
        .iter()
        .map(|(file, ..)| {
            file.tape.as_ref().is_some_and(|_| {
                file_language(&file.input)
                    .and_then(|language| tape::Grammar::embedded(language).ok())
                    .is_some_and(|grammar| {
                        crate::code_rule_dsl::facts::core::programs_are_the_parse(&grammar)
                    })
            })
        })
        .collect();
    let publications = prepared
        .iter()
        .zip(&documents)
        .zip(&whole)
        .map(
            |(((file, tape_bytes, grammar_id, aliases, _), documents), whole)| {
                OverlayFilePublication {
                    path: &file.input.path,
                    state_id: i64::from(file.source_revision),
                    source: file.input.source.as_bytes(),
                    aliases,
                    tape: tape_bytes.as_ref().map(|(bytes, _)| TapePayload {
                        grammar_id: *grammar_id,
                        grammar_version: grammar_version(),
                        tape_format_version: i64::from(tape::formats::stored_version()),
                        bytes,
                        documents,
                        whole: *whole,
                    }),
                }
            },
        )
        .collect::<Vec<_>>();
    #[cfg(feature = "code-rule-profile")]
    let _store_timer = profile::PhaseTimer::start(profile::Phase::StoreWrite);
    let mut busy = BusyRetries::default();
    let result = match storage.store.publish_overlay_files_reporting_busy(
        storage.workspace_id,
        &publications,
        &|| closed.load(Ordering::Acquire),
        &mut busy,
    ) {
        Ok(result) => result,
        Err(StoreError::Busy) => return Ok(Persisted::Busy { retries: busy }),
        Err(error) => return Err(super::api::store_unavailable(error)),
    };
    if closed.load(Ordering::Acquire) {
        return Err(invalid("policy workspace is closed"));
    }
    // The files' results, beside their sources: a store that stays busy keeps none, and the files stay resident as
    // if unpublished (their results stand; a later apply publishes them again, their objects reused).
    let results = prepared
        .iter_mut()
        .flat_map(|(_, _, _, _, results)| std::mem::take(results))
        .collect::<Vec<_>>();
    if !results.is_empty() {
        match storage.store.put_workspace_results(catalog, &results) {
            Ok(()) => {}
            Err(StoreError::Busy) => return Ok(Persisted::Busy { retries: busy }),
            Err(error) => return Err(super::api::store_unavailable(error)),
        }
    }
    #[cfg(any(test, feature = "test-hooks"))]
    if let Some(published) = AFTER_FILES_PUBLISHED.take() {
        published();
    }
    // The files are stored; sharing them with the snapshot and renewing the lease (which the
    // maintenance thread also does) only serve reuse, so a busy store skips them, and the caller
    // learns which write found it busy. A promotion that waited out the deadline leaves the
    // renewal unattempted: it would wait the same deadline again.
    let busy_store =
        |written: crate::content_store::StoreResult<()>, during: &'static str| match written {
            Ok(()) => Ok(None),
            Err(StoreError::Busy) => Ok(Some(during)),
            Err(error) => Err(super::api::store_unavailable(error)),
        };
    let clean_paths = prepared
        .iter()
        .filter(|(_, _, _, aliases, _)| !aliases.is_empty())
        .map(|(file, _, grammar, _, _)| (file.input.path.as_str(), *grammar))
        .collect::<Vec<_>>();
    let mut busy_during = busy_store(
        storage.store.promote_overlay_files_to_snapshot(
            storage.workspace_id,
            storage.snapshot_id,
            &clean_paths,
            grammar_version(),
            i64::from(tape::formats::stored_version()),
        ),
        "while sharing results with the snapshot",
    )?;
    if busy_during.is_none() {
        let now = unix_seconds()?;
        #[cfg(any(test, feature = "test-hooks"))]
        LEASE_RENEWAL_ATTEMPTS.set(LEASE_RENEWAL_ATTEMPTS.get() + 1);
        busy_during = busy_store(
            storage
                .store
                .renew_workspace_lease(storage.workspace_id, &storage.owner, now + 120),
            "while renewing the workspace lease",
        )?;
    }
    Ok(Persisted::Published {
        result,
        busy_during,
    })
}

/// The committed blob identity of `file`'s evaluated bytes, whoever supplied them: hashed only
/// when the path is clean in the worktree, so only a file expected to equal its blob pays for it.
fn clean_blob_alias(storage: &StorageContext, file: &FileState) -> Option<HashKey> {
    let repository = storage.repository.as_deref()?;
    let path = &file.input.path;
    let repository_path = if storage.repository_prefix.is_empty() {
        std::borrow::Cow::Borrowed(path.as_str())
    } else {
        std::borrow::Cow::Owned(format!("{}{path}", storage.repository_prefix))
    };
    repository.clean_source_alias(&repository_path)?;
    repository.source_alias(&repository_path, file.input.source.as_bytes())
}

/// The key a file's stored results are kept under, including any adapter closure stamp.
pub(super) fn result_context(file: &FileState) -> HashKey {
    CrossFileScheduler::result_context(file)
}
