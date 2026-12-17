//! `runRr`: the request's policies run over its corpus root by `tools::run_policies`, as `rerail-engine run-policies`
//! runs them, and their findings with their spans and fixes (`findings`). A policy whose run fails is reported as a
//! failure of its own: `run_policies` goes on past it, its run holding its error, or a failing batch retries without it.
//!
//! A run's options are its policies' option values (`facts::repository::options`, the `option` facts), beside the
//! run's own settings (`RUN_SETTINGS`). The request gives each policy its values (decision 0720): the policies given
//! the same values run together, in a run of their own. The request's tool calls (`toolCalls`, decision 0721) are
//! given to every group's run: a `.scope tool_calls` policy reads them, and its findings are at a call.

use super::findings;
use crate::code_rule_dsl::logic::plan::corpus::guests::Recording;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use crate::code_rule_dsl::workspace::secret_names::SecretNamePatterns;

/// The run's own settings in the options a run is given (`corpus`, `tools`): no policy option takes one's name
/// (`describe::options`).
pub(super) const RUN_SETTINGS: [&str; 11] = ["inputFiles", "sourcePaths", "dialect", "toolCalls", "reuse", "memo", "env", "factorize", "phase_dir", "phase_no_loads", "secretNames"];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Request {
    root: PathBuf,
    policies: Vec<PathBuf>,
    /// An empty directory the run writes its outputs in.
    out: PathBuf,
    /// Root-relative paths: the run reads these files alone (`run_policies`' `inputFiles`).
    #[serde(default)]
    input_files: Option<Vec<String>>,
    /// Root-relative files and folders: the run reads the files of the corpus's own listing under one of them alone
    /// (the `sourcePaths` setting, as `rerail scan` gives its `.rerail/rules/` runs). Unlike `inputFiles`, a file the
    /// listing leaves out (an ignored folder's, a deleted one) stays out, so a file-local policy's findings in these
    /// files are those of a run over the whole corpus.
    #[serde(default)]
    source_paths: Option<Vec<String>>,
    /// The tool calls the run is given (`[{"id", "tool", "input"}]`, the `toolCalls` setting: `corpus::added`).
    #[serde(default)]
    tool_calls: Option<Value>,
    /// The names the host judges secret-like (`SENSITIVE_FILE_NAMES` and `SENSITIVE_FOLDER_NAMES`): a file so named, or
    /// that links to one, is read by no policy of the run (`corpus::withheld`), so no finding carries its text.
    #[serde(default)]
    secret_names: Option<SecretNamePatterns>,
    /// Option values by policy (its path, as in `policies`); a policy not named takes its declared defaults.
    #[serde(default)]
    options: BTreeMap<PathBuf, Map<String, Value>>,
}

/// The policies' run's outcome as JSON: `{findings, failures, files}`. An error where the request does not read or a
/// failure is no one policy's.
pub fn run(request: &str) -> Result<String, String> {
    // The runner's child process ends with its run, as a command of the CLI does (decision 0272): its run's end serves
    // the join searches it leaves waiting.
    crate::code_rule_dsl::logic::plan::joins::drain_at_end(true);
    let request = read(request)?;
    let ran = ran(&request)?;
    serde_json::to_string(&json!({"findings": ran.findings, "failures": ran.failures, "sourceGaps": crate::tools::source_gaps_json(&ran.source_gaps), "files": ran.files})).map_err(|e| e.to_string())
}

/// [`run`] in a process that runs again after it (an `RrSession`'s, decision 0727): its run's end leaves the join
/// searches waiting to the process's idle job, as a long-lived caller does (decision 0272). Its outcome also lists
/// `paths`, the files the run read as its start found them: when `inputFiles` is supplied, those non-secret paths alone
/// without walking the checkout; else the corpus's listing (`corpus::corpus_files`).
pub fn run_kept(request: &str) -> Result<String, String> {
    let request = read(request)?;
    // One observer batch for the listing and the run together: `corpus_files` clears stale per-run Git state and
    // watches roots under the same epoch that `ran` reads, so `paths` and the run see the exact same tree.
    let _observed = crate::code_rule_dsl::logic::plan::corpus::ObservedBatch::begin();
    let secret = request.secret_names.as_ref().map(SecretNamePatterns::compiled).transpose().map_err(|e| e.reason)?;
    let at = secret.as_ref().map(|names| names.at(&request.root));
    let paths: Vec<String> = match &request.input_files {
        Some(files) => files.iter().filter(|path| at.as_ref().is_none_or(|at| !at.withholds(path))).cloned().collect(),
        None => {
            let listed = crate::code_rule_dsl::logic::plan::corpus::corpus_files(&request.root).map_err(|e| e.to_string())?;
            listed.by_label.values().flatten().chain(&listed.text).filter(|path| at.as_ref().is_none_or(|at| !at.withholds(path))).cloned().collect()
        }
    };
    let ran = ran(&request)?;
    serde_json::to_string(&json!({"findings": ran.findings, "failures": ran.failures, "sourceGaps": crate::tools::source_gaps_json(&ran.source_gaps), "files": ran.files, "paths": paths})).map_err(|e| e.to_string())
}

/// The request `request` holds.
fn read(request: &str) -> Result<Request, String> {
    serde_json::from_str(request).map_err(|e| format!("a .rerail run request: {e}"))
}

/// The request's runs (`run_groups`), with the stages every run of the runner shares around them.
fn ran(request: &Request) -> Result<Outcome, String> {
    // The spans the run's suppressions stage reads are the findings' too: a file is parsed once for both.
    let _shared = super::spans::Shared::enter();
    // The request is one check of its session, however many option groups it runs (decision 0729 §4).
    let _check = crate::code_rule_dsl::logic::plan::corpus::session::check();
    // The guests the runs make are recorded, so a finding at a guest's node is placed in its file (decision 0725).
    let made = Recording::start();
    let ran = run_groups(request, &made);
    // The cost samples the run made are written, as the CLI's commands write theirs (decision 0100 §14).
    crate::code_rule_dsl::logic::costs::flush();
    ran
}

/// What the request's runs gave together: every finding, every policy that failed, every per-file source gap, and the most files a run read.
#[derive(Default)]
struct Outcome {
    findings: Vec<Value>,
    failures: Vec<Value>,
    source_gaps: BTreeMap<String, (String, String)>,
    files: u64,
}

/// The request's policies grouped by their option values, in the order of `policies`: one run a group, each into its
/// own `out/<k>`. A policy given a value it cannot take does not run (`refused`).
fn run_groups(request: &Request, made: &Recording) -> Result<Outcome, String> {
    let refusals: Vec<(&PathBuf, Value)> = request.policies.iter().filter_map(|policy| refused(request, policy).map(|failure| (policy, failure))).collect();
    let mut outcome = Outcome { failures: refusals.iter().map(|(_, failure)| failure.clone()).collect(), ..Outcome::default() };
    let running = request.policies.iter().filter(|policy| !refusals.iter().any(|(other, _)| other == policy));
    for (k, (options, policies)) in groups(request, running).into_iter().enumerate() {
        let ran = run_each(&policies, &request.root, &request.out.join(k.to_string()), &run_options(request, options))?;
        outcome.findings.extend(findings::of(&request.root, &ran.out, &ran.report, made)?);
        outcome.failures.extend(ran.failures);
        crate::tools::merge_source_gaps(&mut outcome.source_gaps, crate::tools::read_source_gaps(&ran.report["sourceGaps"]));
        let files = ran.report["runs"].as_array().into_iter().flatten().filter_map(|run| run["files"].as_u64()).max();
        outcome.files = outcome.files.max(files.unwrap_or(0));
    }
    Ok(outcome)
}

/// `policies`, each group those given the same option values (none: no option is set), in their order. Policies run
/// together read one set of `option` facts, so only those given the same values share a run.
fn groups<'a>(request: &Request, policies: impl Iterator<Item = &'a PathBuf>) -> Vec<(Map<String, Value>, Vec<PathBuf>)> {
    let mut groups: Vec<(Map<String, Value>, Vec<PathBuf>)> = Vec::new();
    for policy in policies {
        let values = request.options.get(policy).cloned().unwrap_or_default();
        match groups.iter_mut().find(|(other, _)| *other == values) {
            Some((_, members)) => members.push(policy.clone()),
            None => groups.push((values, vec![policy.clone()])),
        }
    }
    groups
}

/// The failure of a policy the request gives a value it cannot take, which does not run: one under the name of a
/// run's own setting (`RUN_SETTINGS`), which would change the run itself, or one for an option the policy reads as a
/// regex's pattern that is no regex, which would make its test match nothing. `None` for any other policy.
fn refused(request: &Request, policy: &Path) -> Option<Value> {
    let values = request.options.get(policy)?;
    let why = run_setting_given(values).or_else(|| unreadable_pattern(policy, values))?;
    Some(json!({"policy": policy, "message": format!("{}: {why}", policy.display())}))
}

/// Why `values` cannot be given: one is under a run setting's name.
fn run_setting_given(values: &Map<String, Value>) -> Option<String> {
    let name = values.keys().find(|name| RUN_SETTINGS.contains(&name.as_str()))?;
    Some(format!("it is given a value for {name}, a run's own setting, which no option takes"))
}

/// Why `values` cannot be given to `policy`: one for an option it reads as a regex's pattern
/// (`describe::pattern_options`), or an item of one, is text the engine's regexes do not read.
fn unreadable_pattern(policy: &Path, values: &Map<String, Value>) -> Option<String> {
    super::describe::pattern_options(policy).into_iter().find_map(|name| {
        let texts: Vec<&str> = match values.get(&name)? {
            Value::Array(items) => items.iter().filter_map(Value::as_str).collect(),
            value => value.as_str().into_iter().collect(),
        };
        let (text, error) = texts.into_iter().find_map(|text| regex::Regex::new(text).err().map(|error| (text, error)))?;
        let reason = error.to_string().lines().last().unwrap_or_default().trim_start_matches("error: ").to_owned();
        Some(format!("its option {name} is given {text:?}, which is no regex the engine reads ({reason})"))
    })
}

/// The options of a run of one group: the group's option values, and the request's files to read and tool calls.
fn run_options(request: &Request, mut options: Map<String, Value>) -> Value {
    if let Some(files) = &request.input_files {
        options.insert("inputFiles".to_owned(), json!(files));
    }
    if let Some(paths) = &request.source_paths {
        options.insert("sourcePaths".to_owned(), json!(paths));
    }
    if let Some(calls) = &request.tool_calls {
        options.insert("toolCalls".to_owned(), calls.clone());
    }
    if let Some(names) = &request.secret_names {
        options.insert("secretNames".to_owned(), json!({"files": names.files, "folders": names.folders}));
    }
    if options.is_empty() { Value::Null } else { Value::Object(options) }
}

/// A run of the policies: its report, where its outputs are, and the policies that failed in it.
struct Ran {
    report: Value,
    out: PathBuf,
    failures: Vec<Value>,
}

/// `policies` run over `root` with `options`; where a run fails with one policy's error, that policy is a failure and
/// the others run again without it, each attempt into its own directory under `out`. Per-policy errors reported inside
/// `report["runs"]` are collected as failures too.
fn run_each(policies: &[PathBuf], root: &Path, out: &Path, options: &Value) -> Result<Ran, String> {
    let mut left = policies.to_vec();
    let mut failures = Vec::new();
    // Each failed attempt takes one policy out: at most one attempt more than there are policies.
    for attempt in 0..=policies.len() {
        let out = out.join(attempt.to_string());
        let error = match run_policies(&left, root, &out, options) {
            Ok(report) => {
                failures.extend(
                    report["runs"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|run| Some(json!({"policy": run["path"].as_str()?, "message": run["error"].as_str()?}))),
                );
                return Ok(Ran { report, out, failures });
            }
            Err(error) => error,
        };
        let k = failed_policy(&left, &error).ok_or(error.clone())?;
        failures.push(json!({"policy": left.remove(k), "message": error}));
    }
    Err("a .rerail run failed with no policy left to run".to_owned())
}

/// `tools::run_policies`, or no run where no policy is left.
fn run_policies(policies: &[PathBuf], root: &Path, out: &Path, options: &Value) -> Result<Value, String> {
    if policies.is_empty() {
        return Ok(json!({"diagnostics": [], "runs": []}));
    }
    crate::tools::run_policies(policies, root, out, options)
}

/// Which of `policies` the run's `error` is: the one it starts with (`run_policies` names the policy it ran alone).
fn failed_policy(policies: &[PathBuf], error: &str) -> Option<usize> {
    policies.iter().position(|policy| error.starts_with(&format!("{}: ", Path::new(policy).display())))
}
