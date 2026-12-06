//! The host's paths and registry feed the same language rules as the Git inventory.

use super::{Error, Result, ThreadStore, front, output::{Outputs, Value}, run_fact_image};
use crate::content_store::analysis_scope::AnalysisOwner;
use crate::git_workspace::snapshot::{self, SourceLanguages};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

// The inputs' names are the planner's (`plan::phased`), which typing reads.
use crate::code_rule_dsl::logic::plan::phased::source_languages::{NAME, PATH, REGISTRY, SUFFIX};
pub(super) use crate::code_rule_dsl::logic::plan::phased::source_languages::is_input;

pub(super) const REGISTRY_LEAF: &str = REGISTRY;

pub(super) fn current_version(root: &Path) -> String {
    snapshot::source_languages(root).map_or_else(String::new, |languages| registry_version(&languages))
}

fn registry_version(languages: &SourceLanguages) -> String {
    use sha2::Digest;
    crate::content_store::observe::hex(
        &sha2::Sha256::digest(serde_json::to_vec(languages).expect("language registry")).into(),
    )
}

pub fn inputs(
    program: &(impl crate::code_rule_dsl::logic::program_image::fields::ProgramFields + ?Sized),
    root: &Path,
    options: &serde_json::Value,
    consulted: &mut Vec<(String, String, String)>,
) -> BTreeMap<String, Vec<Vec<front::Value>>> {
    use front::Value::Str;
    let mut rows: BTreeMap<String, Vec<Vec<front::Value>>> = program.input_names().into_iter()
        .filter(|name| is_input(name)).map(|name| (name, Vec::new())).collect();
    if let Some(paths) = rows.get_mut(PATH)
        && let Some(input) = options.get("workspaceLanguagePaths").and_then(|paths| paths.as_array())
    {
        paths.extend(input.iter().filter_map(|path| path.as_str()).map(|path| vec![Str(path.into())]));
    }
    if let Some(registry) = rows.get_mut(REGISTRY) {
        let from_options = options.get("workspaceLanguageRegistry")
            .and_then(|value| serde_json::from_value::<SourceLanguages>(value.clone()).ok());
        let from_snapshot = from_options.is_none().then(|| snapshot::source_languages(root)).flatten();
        if from_options.is_none() && snapshot::contains(root) {
            let digest = from_snapshot.as_ref().map_or_else(String::new, registry_version);
            consulted.push((REGISTRY.to_owned(), String::new(), digest));
        }
        if let Some(languages) = from_options.or(from_snapshot) {
            let version = registry_version(&languages);
            registry.push(vec![Str(version.as_str().into())]);
            for (relation, labels) in [(SUFFIX, languages.suffixes), (NAME, languages.names)] {
                if let Some(entries) = rows.get_mut(relation) {
                    entries.extend(labels.into_iter().map(|(selector, language)| {
                        vec![Str(version.as_str().into()), Str(selector.into()), Str(language.into())]
                    }));
                }
            }
        }
    }
    rows
}

pub fn classify(
    root: &Path,
    store: &Path,
    owner: Option<AnalysisOwner>,
    paths: &[String],
    registry: &SourceLanguages,
) -> Result<HashMap<String, String>> {
    if paths.is_empty() {
        return Ok(HashMap::new());
    }
    let _store = ThreadStore::select(store, owner.map(|owner| (root.to_owned(), owner)));
    let program = concat!(
        include_str!("../../../../../../../../docs/rule-syntax/lib/core.rerail"), "\n",
        include_str!("../../../../../../../../docs/rule-syntax/lib/source-language.rerail"), "\n",
        include_str!("../../../../../../../src/code_rule_dsl/typing/programs/workspace-source-languages.rerail"),
    );
    let basename = |path: &str| path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    let names: std::collections::BTreeSet<_> = paths.iter().map(|path| basename(path)).collect();
    let options = serde_json::json!({
        "reuse": false,
        "inputFiles": [],
        "workspaceLanguagePaths": names,
        "workspaceLanguageRegistry": registry,
    });
    let image = run_fact_image(program, root, &options)?;
    let outputs = Outputs::of(&image).map_err(Error::Plan)?;
    let labels = outputs.rows("source_language").iter().map(|row| {
        let (Value::Text(path), Value::Text(language)) = (row.get(0), row.get(1)) else {
            return Err(Error::Plan("invalid source language fact".into()));
        };
        Ok((path.to_owned(), language.to_owned()))
    }).collect::<Result<HashMap<_, _>>>()?;
    Ok(paths.iter().filter_map(|path| Some((path.clone(), labels.get(&basename(path))?.clone()))).collect())
}
