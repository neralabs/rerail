//! File evaluation: jobs run serially or on the worker pool, regex clauses, tape parsing, and AST
//! clause evaluation under the match budget.

use super::crossfile::{CrossFileConsumer, CrossFileScheduler};
use super::documents;
use super::persisted::{candidate_catalog, restore_persisted_file, result_context};
use super::storage::StorageContext;
use super::{
    CLAUSE_WORK_BUDGET_EXCEEDED, ClauseId, FILE_CLAUSE_WORK_EXCEEDED, FileState, LocalFailure,
    REUSE_LOCAL_RESULTS, check_closed, clause_work_budget, clause_work_ceiling, file_work_budget,
};
#[cfg(any(test, feature = "test-hooks"))]
use super::{TEST_STORAGE_PREFETCH_FAILURE, pass_deadline_at_test_phase, pause_at_test_phase};
use crate::code_rule_dsl::budget::{
    MatchBudget, matcher_budget_exhausted, matcher_budget_observed, with_allowance,
};
use crate::code_rule_dsl::eval::{
    WitnessError, document_matcher, file_language, grammar_matcher, witness_from_match,
    witnesses_from_match,
};
use crate::code_rule_dsl::json::invalid;
use crate::code_rule_dsl::language::GrammarDialect;
use crate::code_rule_dsl::lines::LineTable;
use crate::code_rule_dsl::logic::profile::CarriedExt;
#[cfg(not(all(any(test, feature = "test-hooks"), feature = "p-anchor-corpus")))]
use crate::code_rule_dsl::matcher::{AnchorPlan, FileAnchorIndex, Selection};
use crate::code_rule_dsl::matcher::{FileGates, FileScopeSlot, GrammarMatcher, UtilLimit};
use crate::code_rule_dsl::model::{
    ClauseKind, CompiledCodeRule, FILE_BUDGET_EXCEEDED, FileInput, INPUT_LIMIT, Metrics, Query,
    RegexSource, WITNESS_LIMIT,
};
#[cfg(feature = "code-rule-profile")]
use crate::code_rule_dsl::profile;
use crate::code_rule_dsl::scope::ScopeTable;
use crate::code_rule_dsl::soundness::{SYNTAX_ERRORS, SyntaxErrors, SyntaxReading, UNREAD};
use crate::code_rule_dsl::value::names;
use crate::code_rule_dsl::violations::{Captures, Witness};
use crate::code_rule_dsl::{query, tape, violations};
use crate::content_store::{CandidateCatalogIdentity, HashKey, StoredLocalResult};
use ast_grep_core::AstGrep as Root;
use ast_grep_language::LanguageExt;
use napi::Result;
use rayon::prelude::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::ControlFlow;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use tree_sitter::{ParseOptions, Parser, Point};

/// Fewer jobs than this run one after another: too few to be worth the pool.
const PARALLEL_FROM: usize = 4;

/// The matcher and anchor plan for this file's grammar; candidates only exist for supported grammars.
pub(super) fn candidate_grammar<'a>(
    code_rule: &'a CompiledCodeRule,
    clause: usize,
    file: &FileInput,
) -> &'a GrammarMatcher {
    let ClauseKind::Forbid(Query::Ast { matchers, .. }) = &code_rule.clauses[clause].kind else {
        unreachable!()
    };
    grammar_matcher(matchers, file).expect("AST candidate has a grammar matcher")
}

/// A file prepared before the workers run: its document, line table and the budget and metrics of
/// its preparation. Only the `p-anchor-corpus` path prepares files (open item O20).
#[cfg_attr(
    not(all(any(test, feature = "test-hooks"), feature = "p-anchor-corpus")),
    allow(dead_code)
)]
pub(super) struct PreparedAst {
    doc: Option<tape::TapeDoc>,
    lines: Arc<LineTable>,
    failures: BTreeMap<ClauseId, LocalFailure>,
    context: Option<crate::code_rule_dsl::budget::Context>,
    metrics: Metrics,
    had_tape: bool,
}

#[cfg(all(any(test, feature = "test-hooks"), feature = "p-anchor-corpus"))]
fn prepare_candidates(jobs: &mut [Job], context: &JobContext<'_>) -> Result<()> {
    use crate::code_rule_dsl::{budget::Context, matcher::CorpusSlot};
    let _corpus = CorpusSlot::install(Arc::clone(context.anchor_corpus));
    let mut demands = BTreeMap::new();
    let mut grammars = BTreeMap::new();
    for job in jobs {
        let file = &mut job.file;
        if file.selector_skipped
            || !file.candidates.ast.iter().any(|id| {
                let limits = &context.code_rules[id.0].capabilities.limits;
                file.input.source.len() <= limits.max_source_bytes && limits.max_files != 0
            })
        {
            continue;
        }
        let mut work = Context::work(context.closed, file_work_budget(file.input.source.len()));
        let mut metrics = Metrics::default();
        let language = file_language(&file.input).expect("eligible AST source");
        let lines = Arc::new(LineTable::new(
            &file.input.source,
            crate::code_rule_dsl::lines::terminators(language),
        ));
        #[cfg(any(test, feature = "test-hooks"))]
        crate::code_rule_dsl::matcher::note_line_table_construction();
        let old_failures = std::mem::take(&mut file.failures);
        let had_tape = file.tape.is_some();
        let doc = work.run(|| {
            restore_ast_doc(
                file,
                &mut grammars,
                context.closed,
                Arc::clone(&lines),
                &mut metrics,
            )
        })?;
        let failures = std::mem::replace(&mut file.failures, old_failures);
        if let Some(doc) = &doc
            && let Err(error) = work.run(|| {
                context
                    .anchor_corpus
                    .put(&file.input.path, doc, &matcher_budget_exhausted)
            })
        {
            eprintln!("SQL AST batch publication unavailable: {error}");
        }
        if let Some(doc) = &doc {
            let errors = SyntaxErrors::of_doc(doc);
            let root = Root::doc(doc.clone());
            let gates = FileGates::new(&file.input, root.root());
            let mut searched = rustc_hash::FxHashMap::default();
            let plans = file
                .candidates
                .ast
                .iter()
                .filter_map(|id| {
                    let grammar = candidate_grammar(&context.code_rules[id.0], id.1, &file.input);
                    let limits = &context.code_rules[id.0].capabilities.limits;
                    (file.input.source.len() <= limits.max_source_bytes
                        && limits.max_files != 0
                        && !file.failures.contains_key(id)
                        && !failures.contains_key(id)
                        && grammar.admits_source(&file.input.source, &errors, &mut searched)
                        && grammar.admits(&gates))
                    .then(|| crate::code_rule_dsl::matcher::p_anchors::plan_for(grammar))
                })
                .collect::<Vec<_>>();
            demands.insert(file.input.path.clone(), plans);
        }
        file.prepared = Some(Box::new(PreparedAst {
            doc,
            lines,
            failures,
            context: Some(work),
            metrics,
            had_tape,
        }));
    }
    // One broad rule frontier for all published files, before workers consume any candidates.
    let mut work = Context::work(
        context.closed,
        super::CLAUSE_WORK_BUDGET
            .saturating_mul(demands.values().map(Vec::len).sum::<usize>() as u64)
            .max(1),
    );
    #[cfg(feature = "code-rule-profile")]
    context
        .anchor_corpus
        .record_origins(context.code_rules.iter().map(Arc::as_ref));
    if let Err(error) = work.run(|| context.anchor_corpus.prepare_files(&demands)) {
        eprintln!("SQL AST batch unavailable; retaining authoritative candidates: {error}");
    }
    Ok(())
}

/// One file to evaluate in an apply.
pub(super) struct Job {
    pub(super) path: String,
    pub(super) file: FileState,
    /// Its adapter consumer pass runs after phase-A producer publication.
    pub(super) consumes: bool,
    pub(super) crossfile: Option<CrossFileConsumer>,
}

/// What every job of an apply reads.
#[derive(Clone, Copy)]
pub(super) struct JobContext<'a> {
    pub(super) code_rules: &'a [Arc<CompiledCodeRule>],
    pub(super) storage: Option<&'a StorageContext>,
    pub(super) closed: &'a Arc<AtomicBool>,
    /// Extract each Python file's call summary (a code rule holds `calls` terms).
    pub(super) summarize: bool,
    /// P's anchor corpus (the `p-anchor-corpus` path, open item O20).
    #[cfg(all(any(test, feature = "test-hooks"), feature = "p-anchor-corpus"))]
    pub(super) anchor_corpus: &'a Arc<crate::code_rule_dsl::matcher::Corpus>,
    /// What import targets resolve among (`resolution::ResolutionView`), where a clause reads them.
    pub(super) import_view: Option<&'a Arc<dyn crate::code_rule_dsl::resolution::ResolutionView>>,
    /// The clauses that read import targets: their results are never stored.
    pub(super) import_clauses: &'a HashSet<ClauseId>,
}

type Evaluated = Vec<(String, FileState, Result<Metrics>)>;

/// The stored local results of an apply's files, by source hash and result context.
type ResultManifest = HashMap<(HashKey, HashKey), Arc<Vec<StoredLocalResult>>>;

/// What the store holds for an apply's jobs, read in one batch before any job runs.
struct Prefetched {
    result_manifest: ResultManifest,
    stored_documents: documents::StoredDocuments,
}

/// Restores what the store holds for each job and evaluates the rest: serially for a few files,
/// on the worker pool for more.
#[cfg(not(all(any(test, feature = "test-hooks"), feature = "p-anchor-corpus")))]
pub(super) fn run_jobs(jobs: &mut Vec<Job>, context: &JobContext<'_>) -> Result<Evaluated> {
    let catalog = candidate_catalog(context.code_rules)?;
    let prefetched = Prefetched {
        result_manifest: prefetch_results(jobs, context, catalog)?,
        stored_documents: prefetch_documents(jobs, context)?,
    };
    let jobs = std::mem::take(jobs);
    let work = |job: Job, grammars: &mut BTreeMap<String, Arc<tape::Grammar>>| {
        run_job(job, grammars, context, &prefetched)
    };
    Ok(if jobs.len() < PARALLEL_FROM {
        let mut grammars = BTreeMap::new();
        jobs.into_iter()
            .map(|job| work(job, &mut grammars))
            .collect()
    } else {
        // Each job in the run under way here (a pool thread that takes one holds none: decision 0442).
        let carry = crate::code_rule_dsl::logic::profile::carry();
        crate::code_rule_dsl::logic::profile::on_cores(|| {
            jobs.into_par_iter()
                .carried()
                .map_init(BTreeMap::new, |grammars, job| {
                    let _in = carry.enter("evaluate job");
                    work(job, grammars)
                })
                .collect()
        })
    })
}

/// The stored local results of every job, where the store's results are reused.
fn prefetch_results(
    jobs: &[Job],
    context: &JobContext<'_>,
    catalog: CandidateCatalogIdentity,
) -> Result<ResultManifest> {
    Ok(match context.storage.filter(|_| REUSE_LOCAL_RESULTS) {
        Some(storage) => {
            let keys = jobs
                .iter()
                .map(|job| {
                    (
                        HashKey::from_sha256_digest(job.file.source_digest),
                        result_context(&job.file),
                    )
                })
                .collect::<Vec<_>>();
            #[cfg(any(test, feature = "test-hooks"))]
            if TEST_STORAGE_PREFETCH_FAILURE.replace(false) {
                return Err(invalid("injected local-result storage failure"));
            }
            storage
                .store
                .workspace_results(&keys, catalog)
                .map_err(|error| invalid(error.to_string()))?
        }
        None => HashMap::new(),
    })
}

/// The storage contract's batch request: every job's stored source and tapes.
fn prefetch_documents(
    jobs: &[Job],
    context: &JobContext<'_>,
) -> Result<documents::StoredDocuments> {
    Ok(match context.storage {
        Some(storage) => {
            let source_hashes = jobs
                .iter()
                .map(|job| HashKey::from_sha256_digest(job.file.source_digest))
                .collect::<Vec<_>>();
            documents::prefetch(&storage.store, &source_hashes)?
        }
        None => documents::StoredDocuments::default(),
    })
}

/// Restores what the store holds for each job and evaluates the rest: serially for a few files,
/// on the worker pool for more.
/// P's: every file's stored state is read first, then its document published to the anchor
/// corpus and the corpus prepared for all rules, before workers consume any candidates (the
/// `p-anchor-corpus` path, open item O20).
#[cfg(all(any(test, feature = "test-hooks"), feature = "p-anchor-corpus"))]
pub(super) fn run_jobs(jobs: &mut Vec<Job>, context: &JobContext<'_>) -> Result<Evaluated> {
    let catalog = candidate_catalog(context.code_rules)?;
    let prefetched = Prefetched {
        result_manifest: prefetch_results(jobs, context, catalog)?,
        stored_documents: prefetch_documents(jobs, context)?,
    };
    let mut storage_times = Vec::with_capacity(jobs.len());
    for job in jobs.iter_mut() {
        let storage_started = Instant::now();
        #[cfg(feature = "code-rule-profile")]
        let _storage_read_timer = profile::PhaseTimer::start(profile::Phase::StoreRead);
        if let Some(storage) = context.storage {
            restore_job(
                &job.path,
                &mut job.file,
                &mut BTreeMap::new(),
                context,
                storage,
                &prefetched,
            )?;
        }
        #[cfg(feature = "code-rule-profile")]
        drop(_storage_read_timer);
        storage_times.push(storage_started.elapsed().as_nanos() as u64);
    }
    prepare_candidates(jobs, context)?;
    let jobs = std::mem::take(jobs);
    let work = |(job, storage_read_nanoseconds): (Job, u64),
                grammars: &mut BTreeMap<String, Arc<tape::Grammar>>| {
        let Job {
            path,
            mut file,
            consumes,
            crossfile,
        } = job;
        let _corpus =
            crate::code_rule_dsl::matcher::CorpusSlot::install(Arc::clone(context.anchor_corpus));
        let work = check_closed(context.closed).and_then(|()| {
            #[cfg(feature = "code-rule-profile")]
            let _worker_profile = profile::WorkerProfile::start();
            let mut metrics = evaluate_job(&mut file, consumes, crossfile, grammars, context)?;
            metrics.storage_read_nanoseconds = storage_read_nanoseconds;
            Ok(metrics)
        });
        CrossFileScheduler::retain_scopes(&mut file, consumes);
        (path, file, work)
    };
    Ok(if jobs.len() < PARALLEL_FROM {
        let mut grammars = BTreeMap::new();
        jobs.into_iter()
            .zip(storage_times)
            .map(|job| work(job, &mut grammars))
            .collect()
    } else {
        // Each job in the run under way here (a pool thread that takes one holds none: decision 0442).
        let carry = crate::code_rule_dsl::logic::profile::carry();
        crate::code_rule_dsl::logic::profile::on_cores(|| {
            jobs.into_par_iter()
                .carried()
                .zip(storage_times.into_par_iter().carried())
                .map_init(BTreeMap::new, |grammars, job| {
                    let _in = carry.enter("evaluate job");
                    work(job, grammars)
                })
                .collect()
        })
    })
}

/// Restores and evaluates one job's file unless the workspace closed, then keeps the scopes its
/// consumers' pass reads.
#[cfg(not(all(any(test, feature = "test-hooks"), feature = "p-anchor-corpus")))]
fn run_job(
    job: Job,
    grammars: &mut BTreeMap<String, Arc<tape::Grammar>>,
    context: &JobContext<'_>,
    prefetched: &Prefetched,
) -> (String, FileState, Result<Metrics>) {
    let Job {
        path,
        mut file,
        consumes,
        crossfile,
    } = job;
    let work = check_closed(context.closed).and_then(|()| {
        restore_and_evaluate(
            &path, &mut file, consumes, crossfile, grammars, context, prefetched,
        )
    });
    CrossFileScheduler::retain_scopes(&mut file, consumes);
    (path, file, work)
}

/// Restores what the store holds for the job's file, then evaluates it.
#[cfg(not(all(any(test, feature = "test-hooks"), feature = "p-anchor-corpus")))]
fn restore_and_evaluate(
    path: &str,
    file: &mut FileState,
    consumes: bool,
    crossfile: Option<CrossFileConsumer>,
    grammars: &mut BTreeMap<String, Arc<tape::Grammar>>,
    context: &JobContext<'_>,
    prefetched: &Prefetched,
) -> Result<Metrics> {
    #[cfg(feature = "code-rule-profile")]
    let _worker_profile = profile::WorkerProfile::start();
    let storage_started = Instant::now();
    #[cfg(feature = "code-rule-profile")]
    let _storage_read_timer = profile::PhaseTimer::start(profile::Phase::StoreRead);
    if let Some(storage) = context.storage {
        restore_job(path, file, grammars, context, storage, prefetched)?;
    }
    #[cfg(feature = "code-rule-profile")]
    drop(_storage_read_timer);
    let storage_read_nanoseconds = storage_started.elapsed().as_nanos() as u64;
    let mut metrics = evaluate_job(file, consumes, crossfile, grammars, context)?;
    metrics.storage_read_nanoseconds = storage_read_nanoseconds;
    Ok(metrics)
}

/// Restores the call summary, results and documents the store holds for `file`, and reads back
/// its source where a pass still needs it.
fn restore_job(
    path: &str,
    file: &mut FileState,
    grammars: &mut BTreeMap<String, Arc<tape::Grammar>>,
    context: &JobContext<'_>,
    storage: &StorageContext,
    prefetched: &Prefetched,
) -> Result<()> {
    let source_hash = HashKey::from_sha256_digest(file.source_digest);
    let result_key = (source_hash, result_context(file));
    let persisted = prefetched
        .result_manifest
        .get(&result_key)
        .map(|results| results.as_slice());
    if context.summarize {
        CrossFileScheduler::restore_summary(file, persisted.unwrap_or_default());
    }
    restore_persisted_file(
        &prefetched.stored_documents,
        storage.store.as_ref(),
        file,
        grammars,
        context.code_rules,
        persisted,
        source_hash,
    )?;
    // A stored file whose source was dropped is read back only for an adapter consumer pass the
    // store did not answer.
    if needs_stored_source(file) {
        let stored = prefetched
            .stored_documents
            .objects
            .get(&source_hash)
            .ok_or_else(|| invalid(format!("{path} is not in the store")))?;
        file.input.source =
            Arc::new(documents::stored_source(&storage.store, stored, path)?.into());
    }
    Ok(())
}

/// Whether the store left some of `file`'s candidates unanswered and dropped its source.
fn needs_stored_source(file: &FileState) -> bool {
    let unanswered = (!file.candidates.ast.is_empty() && !file.selector_skipped)
        || !file.candidates.regex.is_empty();
    unanswered && file.input.source.is_empty() && file.stored.is_some()
}

/// Evaluates the job's file under its consumers' pass and the import view, then summarizes its
/// calls.
fn evaluate_job(
    file: &mut FileState,
    consumes: bool,
    crossfile: Option<CrossFileConsumer>,
    grammars: &mut BTreeMap<String, Arc<tape::Grammar>>,
    context: &JobContext<'_>,
) -> Result<Metrics> {
    let closed = context.closed;
    // The shared steps' budget grows with the file; each clause has its own allowance. A file
    // prepared before the workers ran (the `p-anchor-corpus` path) goes on with its preparation's.
    let budget = match file.prepared.as_mut().and_then(|p| p.context.take()) {
        Some(context) => MatchBudget::resume(context),
        None => MatchBudget::work(closed, file_work_budget(file.input.source.len())),
    };
    let preparation_metrics = file
        .prepared
        .as_mut()
        .map(|p| std::mem::take(&mut p.metrics))
        .unwrap_or_default();
    let transient = file.transient_failure && crossfile.is_some();
    // A consumers' pass, or a pass over the clauses the store did not answer, runs some of the
    // file's clauses only.
    let partial = crossfile.is_some() || !file.restored_result_ids.is_empty();
    #[cfg(any(test, feature = "test-hooks"))]
    let consumer_budget = crossfile.is_some().then(|| {
        super::TEST_CLAUSE_WORK_BUDGET.replace(
            super::TEST_CONSUMER_CLAUSE_WORK_BUDGET
                .get()
                .or(super::TEST_CLAUSE_WORK_BUDGET.get()),
        )
    });
    let _consumer = CrossFileScheduler::install(crossfile);
    let _view = context.import_view.map(|view| Arc::clone(view).install());
    let mut restored = None;
    let evaluated = evaluate_file(
        file,
        context.code_rules,
        grammars,
        closed,
        partial,
        &budget,
        &mut restored,
    );
    #[cfg(any(test, feature = "test-hooks"))]
    if let Some(previous) = consumer_budget {
        super::TEST_CLAUSE_WORK_BUDGET.set(previous);
    }
    let mut metrics = evaluated?;
    metrics.merge(preparation_metrics);
    mark_import_clauses_unstored(file, context.import_clauses);
    // A consumers' pass after a transient evaluation of the file stays transient.
    file.transient_failure |= transient;
    summarize_calls(
        file,
        grammars,
        context,
        &mut metrics,
        consumes,
        restored,
        &budget,
    )?;
    Ok(metrics)
}

/// What a target resolves to depends on more than the file: no store may answer it.
fn mark_import_clauses_unstored(file: &mut FileState, import_clauses: &HashSet<ClauseId>) {
    for id in &file.candidates.ast {
        if import_clauses.contains(id) {
            file.unstored.insert(*id);
        }
    }
}

/// Extracts the file's call summary where a code rule holds `calls` terms.
fn summarize_calls(
    file: &mut FileState,
    grammars: &mut BTreeMap<String, Arc<tape::Grammar>>,
    context: &JobContext<'_>,
    metrics: &mut Metrics,
    consumes: bool,
    restored: Option<tape::TapeDoc>,
    budget: &MatchBudget,
) -> Result<()> {
    if context.summarize {
        CrossFileScheduler::summarize_file(
            file,
            grammars,
            context.closed,
            metrics,
            consumes,
            restored,
        )?;
        // The summary's own work spends the file's budget too: a summary it cut short is opaque,
        // this workspace's alone.
        file.transient_failure |= budget.shared_spent();
    }
    Ok(())
}

/// Evaluates `file`'s candidates. `restored` receives the document its AST clauses were read on,
/// for the job's summary pass to read rather than restore the tape again. `partial`: the pass runs
/// some of the file's clauses only (`FileState::unstored`).
pub fn evaluate_file(
    file: &mut FileState,
    code_rules: &[Arc<CompiledCodeRule>],
    grammars: &mut BTreeMap<String, Arc<tape::Grammar>>,
    closed: &AtomicBool,
    partial: bool,
    budget: &MatchBudget,
    restored: &mut Option<tape::TapeDoc>,
) -> Result<Metrics> {
    crate::code_rule_dsl::prof::count("workspace.file_evaluations", 1);
    let mut metrics = Metrics {
        files: 1,
        avoided_tape_reads: usize::from(file.selector_skipped),
        tapes_from_store: usize::from(file.tape_from_store),
        restored_local_results: file.restored_local_results,
        ..Metrics::default()
    };
    for id in file.candidates.regex.iter().chain(&file.candidates.ast) {
        file.failures.remove(id);
        file.unstored.remove(id);
    }
    // The work a clause spends depends on the clauses run before it in the same pass (the scope
    // tables, names and verdicts they leave built), and on the tables an earlier pass left. Over
    // all of the file's clauses, from nothing built, that is fixed by the content and the catalog;
    // in any other pass, running out of work is not the content's verdict.
    let history = partial
        || file.scopes.as_ref().is_some_and(|(revision, tables)| {
            *revision == file.source_revision && !tables.is_empty()
        });
    let mut work = ClauseWork::new(file.input.source.len());
    // A parse below sets it again; a file whose AST results were all restored keeps theirs.
    if !file.candidates.ast.is_empty() {
        file.syntax = None;
    }
    let source_len = file.input.source.len();
    // Apply source caps before constructing an index or a parser.
    let eligible = |id: &ClauseId| {
        let limits = &code_rules[id.0].capabilities.limits;
        source_len <= limits.max_source_bytes && limits.max_files != 0
    };
    let needs_lines = (!file.selector_skipped && file.candidates.ast.iter().any(&eligible))
        || file.candidates.regex.iter().any(|id| {
            eligible(id)
                && matches!(
                    &code_rules[id.0].clauses[id.1].kind,
                    ClauseKind::Forbid(Query::Regex {
                        source: RegexSource::Content,
                        ..
                    })
                )
        });
    let line_index_started = Instant::now();
    let terminators = crate::code_rule_dsl::lines::terminators_of(file_language(&file.input));
    let prepared_lines = file
        .prepared
        .as_ref()
        .map(|prepared| Arc::clone(&prepared.lines));
    let lines = needs_lines.then(|| {
        prepared_lines
            .clone()
            .unwrap_or_else(|| Arc::new(LineTable::new(&file.input.source, terminators)))
    });
    #[cfg(any(test, feature = "test-hooks"))]
    if lines.is_some() && prepared_lines.is_none() {
        crate::code_rule_dsl::matcher::note_line_table_construction();
    }
    metrics.line_index_nanoseconds = line_index_started.elapsed().as_nanos() as u64;
    #[cfg(feature = "code-rule-profile")]
    let _line_owner = lines
        .as_ref()
        .map(|index| profile::LineOwner::start(index.estimated_bytes()));
    #[cfg(feature = "code-rule-profile")]
    let regex_timer = profile::PhaseTimer::start(profile::Phase::Regex);
    let regex_started = Instant::now();
    for &id in &file.candidates.regex {
        let code_rule = &code_rules[id.0];
        let clause = &code_rule.clauses[id.1];
        let witnesses = file.witnesses.entry(id).or_default();
        witnesses.clear();
        let limits = &code_rule.capabilities.limits;
        let (regex, source, options) = match &clause.kind {
            ClauseKind::Forbid(Query::Regex {
                regex,
                source,
                options,
            }) => (regex, source, options),
            // The file itself is the witness: no content is read, so no source cap applies.
            ClauseKind::Forbid(Query::File) => {
                if limits.max_files == 0 {
                    file.failures
                        .insert(id, (INPUT_LIMIT, "file input budget exceeded"));
                } else if !file.failures.contains_key(&id) {
                    witnesses.push(Witness {
                        sql_violation: None,
                        path: file.input.path.clone(),
                        span: None,
                        captures: Captures::default(),
                        message: None,
                        fix: None,
                        ignored: false,
                    });
                    metrics.witnesses += 1;
                }
                continue;
            }
            _ => unreachable!("a regex candidate is a regex or file forbid"),
        };
        if options
            .paths
            .as_ref()
            .is_some_and(|paths| !paths.matches(&file.input.path))
        {
            continue;
        }
        if file.input.source.len() > limits.max_source_bytes || limits.max_files == 0 {
            file.failures
                .insert(id, (INPUT_LIMIT, "file input budget exceeded"));
            continue;
        }
        if file.failures.contains_key(&id) {
            continue;
        }
        let (haystack, offset) = query::regex_haystack(source, &file.input);
        // A path match lies in no source text: its witness has no span.
        let span = |start: usize, end: usize| match source {
            RegexSource::Content => Some(
                lines
                    .as_ref()
                    .expect("eligible content has line table")
                    .span(start + offset, end + offset),
            ),
            RegexSource::Path => None,
        };
        // Each clause scans under its own allowance, so one clause's matches spend none of
        // another's; the file's clause-work ceiling bounds them together.
        let Some(((matches, complete), ran)) = work.run(haystack.len(), || {
            query::regex_query_matches(
                regex,
                source,
                haystack,
                options,
                limits.max_witnesses.saturating_add(1),
            )
        }) else {
            file.failures
                .insert(id, (FILE_BUDGET_EXCEEDED, FILE_CLAUSE_WORK_EXCEEDED));
            file.unstored.insert(id);
            continue;
        };
        let plain =
            regex.capture_names().flatten().next().is_none() && clause.violation.fix.is_none();
        let mut stopped = false;
        for matched in matches {
            let range = matched.range;
            let offset = matched.context.start;
            let context = &haystack[matched.context];
            let span = |start, end| {
                let mut result = span(offset + start, offset + end);
                if let (Some(line), Some(result)) = (matched.line, result.as_mut()) {
                    result.start_line = line;
                    result.end_line = line;
                    result.start_column = start;
                    result.end_column = end;
                }
                result
            };
            if witnesses.len() >= limits.max_witnesses {
                // An output cap, not a work limit: the clause found more than it may report.
                file.failures
                    .insert(id, (WITNESS_LIMIT, "file match budget exceeded"));
                stopped = true;
                break;
            }
            let found = regex
                .captures_at(context, range.start)
                .expect("a regex match has captures");
            assert_eq!(found.get(0).expect("whole match").range(), range);
            if plain {
                witnesses.push(Witness {
                    sql_violation: None,
                    path: file.input.path.clone(),
                    span: span(range.start, range.end),
                    captures: Captures::default(),
                    message: None,
                    fix: None,
                    ignored: false,
                });
            } else {
                witnesses.push(violations::regex_witness(
                    &file.input.path,
                    regex,
                    &found,
                    Some(&clause.violation),
                    span,
                ));
            }
            // A decision is answered by its first witness.
            if clause.decision {
                stopped = true;
                break;
            }
        }
        if !stopped && !complete {
            if ran == Ran::Ceiling {
                file.failures
                    .insert(id, (FILE_BUDGET_EXCEEDED, FILE_CLAUSE_WORK_EXCEEDED));
                file.unstored.insert(id);
            } else {
                file.failures
                    .insert(id, ("budget-exceeded", "file match budget exceeded"));
            }
        }
        metrics.witnesses += witnesses.len();
    }
    #[cfg(feature = "code-rule-profile")]
    drop(regex_timer);
    metrics.regex_nanoseconds = regex_started.elapsed().as_nanos() as u64;
    // Input limits hold for every AST candidate, including those a selector-index miss answers.
    let mut any_eligible = false;
    for &id in &file.candidates.ast {
        file.witnesses.remove(&id);
        if !eligible(&id) {
            file.failures
                .insert(id, (INPUT_LIMIT, "file input budget exceeded"));
        } else if !file.failures.contains_key(&id) {
            file.witnesses.insert(id, Vec::new());
            any_eligible = true;
        }
    }
    if !file.candidates.ast.is_empty() && !file.selector_skipped {
        metrics.restored_tapes += usize::from(
            file.prepared
                .as_ref()
                .map_or(file.tape.is_some(), |p| p.had_tape),
        );
        if any_eligible {
            *restored = evaluate_ast_file(
                file,
                code_rules,
                grammars,
                closed,
                lines,
                &mut work,
                &mut metrics,
            )?;
        }
    }
    for witness in file.witnesses.values_mut().flatten() {
        witness.path.clone_from(&file.input.path);
    }
    // The workspace closing or the inline deadline passing can surface as any budget failure, or
    // as a matcher that stopped early: such an evaluation is not the content's verdict, so it is
    // retried and never persisted. Neither is one whose shared work (parse, tape, anchor index)
    // ran out: how much of it an evaluation does depends on what an earlier one stored. A clause
    // running out of its own allowance is the verdict (where `history` allows), and an evaluation
    // that finished is kept, however late it finished.
    file.transient_failure = budget.interrupted() || budget.shared_spent();
    if history {
        let candidates = Arc::clone(&file.candidates);
        for id in candidates.regex.iter().chain(&candidates.ast) {
            if file.failures.get(id).is_some_and(|(code, _)| {
                *code == "budget-exceeded" || *code == FILE_BUDGET_EXCEEDED
            }) {
                file.unstored.insert(*id);
            }
        }
    }
    Ok(metrics)
}

pub(super) fn restore_ast_doc(
    file: &mut FileState,
    grammars: &mut BTreeMap<String, Arc<tape::Grammar>>,
    closed: &AtomicBool,
    lines: Arc<LineTable>,
    metrics: &mut Metrics,
) -> Result<Option<tape::TapeDoc>> {
    let language = file_language(&file.input).expect("AST candidate has a supported language");
    let grammar = if let Some(grammar) = grammars.get(&file.input.language) {
        Arc::clone(grammar)
    } else {
        match tape::Grammar::new(language) {
            Ok(grammar) => {
                grammars.insert(file.input.language.clone(), Arc::clone(&grammar));
                grammar
            }
            Err(_) => {
                for &id in &file.candidates.ast {
                    file.failures
                        .entry(id)
                        .or_insert(("adapter-error", "file grammar cannot be taped"));
                }
                return Ok(None);
            }
        }
    };
    if file.tape.is_none()
        && let Err(failure) = encode_tape(file, language, &grammar, closed, metrics)?
    {
        for &id in &file.candidates.ast {
            file.failures.entry(id).or_insert(failure);
        }
        return Ok(None);
    }
    if file
        .tape
        .as_ref()
        .is_none_or(|(revision, _)| *revision != file.source_revision)
    {
        for &id in &file.candidates.ast {
            file.failures
                .entry(id)
                .or_insert(("adapter-error", "file tape revision mismatch"));
        }
        return Ok(None);
    }
    #[cfg(feature = "code-rule-profile")]
    let _decode_timer = profile::PhaseTimer::start(profile::Phase::TapeDecode);
    let doc = match tape::TapeDoc::restore_with_lines(
        Arc::clone(&file.input.source),
        grammar,
        &file.tape.as_ref().expect("encoded tape").1,
        Arc::clone(&lines),
        &matcher_budget_exhausted,
    ) {
        Ok(doc) => doc,
        Err(_) => {
            let code = if matcher_budget_observed() {
                FILE_BUDGET_EXCEEDED
            } else {
                "adapter-error"
            };
            for &id in &file.candidates.ast {
                file.failures
                    .entry(id)
                    .or_insert((code, "file tape restoration failed"));
            }
            return Ok(None);
        }
    };
    #[cfg(feature = "code-rule-profile")]
    {
        drop(_decode_timer);
        profile::record_transient(doc.navigation_bytes());
    }
    Ok(Some(doc))
}

/// The document the clauses were read on, `None` where none was restored.
fn evaluate_ast_file(
    file: &mut FileState,
    code_rules: &[Arc<CompiledCodeRule>],
    grammars: &mut BTreeMap<String, Arc<tape::Grammar>>,
    closed: &AtomicBool,
    lines: Option<Arc<LineTable>>,
    work: &mut ClauseWork,
    metrics: &mut Metrics,
) -> Result<Option<tape::TapeDoc>> {
    let _projections = violations::projection::Scope::enter();
    let lines = lines.expect("eligible AST file has a line index");
    let doc = if let Some(prepared) = file.prepared.take() {
        file.failures.extend(prepared.failures);
        let Some(doc) = prepared.doc else {
            return Ok(None);
        };
        doc
    } else {
        let Some(doc) = restore_ast_doc(file, grammars, closed, Arc::clone(&lines), metrics)?
        else {
            return Ok(None);
        };
        doc
    };
    #[cfg(feature = "code-rule-profile")]
    let _doc_owner = profile::DocOwner::start();
    // A file that embeds code is several documents (`embed`): its own tree, then each program it
    // embeds. Each clause reads one of them (`ast.embedded`), with that document's syntax errors,
    // anchors, scope tables and coordinates.
    let mut documents = vec![doc.clone()];
    if let Some(guests) = doc.guests() {
        documents.extend(guests.iter().map(|guest| guest.doc.clone()));
    }
    // Each candidate slot's document and matcher; `None` where the file holds no program the
    // clause reads.
    let placed = file
        .candidates
        .ast
        .iter()
        .map(|id| {
            let matchers = clause_matchers(&code_rules[id.0], id.1);
            documents.iter().enumerate().find_map(|(index, document)| {
                document_matcher(matchers, &file.input, document).map(|grammar| (index, grammar))
            })
        })
        .collect::<Vec<_>>();
    // Which clauses ran to an answer (or failed on their own); the rest are failed below. A clause
    // over a program the file does not embed has nothing to read: it answers.
    let mut settled = placed.iter().map(Option::is_none).collect::<Vec<_>>();
    let nodes = doc.transducer_len();
    // A clause crossing between the documents (`embedded`, `host`) reads around every one's errors;
    // they are gathered only where some clause crosses.
    let file_errors = if placed.iter().flatten().any(|(_, grammar)| grammar.crosses) {
        SyntaxErrors::of_file(&doc)
    } else {
        SyntaxErrors::from_ranges(Vec::new())
    };
    for (index, document) in documents.into_iter().enumerate() {
        let slots = placed
            .iter()
            .enumerate()
            .filter_map(|(slot, place)| {
                place
                    .filter(|(at, _)| *at == index)
                    .map(|(_, grammar)| (slot, grammar))
            })
            .collect::<Vec<_>>();
        if slots.is_empty() {
            // A document no clause reads still has its errors: the file was read around them.
            let errors = SyntaxErrors::of_doc(&document);
            if !errors.is_empty() {
                let (SyntaxReading::Partial(message) | SyntaxReading::Unread(message)) =
                    errors.reading(&lines, file.input.source.len());
                file.syntax.get_or_insert(message);
            }
            continue;
        }
        evaluate_document(
            file,
            code_rules,
            document,
            &slots,
            &file_errors,
            &lines,
            metrics,
            work,
            &mut settled,
        )?;
    }
    #[cfg(feature = "code-rule-profile")]
    profile::record_nodes(metrics.visited_nodes);
    for (slot, &id) in file.candidates.ast.iter().enumerate() {
        let code_rule = &code_rules[id.0];
        if file.input.source.len() > code_rule.capabilities.limits.max_source_bytes
            || code_rule.capabilities.limits.max_files == 0
        {
            continue;
        }
        if metrics.visited_nodes > code_rule.capabilities.limits.visits_for(nodes) {
            file.failures
                .insert(id, ("budget-exceeded", "file AST work budget exceeded"));
        } else if !settled[slot] && !file.failures.contains_key(&id) {
            // The workspace closed, or the file's own budget ran out, before the clause ran: what
            // the clauses before it spent decided that, so the result is not the clause's own. (A
            // clause that failed before dispatch, for the file's syntax, keeps its own failure.)
            file.failures
                .insert(id, (FILE_BUDGET_EXCEEDED, "file AST work budget exceeded"));
            file.unstored.insert(id);
        }
    }
    Ok(Some(doc))
}

/// The matchers of an AST clause, one per dialect it compiled for.
fn clause_matchers(code_rule: &CompiledCodeRule, clause: usize) -> &[GrammarMatcher] {
    let ClauseKind::Forbid(Query::Ast { matchers, .. }) = &code_rule.clauses[clause].kind else {
        unreachable!("an AST candidate is an AST clause")
    };
    matchers
}

/// Runs the candidate clauses `slots` (slot, matcher) read on one document of the file (`embed`):
/// the file's own tree or a program it embeds. Its syntax errors (as ranges of the file) decide
/// which clauses run around them; its anchor index selects the roots; its scope tables join the
/// file's, which hold every document's. Marks in `settled` the slots that ran to an answer.
#[allow(clippy::too_many_arguments)]
/// Whether the document may hold a root of `grammar`'s clause, by its presence (decision 0434 §4): a clause none of
/// whose root kinds the document has matches nothing in it, and no anchor index is built for it.
fn admits_presence(doc: &tape::TapeDoc, grammar: &GrammarMatcher) -> bool {
    let admits = grammar
        .anchors
        .root_kinds()
        .is_none_or(|kinds| kinds.iter().any(|&kind| doc.may_have_kind(kind)));
    #[cfg(any(test, feature = "test-hooks"))]
    if !admits {
        PRESENCE_RULED_OUT.set(PRESENCE_RULED_OUT.get() + 1);
    }
    admits
}

#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    static PRESENCE_RULED_OUT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The (clause, document) pairs this thread's presence tests ruled out, and the count restarted.
#[cfg(any(test, feature = "test-hooks"))]
pub fn take_presence_ruled_out() -> usize {
    PRESENCE_RULED_OUT.replace(0)
}

fn evaluate_document(
    file: &mut FileState,
    code_rules: &[Arc<CompiledCodeRule>],
    doc: tape::TapeDoc,
    slots: &[(usize, &GrammarMatcher)],
    file_errors: &SyntaxErrors,
    lines: &Arc<LineTable>,
    metrics: &mut Metrics,
    work: &mut ClauseWork,
    settled: &mut [bool],
) -> Result<()> {
    let errors = SyntaxErrors::of_doc(&doc);
    record_syntax_reading(file, slots, &errors, lines);
    let root = Root::doc(doc.clone());
    // The gates' file facts are read once for the document, whichever candidate reads them.
    let gates = FileGates::new(&file.input, root.root());
    fail_incomplete_candidates(
        &mut file.failures,
        &file.candidates.ast,
        slots,
        &gates,
        &errors,
        file_errors,
    );
    #[cfg(any(test, feature = "test-hooks"))]
    pause_at_test_phase("restored-doc", &file.input.source);
    // A document's node and utility visits grow with it (`Limits::visits_for`).
    let nodes = doc.transducer_len();
    let max_nodes = slots
        .iter()
        .map(|&(slot, _)| file.candidates.ast[slot])
        .filter(|id| !file.failures.contains_key(id))
        .map(|id| code_rules[id.0].capabilities.limits.visits_for(nodes))
        .max()
        .unwrap_or(0);
    // A clause whose matcher needs text the document lacks matches no root: it selects none. The
    // clauses share many literals, each searched for once.
    let text = ast_grep_core::Doc::get_source(&doc).as_str();
    let mut searched = rustc_hash::FxHashMap::<&str, bool>::default();
    let runs = slots
        .iter()
        .map(|&(slot, grammar)| {
            let read = if grammar.crosses {
                file_errors
            } else {
                &errors
            };
            !file.failures.contains_key(&file.candidates.ast[slot])
                && admits_presence(&doc, grammar)
                && grammar.admits_source(text, read, &mut searched)
                && grammar.admits(&gates)
        })
        .collect::<Vec<_>>();
    #[cfg(not(all(any(test, feature = "test-hooks"), feature = "p-anchor-corpus")))]
    let plans = slots
        .iter()
        .zip(&runs)
        .filter(|(_, runs)| **runs)
        .map(|((_, grammar), _)| grammar.anchors.as_ref())
        .collect::<Vec<_>>();
    // P's plans for W's grammars, as P's corpus keys them (the `p-anchor-corpus` path, O20).
    #[cfg(all(any(test, feature = "test-hooks"), feature = "p-anchor-corpus"))]
    let p_plans = slots
        .iter()
        .zip(&runs)
        .filter(|(_, runs)| **runs)
        .map(|((_, grammar), _)| crate::code_rule_dsl::matcher::p_anchors::plan_for(grammar))
        .collect::<Vec<_>>();
    #[cfg(all(any(test, feature = "test-hooks"), feature = "p-anchor-corpus"))]
    let plans = p_plans.iter().map(Arc::as_ref).collect::<Vec<_>>();
    #[cfg(feature = "code-rule-profile")]
    let index_timer = profile::PhaseTimer::start(profile::Phase::Index);
    // A document where no clause runs (each ruled out by its presence or its text) builds no index: nothing selects.
    let any_runs = runs.iter().any(|&runs| runs);
    #[cfg(not(all(any(test, feature = "test-hooks"), feature = "p-anchor-corpus")))]
    let index = any_runs
        .then(|| FileAnchorIndex::build(&root, &plans, max_nodes, matcher_budget_exhausted));
    // The corpus holds each file's primary document under its path; a document it does not
    // hold (an embedded program, whose digest differs) selects no roots and is walked whole.
    #[cfg(all(any(test, feature = "test-hooks"), feature = "p-anchor-corpus"))]
    let index = any_runs.then(|| {
        crate::code_rule_dsl::matcher::p_anchors::sql::FileAnchorIndex::build_at(
            &root,
            &plans,
            max_nodes,
            matcher_budget_exhausted,
            &file.input.path,
        )
    });
    metrics.visited_nodes += index.as_ref().map_or(0, |index| index.visited_nodes());
    #[cfg(feature = "code-rule-profile")]
    drop(index_timer);
    #[cfg(feature = "code-rule-profile")]
    if let Some(index) = &index {
        profile::record_index(index.len(), index.estimated_bytes(), index.complete());
    }
    // A clause's anchor selection is its own work: it runs under the clause's allowance.
    #[cfg(not(all(any(test, feature = "test-hooks"), feature = "p-anchor-corpus")))]
    let select = |position: usize| -> Option<Arc<[u32]>> {
        if !runs[position] {
            return Some(Arc::from([]));
        }
        select_roots(
            index.as_ref().expect("a clause runs"),
            &slots[position].1.anchors,
        )
    };
    #[cfg(all(any(test, feature = "test-hooks"), feature = "p-anchor-corpus"))]
    let select = |position: usize| -> Option<Arc<[u32]>> {
        if !runs[position] {
            return Some(Arc::from([]));
        }
        #[cfg(feature = "code-rule-profile")]
        let _selection_timer = profile::PhaseTimer::start(profile::Phase::Selection);
        let index = index.as_ref().expect("a clause runs");
        let roots = index.selected(&crate::code_rule_dsl::matcher::p_anchors::plan_for(
            slots[position].1,
        ));
        #[cfg(feature = "code-rule-profile")]
        profile::record_selection(
            roots.as_ref().map_or(index.len(), |roots| roots.len()),
            roots.is_none(),
        );
        roots
    };
    let mut util_work = file
        .candidates
        .ast
        .iter()
        .map(|id| code_rules[id.0].capabilities.limits.visits_for(nodes))
        .collect::<Vec<_>>();
    #[cfg(feature = "code-rule-profile")]
    let _dispatch_timer = profile::PhaseTimer::start(profile::Phase::Dispatch);
    let scopes = FileScopeSlot::install(
        file.scopes
            .as_ref()
            .filter(|(revision, _)| *revision == file.source_revision)
            .map(|(_, tables)| tables.clone())
            .unwrap_or_default(),
        file.input.module.clone(),
        errors.hide_bindings(),
    )
    .file(&file.input);
    let match_started = Instant::now();
    let ran = evaluate_clauses(
        file,
        code_rules,
        slots,
        root.root().get_doc(),
        (&errors, file_errors),
        metrics,
        &mut util_work,
        work,
        &runs,
        select,
    )?;
    for (&(slot, _), ran) in slots.iter().zip(ran) {
        settled[slot] = ran;
    }
    keep_scope_tables(file, scopes.tables());
    metrics.ast_match_nanoseconds += match_started.elapsed().as_nanos() as u64;
    #[cfg(any(test, feature = "test-hooks"))]
    pass_deadline_at_test_phase("checks-done");
    Ok(())
}

/// Records the syntax errors of a document the candidate clauses `slots` read.
fn record_syntax_reading(
    file: &mut FileState,
    slots: &[(usize, &GrammarMatcher)],
    errors: &SyntaxErrors,
    lines: &Arc<LineTable>,
) {
    if !errors.is_empty() {
        match errors.reading(lines, file.input.source.len()) {
            // No AST clause runs on a document the parser did not read, sound or not; the failure
            // reports `file.syntax` in place of its static message (`results::failure_message`).
            SyntaxReading::Unread(message) => {
                // A whole-file syntax gate (`invalid_syntax`) reads the errors as content.
                for &(slot, grammar) in slots {
                    if grammar.invalid_syntax.is_none() {
                        file.failures
                            .entry(file.candidates.ast[slot])
                            .or_insert(("source-incomplete", UNREAD));
                    }
                }
                file.syntax.get_or_insert(message);
            }
            SyntaxReading::Partial(message) => {
                file.syntax.get_or_insert(message);
            }
        }
    }
}

/// Fails the candidate clauses `slots` that are unsound around the syntax errors they read.
fn fail_incomplete_candidates(
    failures: &mut BTreeMap<ClauseId, LocalFailure>,
    candidates: &[ClauseId],
    slots: &[(usize, &GrammarMatcher)],
    gates: &FileGates<'_, '_, tape::TapeDoc>,
    errors: &SyntaxErrors,
    file_errors: &SyntaxErrors,
) {
    for &(slot, grammar) in slots {
        let id = candidates[slot];
        // A clause reads around its document's errors, or, crossing to the file's other document,
        // every document's. A file the query's file gates exclude matches nothing, errors or not.
        let read = if grammar.crosses { file_errors } else { errors };
        if !failures.contains_key(&id)
            && grammar.invalid_syntax.is_none()
            && read.incomplete(grammar)
            && grammar.admits(gates)
        {
            failures.insert(id, ("source-incomplete", SYNTAX_ERRORS));
        }
    }
}

/// The node ids of the roots `index` selects for a clause's anchor `plan`; `None` for every root.
#[cfg(not(all(any(test, feature = "test-hooks"), feature = "p-anchor-corpus")))]
fn select_roots(
    index: &FileAnchorIndex<'_, tape::TapeDoc>,
    plan: &AnchorPlan,
) -> Option<Arc<[u32]>> {
    #[cfg(feature = "code-rule-profile")]
    let _selection_timer = profile::PhaseTimer::start(profile::Phase::Selection);
    let selection = index.select(plan);
    #[cfg(feature = "code-rule-profile")]
    profile::record_selection(
        match &selection {
            Selection::All => index.len(),
            Selection::Roots(roots) => roots.len(),
        },
        matches!(selection, Selection::All),
    );
    match selection {
        Selection::All => None,
        Selection::Roots(roots) => Some(
            roots
                .iter()
                .map(|&ordinal| index.node(ordinal).node_id() as u32)
                .collect(),
        ),
    }
}

/// The file keeps the tables every document's evaluation built.
fn keep_scope_tables(file: &mut FileState, tables: Vec<Arc<ScopeTable>>) {
    if !tables.is_empty() {
        match &mut file.scopes {
            Some((revision, known)) if *revision == file.source_revision => {
                merge_scope_tables(known, tables);
            }
            scopes => *scopes = Some((file.source_revision, tables)),
        }
    }
}

/// Adds to `known` each of `tables` whose language and reading it lacks.
fn merge_scope_tables(known: &mut Vec<Arc<ScopeTable>>, tables: Vec<Arc<ScopeTable>>) {
    for table in tables {
        if !known
            .iter()
            .any(|known| known.language == table.language && known.reading == table.reading)
        {
            known.push(table);
        }
    }
}

/// Parses `file`'s source and keeps its documents (its tape and the ones it derives) for this
/// source revision. `Ok(Err(failure))` where the parse ran out of time or a tape could not be
/// encoded.
pub(super) fn encode_tape(
    file: &mut FileState,
    language: GrammarDialect,
    grammar: &Arc<tape::Grammar>,
    closed: &AtomicBool,
    metrics: &mut Metrics,
) -> Result<std::result::Result<(), LocalFailure>> {
    crate::code_rule_dsl::prof::count("workspace.source_parses", 1);
    // Parser and the only native tree are scoped to this one source revision.
    // Neither can overlap with the restored document during selection.
    let interrupted = || closed.load(Ordering::Relaxed) || matcher_budget_exhausted();
    // A dialect its language parses itself (Blade's Forte), or reads with a parser standing in for tree-sitter's
    // (JSON's Bitlex parser): a file that parser leaves to tree-sitter is read below, as the dialect's others are.
    let own = tape::tree_parser(language);
    let own_image =
        match own.map(|parser| encode_own_image(file, grammar, parser, &interrupted, metrics)) {
            Some(Err(failure)) => return Ok(Err(failure)),
            Some(Ok(image)) => image,
            None => None,
        };
    let image = if let Some(image) = own_image {
        Some(image)
    } else if own.is_some() && interrupted() {
        // The own parser stops once the workspace closes or the budget is spent, and leaves the
        // file then: an interrupted encode does not read it again with tree-sitter.
        None
    } else if language == GrammarDialect::Rr {
        // A `.rerail` file: the rule engine's own parser (decision 0061).
        tape::TapeImage::parse(grammar, &file.input.source, &interrupted)
    } else {
        encode_tree_sitter_image(file, language, grammar, &interrupted, metrics)?
    };
    Ok(keep_tape(file, image))
}

/// Parses `file` with its dialect's own parser (Blade's Forte, JSON's Bitlex parser: `tape::TreeParser`) and
/// encodes its tape.
/// `Err(failure)` where the parser stopped at a limit; `None` where it left the file to tree-sitter.
fn encode_own_image(
    file: &FileState,
    grammar: &Arc<tape::Grammar>,
    parser: &dyn tape::TreeParser,
    interrupted: &impl Fn() -> bool,
    metrics: &mut Metrics,
) -> std::result::Result<Option<std::result::Result<tape::FileImage, String>>, LocalFailure> {
    // The parser's own limits bound the parse; closing the workspace or the matcher budget
    // interrupts the encoding.
    #[cfg(feature = "code-rule-profile")]
    let _native_owner = profile::NativeOwner::start();
    #[cfg(feature = "code-rule-profile")]
    let parse_timer = profile::PhaseTimer::start(profile::Phase::Parse);
    let parse_started = Instant::now();
    #[cfg(any(test, feature = "test-hooks"))]
    pause_at_test_phase("native-tree", &file.input.source);
    // The text's digest, taken as it was ingested: the tape's writer takes none of its own.
    let parsed = tape::parse_own(
        parser,
        grammar,
        &tape::Source {
            text: &file.input.source,
            sha256: Some(file.source_digest),
        },
        interrupted,
    );
    #[cfg(feature = "code-rule-profile")]
    drop(parse_timer);
    metrics.ast_parse_nanoseconds += parse_started.elapsed().as_nanos() as u64;
    match parsed {
        None => Ok(None),
        Some(Ok(image)) => Ok(Some(Ok(image))),
        // The parser stopping at a limit says nothing about the file: no tape, and no clause runs.
        Some(Err(tape::TemplateError::Parser(error))) => Err((FILE_BUDGET_EXCEEDED, error)),
        Some(Err(tape::TemplateError::Encode(error))) => Ok(Some(Err(error))),
    }
}

/// Parses `file`'s source with tree-sitter and encodes its tape. `None` where the parse was
/// interrupted.
fn encode_tree_sitter_image(
    file: &FileState,
    language: GrammarDialect,
    grammar: &Arc<tape::Grammar>,
    interrupted: &impl Fn() -> bool,
    metrics: &mut Metrics,
) -> Result<Option<std::result::Result<tape::FileImage, String>>> {
    #[cfg(feature = "code-rule-profile")]
    let _native_owner = profile::NativeOwner::start();
    let mut parser = Parser::new();
    parser
        .set_language(&language.get_ts_language())
        .map_err(|error| invalid(error.to_string()))?;
    // The family's parse input (a PHP file's view, `php_view`); the tape reads the source.
    let parsed = crate::code_rule_dsl::language::adapter::parse_input(language, &file.input.source);
    let bytes = parsed.as_bytes();
    let mut input = |offset: usize, _: Point| &bytes[offset..];
    let mut progress = |_: &tree_sitter::ParseState| {
        if interrupted() {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    #[cfg(feature = "code-rule-profile")]
    let parse_timer = profile::PhaseTimer::start(profile::Phase::Parse);
    let parse_started = Instant::now();
    let parsed = parser.parse_with_options(
        &mut input,
        None,
        Some(ParseOptions::new().progress_callback(&mut progress)),
    );
    #[cfg(feature = "code-rule-profile")]
    drop(parse_timer);
    metrics.ast_parse_nanoseconds += parse_started.elapsed().as_nanos() as u64;
    Ok(match parsed {
        None => None,
        // Damaged trees are taped too: ERROR and MISSING nodes stay on the tape,
        // so their regions are rederived from each restored document.
        Some(tree) => {
            #[cfg(any(test, feature = "test-hooks"))]
            pause_at_test_phase("native-tree", &file.input.source);
            #[cfg(feature = "code-rule-profile")]
            let _encode_timer = profile::PhaseTimer::start(profile::Phase::TapeEncode);
            let encoded =
                tape::TapeImage::encode(tree.root_node(), grammar, &file.input.source, interrupted);
            #[cfg(feature = "code-rule-profile")]
            drop(_encode_timer);
            drop(tree);
            Some(encoded)
        }
    })
}

/// Keeps `image` as `file`'s tape for this source revision. `Err(failure)` where the parse ran
/// out of time (`None`) or the tape could not be encoded.
fn keep_tape(
    file: &mut FileState,
    image: Option<std::result::Result<tape::FileImage, String>>,
) -> std::result::Result<(), LocalFailure> {
    match image {
        None => Err((FILE_BUDGET_EXCEEDED, "file parsing time budget exceeded")),
        Some(Err(_)) => Err((
            if matcher_budget_observed() {
                FILE_BUDGET_EXCEEDED
            } else {
                "adapter-error"
            },
            "file tape encoding failed",
        )),
        Some(Ok(image)) => {
            file.tape = Some((file.source_revision, image));
            Ok(())
        }
    }
}

/// How a clause's run under its allowance (`ClauseWork::run`) ended.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ran {
    /// No poll found the allowance spent.
    Finished,
    /// The clause ran out of its own allowance, or was interrupted.
    OwnAllowance,
    /// The file's clause-work ceiling, which the clauses before it had spent, stopped it first.
    Ceiling,
}

/// The work a file's clauses may still spend together (`clause_work_ceiling`). Each clause runs
/// under its own allowance (`clause_work_budget`), cut down to what the ceiling has left: a clause
/// that runs out within its own allowance fails on its own account; one the ceiling stopped fails
/// on the account of the clauses before it.
struct ClauseWork {
    left: u64,
}

impl ClauseWork {
    fn new(source_bytes: usize) -> Self {
        Self {
            left: clause_work_ceiling(source_bytes),
        }
    }

    /// Runs `run` under a clause's allowance for a haystack of `bytes`, and spends what it used.
    /// `None`, without running it, where the ceiling is spent.
    fn run<T>(&mut self, bytes: usize, run: impl FnOnce() -> T) -> Option<(T, Ran)> {
        if self.left == 0 {
            return None;
        }
        let own = clause_work_budget(bytes);
        let units = own.min(self.left);
        let (result, allowance) = with_allowance(units, run);
        self.left -= allowance.spent.min(self.left);
        let ran = if !allowance.exhausted {
            Ran::Finished
        } else if units < own && allowance.spent >= units {
            Ran::Ceiling
        } else {
            Ran::OwnAllowance
        };
        Some((result, ran))
    }
}

/// Runs the candidate AST clauses `slots` (slot, matcher) read on one restored document
/// (`matcher::run_clause`) and records their witnesses: syntax-error regions and the witness budget
/// apply to each match, roots past `maxVisitedNodes` are not matched, and a decision stops at its
/// first witness. Each clause selects its roots (`select`, by its position in `slots`: node ids,
/// `None` for every root) and runs under an allowance of its own (`work`), and fails alone where it
/// runs out. Returns which of `slots` ran: the others were cut short before they started, by the
/// workspace closing or the file's budget running out.
#[allow(clippy::too_many_arguments)]
fn evaluate_clauses(
    file: &mut FileState,
    code_rules: &[Arc<CompiledCodeRule>],
    slots: &[(usize, &GrammarMatcher)],
    doc: &tape::TapeDoc,
    (errors, file_errors): (&SyntaxErrors, &SyntaxErrors),
    metrics: &mut Metrics,
    util_work: &mut [usize],
    work: &mut ClauseWork,
    runs: &[bool],
    select: impl Fn(usize) -> Option<Arc<[u32]>>,
) -> Result<Vec<bool>> {
    use crate::code_rule_dsl::matcher::{Stopped, enumerate, node_at, run_clause, with_file_memo};
    let target = ast_grep_core::AstGrep::doc(doc.clone());
    // A guest document's nodes span its program's text; error regions are the file's (`origin`).
    let place = crate::code_rule_dsl::origin::InFile::tape(doc);
    let mut settled = vec![false; slots.len()];
    with_file_memo(&target, || -> Result<()> {
        for (position, &(slot, grammar)) in slots.iter().enumerate() {
            let id = file.candidates.ast[slot];
            #[cfg(any(test, feature = "test-hooks"))]
            if position > 0 {
                pass_deadline_at_test_phase("clause-done");
            }
            if file.failures.contains_key(&id) {
                continue;
            }
            // A clause whose required text the file lacks matches nothing, at no cost: it answers
            // whatever the file's budget and the ceiling have left.
            if !runs[position] {
                settled[position] = true;
                continue;
            }
            // Polls the file's budget, so a deadline that passed after the last clause's final
            // poll is recorded, and the evaluation is known to be cut short.
            if matcher_budget_exhausted() {
                continue;
            }
            let code_rule = &code_rules[id.0];
            let violation = &code_rule.clauses[id.1].violation;
            let decision = code_rule.clauses[id.1].decision;
            let each = violation.each.as_deref();
            let limits = &code_rule.capabilities.limits;
            // The file's placement decides whether a linter's suppression comment silences it;
            // a `rerail-ignore` naming the code rule always does.
            let honour_suppressions = code_rule.scope.honours_suppressions_at(&file.input.path);
            let ignorable = violations::names_rerail_ignore(violation, &target.root());
            names::take_unavailable();
            let Some((result, ran)) = work.run(file.input.source.len(), || {
                let roots = select(position);
                // An anchor selection of no roots leaves nothing for the clause to match.
                if roots.as_deref().is_some_and(<[u32]>::is_empty) {
                    return Ok(());
                }
                let _first = each.map(crate::code_rule_dsl::matcher::EachScope::start);
                run_clause(
                    &target,
                    grammar,
                    roots.as_deref(),
                    limits.visits_for(doc.transducer_len()),
                    &mut util_work[slot],
                    |node, first, work| {
                        metrics.ast_matcher_calls += 1;
                        // One binding of the match: false ends the clause. A directive does not
                        // spend a violation's output allowance, so the enumeration, and a regex
                        // capture's groups, go on past suppressed witnesses until the reported
                        // ones overflow it.
                        let mut visit = |env, work: &mut usize| {
                            let mut matched =
                                ast_grep_core::NodeMatch::new(node_at(&target, node), env);
                            if let Some(transform) = &grammar.transform {
                                crate::code_rule_dsl::matcher::begin_clause(grammar, *work);
                                if transform.apply(matched.get_env_mut()).is_err() {
                                    *work = crate::code_rule_dsl::matcher::end_clause().0;
                                    file.failures
                                        .insert(id, ("budget-exceeded", UtilLimit::Work.message()));
                                    return Ok(false);
                                }
                                *work = crate::code_rule_dsl::matcher::end_clause().0;
                            }
                            let errors = if grammar.crosses { file_errors } else { errors };
                            if grammar.invalid_syntax != Some(true)
                                && errors.meets(&place.place(matched.get_node()))
                            {
                                return Ok(true);
                            }
                            let matched_node = matched.get_node();
                            let keep = |witness: &mut Witness| {
                                if honour_suppressions
                                    && violations::suppresses(
                                        Some(violation),
                                        matched_node,
                                        witness,
                                    )
                                {
                                    return false;
                                }
                                if ignorable
                                    && violations::rerail_ignores(
                                        Some(violation),
                                        matched_node,
                                        witness,
                                    )
                                {
                                    if !violation.ignore_marks {
                                        return false;
                                    }
                                    witness.ignored = true;
                                }
                                true
                            };
                            let found = if each.is_some() {
                                let reported = file.witnesses.get(&id).map_or(0, Vec::len);
                                witnesses_from_match(
                                    &file.input,
                                    &matched,
                                    grammar.language,
                                    violation,
                                    (limits.max_witnesses + 1).saturating_sub(reported),
                                    matcher_budget_exhausted,
                                    keep,
                                )
                            } else {
                                witness_from_match(
                                    &file.input,
                                    &matched,
                                    grammar.language,
                                    Some(violation),
                                )
                                .map(|mut witness| {
                                    if keep(&mut witness) {
                                        vec![witness]
                                    } else {
                                        Vec::new()
                                    }
                                })
                            };
                            let found = match found {
                                Ok(found) => found,
                                Err(WitnessError::TransformLimit) => {
                                    file.failures
                                        .insert(id, ("budget-exceeded", UtilLimit::Work.message()));
                                    return Ok(false);
                                }
                            };
                            for witness in found {
                                let witnesses =
                                    file.witnesses.get_mut(&id).expect("eligible check");
                                if witnesses.len() >= limits.max_witnesses {
                                    // An output cap, not a work limit.
                                    file.failures.insert(
                                        id,
                                        (WITNESS_LIMIT, "file witness budget exceeded"),
                                    );
                                    return Ok(false);
                                }
                                witnesses.push(witness);
                                metrics.witnesses += 1;
                                // A decision is answered by its first witness.
                                if decision {
                                    return Ok(false);
                                }
                            }
                            Ok(true)
                        };
                        match each {
                            Some(name) => {
                                enumerate(&target, grammar, node, first, work, name, visit)
                            }
                            None => visit(first, work),
                        }
                    },
                )
                .and_then(|result| result)
            }) else {
                // The clauses before it spent the file's clause-work ceiling.
                settled[position] = true;
                file.failures
                    .insert(id, (FILE_BUDGET_EXCEEDED, FILE_CLAUSE_WORK_EXCEEDED));
                file.unstored.insert(id);
                continue;
            };
            settled[position] = true;
            match (result, ran) {
                (_, Ran::Ceiling) => {
                    file.failures
                        .insert(id, (FILE_BUDGET_EXCEEDED, FILE_CLAUSE_WORK_EXCEEDED));
                    file.unstored.insert(id);
                }
                (Ok(()), Ran::Finished) => {}
                (Err(Stopped::Limit(limit)), _) => {
                    file.failures
                        .insert(id, ("budget-exceeded", limit.message()));
                }
                // The clause's allowance ran out (or the workspace closed) before it finished.
                (Ok(()) | Err(Stopped::Deadline), _) => {
                    file.failures
                        .entry(id)
                        .or_insert(("budget-exceeded", CLAUSE_WORK_BUDGET_EXCEEDED));
                }
            }
            // A `\N{...}` escape the malformed names table could not answer read as unknown: the
            // clause has no verdict of its own, and the engine's build is at fault, not the file.
            if names::take_unavailable() {
                file.failures
                    .insert(id, ("adapter-error", names::TABLE_UNAVAILABLE));
                file.unstored.insert(id);
            }
        }
        Ok(())
    })?;
    Ok(settled)
}
