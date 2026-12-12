use super::documents::{DocumentScopes, Side};
use super::order::AllOrderConflict;
use crate::code_rule_dsl::json::{invalid, object, reject_unknown};
use crate::code_rule_dsl::matcher::{
    CallArgs, CaptureAnalysis, MAX_UTIL_INSTANCES, Transform, UtilTable,
};
use crate::code_rule_dsl::scope::options::{LanguageOptions, PythonOptions};
use napi::Result;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Weak};

/// A `utils` or `constraints` object: names to ast rules, in name order.
pub fn rule_map<'a>(value: Option<&'a Value>, path: &str) -> Result<BTreeMap<String, &'a Value>> {
    let Some(value) = value else {
        return Ok(BTreeMap::new());
    };
    let map = object(value, path)?;
    let mut rules = BTreeMap::new();
    for (name, rule) in map {
        if name.is_empty() {
            return Err(invalid(format!("{path}: names must not be empty")));
        }
        rules.insert(name.clone(), rule);
    }
    Ok(rules)
}

/// A utility as written: its rule, its parameters and the path its errors name (a query's `utils`,
/// or a `define` clause's for a utility the document shares). A utility with parameters runs in a
/// frame of its own (`UtilCall`).
#[derive(Clone)]
pub struct UtilDef<'a> {
    pub(super) rule: &'a Value,
    pub(super) params: Vec<String>,
    /// The utility's path; its rule's is `rule_path`.
    pub(super) path: String,
    pub(super) rule_path: String,
}

/// The utilities a rule may name, by id, with their parameters.
pub type UtilIds<'a> = BTreeMap<&'a str, &'a [String]>;

/// Distinct parameterized calls: each utility and the mapping of its parameters.
pub(crate) type Instances = RefCell<BTreeSet<(usize, CallArgs)>>;

/// Whether a name is a metavariable's (without `$`), as a pattern spells it.
pub fn is_metavariable_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// A `utils` object as utility definitions, ids checked. A utility is a rule, or `{ params, rule }`:
/// capture names its callers bind to their own (`{ "matches": { "id": { "P": "$C" } } }`).
pub fn util_map<'a>(value: Option<&'a Value>, path: &str) -> Result<BTreeMap<String, UtilDef<'a>>> {
    let mut utils = BTreeMap::new();
    for (id, rule) in rule_map(value, path)? {
        if id.contains(['(', ')', ',', '=']) {
            return Err(invalid(format!("{path}: invalid utility rule id `{id}`")));
        }
        let util_path = format!("{path}/{id}");
        let (rule, params, rule_path) = match rule.as_object() {
            Some(fields) if fields.contains_key("params") => {
                reject_unknown(fields, &["params", "rule"], &util_path)?;
                let params_path = format!("{util_path}/params");
                let names = fields
                    .get("params")
                    .and_then(Value::as_array)
                    .filter(|names| !names.is_empty())
                    .ok_or_else(|| {
                        invalid(format!(
                            "{params_path} must be a non-empty array of capture names"
                        ))
                    })?;
                let mut params = Vec::with_capacity(names.len());
                for (index, name) in names.iter().enumerate() {
                    let name = name
                        .as_str()
                        .filter(|name| is_metavariable_name(name))
                        .ok_or_else(|| {
                            invalid(format!(
                                "{params_path}/{index} must be a capture name without `$` (A-Z, 0-9, _)"
                            ))
                        })?;
                    if params.iter().any(|param| param == name) {
                        return Err(invalid(format!(
                            "{params_path}/{index}: `{name}` is listed twice"
                        )));
                    }
                    params.push(name.to_owned());
                }
                let rule = fields
                    .get("rule")
                    .ok_or_else(|| invalid(format!("{util_path}/rule is required")))?;
                (rule, params, format!("{util_path}/rule"))
            }
            _ => (rule, Vec::new(), util_path.clone()),
        };
        utils.insert(
            id,
            UtilDef {
                rule,
                params,
                path: util_path,
                rule_path,
            },
        );
    }
    Ok(utils)
}

/// The utility a `matches` value names: an id, or a parameterized call's one key.
pub(super) fn call_target(matches: &Value) -> Option<&str> {
    match matches {
        Value::String(id) => Some(id),
        Value::Object(call) if call.len() == 1 => call.keys().next().map(String::as_str),
        _ => None,
    }
}

/// The ids a rule names with `matches`, anywhere in it.
fn called_ids<'a>(value: &'a Value, ids: &mut Vec<&'a str>) {
    match value {
        Value::Object(object) => {
            for (key, child) in object {
                if key == "matches"
                    && let Some(id) = call_target(child)
                {
                    ids.push(id);
                }
                called_ids(child, ids);
            }
        }
        Value::Array(items) => {
            for item in items {
                called_ids(item, ids);
            }
        }
        _ => {}
    }
}

/// The shared utilities `roots` reach through `matches`, directly or through each other.
pub fn reachable<'a>(
    roots: impl IntoIterator<Item = &'a Value>,
    shared: &BTreeMap<String, UtilDef<'a>>,
) -> BTreeSet<String> {
    let mut pending = Vec::new();
    for root in roots {
        called_ids(root, &mut pending);
    }
    let mut reached = BTreeSet::new();
    while let Some(id) = pending.pop() {
        if let Some(util) = shared.get(id)
            && reached.insert(id.to_owned())
        {
            called_ids(util.rule, &mut pending);
        }
    }
    reached
}

/// ast-grep-config's cycle check: utilities may recurse only through a relation, which always moves
/// to another node. A reference reached through `all`/`any`/`not`/`matches` alone would evaluate the
/// same utility on the same node forever, so it is rejected, as upstream does.
pub fn reject_util_cycles(utils: &BTreeMap<String, UtilDef>) -> Result<()> {
    fn same_node_refs<'a>(rule: &'a Value, refs: &mut Vec<&'a str>) {
        if let Some(id) = rule.get("matches").and_then(call_target) {
            refs.push(id);
        }
        for key in ["all", "any"] {
            for item in rule
                .get(key)
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                same_node_refs(item, refs);
            }
        }
        if let Some(not) = rule.get("not") {
            same_node_refs(not, refs);
        }
    }
    fn visit<'a>(
        id: &'a str,
        utils: &'a BTreeMap<String, UtilDef>,
        done: &mut BTreeMap<&'a str, bool>,
    ) -> Result<()> {
        match done.get(id) {
            Some(true) => return Ok(()),
            Some(false) => {
                let path = utils.get(id).map_or(id, |util| util.path.as_str());
                return Err(invalid(format!(
                    "{path}: utility rule `{id}` has a cyclic dependency in its `matches` sub-rule"
                )));
            }
            None => {}
        }
        let Some((id, util)) = utils.get_key_value(id) else {
            return Ok(());
        };
        done.insert(id, false);
        let mut refs = Vec::new();
        same_node_refs(util.rule, &mut refs);
        for next in refs {
            visit(next, utils, done)?;
        }
        done.insert(id, true);
        Ok(())
    }
    let mut done = BTreeMap::new();
    for id in utils.keys() {
        visit(id, utils, &mut done)?;
    }
    Ok(())
}

impl<'a> UtilScope<'a> {
    /// Records a parameterized call of utility `index`: a query makes at most
    /// `MAX_UTIL_INSTANCES` distinct ones (a utility and a mapping) per grammar.
    pub(super) fn instance(
        &self,
        index: usize,
        args: &[(String, String)],
        path: &str,
    ) -> Result<()> {
        let within = match self.instances {
            Some(instances) => {
                let mut instances = instances.borrow_mut();
                instances.insert((index, args.to_vec()));
                instances.len() <= MAX_UTIL_INSTANCES
            }
            None => self
                .table
                .upgrade()
                .is_none_or(|table| table.record_instance(index, args)),
        };
        if within {
            Ok(())
        } else {
            Err(invalid(format!(
                "{path}: more than {MAX_UTIL_INSTANCES} distinct parameterized utility calls in one query"
            )))
        }
    }

    /// The scope a rule over the other document of the query's file compiles in (`embedded`,
    /// `host`): that document's utility table, on its side.
    pub(super) fn on(&self, table: Weak<UtilTable>, side: Side) -> UtilScope<'a> {
        UtilScope {
            table,
            ids: self.ids,
            options: self.options.clone(),
            python: self.python.clone(),
            transform: self.transform.clone(),
            conflicts: self.conflicts,
            captures: RefCell::default(),
            calls: self.calls,
            documents: self.documents,
            instances: None,
            side,
            patterns: self.patterns,
        }
    }
}

/// The utilities a rule's `matches` may name while compiling it for one grammar.
pub struct UtilScope<'a> {
    pub table: Weak<UtilTable>,
    pub ids: &'a UtilIds<'a>,
    /// The query's `languageOptions`, which its `resolves` terms read.
    pub options: Option<Arc<LanguageOptions>>,
    /// A Python query's `languageOptions`.
    pub python: Option<Arc<PythonOptions>>,
    /// The query's `transform`, whose variables comparisons may read.
    pub transform: Option<Arc<Transform>>,
    /// Where the query collects `all` items that read what a later item binds, to settle once it
    /// knows what else binds each name (`compare::settle_all_order`); `None` refuses them at once.
    pub conflicts: Option<&'a RefCell<BTreeSet<AllOrderConflict>>>,
    /// What the rule's terms bind and read, each utility summarized once per compilation of the
    /// table, for capture ordering and `all` order checks.
    pub captures: RefCell<CaptureAnalysis>,
    /// Where the query collects its `calls` terms; `None` where `calls` is not supported.
    pub calls: Option<&'a crate::code_rule_dsl::calls::CallsCollector>,
    /// The documents of the file a query of an embedding language reads (`embed`), with the
    /// tables its `embedded` and `host` rules compile with; `None` for another language's.
    pub documents: Option<&'a DocumentScopes>,
    /// Where the query records its parameterized calls when its table is not its own (a
    /// document's shared table, which every query reaching it records in); `None` records them in
    /// the table.
    pub instances: Option<&'a Instances>,
    /// The document the rule being compiled reads.
    pub side: Side,
    /// The patterns the query's compilation has compiled (`language::Patterns`); `None` compiles each where asked.
    pub patterns: Option<&'a crate::code_rule_dsl::language::Patterns>,
}

impl UtilScope<'_> {
    /// A rule's pattern for `language`, compiled once for the query where it has a table of them.
    pub fn pattern(
        &self,
        source: crate::code_rule_dsl::language::PatternSource<'_>,
        language: crate::code_rule_dsl::language::GrammarDialect,
    ) -> std::result::Result<ast_grep_core::matcher::Pattern, ast_grep_core::matcher::PatternError>
    {
        match self.patterns {
            Some(patterns) => patterns.get(source, language),
            None => crate::code_rule_dsl::language::rule_pattern(source, language),
        }
    }
}

// tests: a test the engine hosts (it reads above this crate; tools/cratify/test-hosts.tsv)
