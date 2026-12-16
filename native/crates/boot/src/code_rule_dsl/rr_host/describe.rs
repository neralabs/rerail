//! `describeRr`: what a `.rerail` rule file states, as the engine reads it (its settings, its findings' codes, its
//! tests and the files it read), once it reads and checks as a run would (`tools::check_rr`). A description is kept as
//! an image (`rr::images::Descriptions`): a process that describes an unchanged file again reads it there.

use crate::code_rule_dsl::logic::front::OPTION_GLOB;
use crate::code_rule_dsl::logic::front::ast::Value as FactValue;
use crate::code_rule_dsl::logic::json_rules::is_policy_path;
use crate::code_rule_dsl::logic::plan::corpus::phase0;
use crate::code_rule_dsl::logic::program_image::fields::ProgramFields;
use crate::code_rule_dsl::logic::program_image::{AtomRef, CmpOp, Lit, RuleRef, Slot, TermRef, Version};
use crate::code_rule_dsl::logic::rr;
use crate::code_rule_dsl::logic::rr::from_tape::S;
use crate::code_rule_dsl::logic::rr::images::Descriptions;
use crate::code_rule_dsl::logic::rr::lower::TOOL_CALLS;
use rerail_rr_syntax::syntax::{Tok, tokens};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// One row per path, in order: the file described, or why it is not. The files are described as jobs on the one pool,
/// as many at once as it has threads (a pack's 538 files took 15 s one after another, 5 s on 4 threads).
///
/// Every image the call keeps (phase 0's graphs, the modules' images, the descriptions) joins one run's waves
/// (decision 0724 §6): outside a run each was a transaction of its own, and a cold Python pack's 1,077 small commits
/// grew the image store's WAL to 25 MB, which its last handle checkpointed twice (after the graphs, and at the end):
/// 6.3 s of a 13.9 s describe on 2 cores, waited for on the calling thread.
pub fn describe(paths: &[PathBuf]) -> Vec<Value> {
    let waves = crate::content_store::write_back::run_waves();
    let graphs = graphs(paths);
    let images = Descriptions::open();
    let rows: Vec<std::sync::OnceLock<Value>> = paths.iter().map(|_| std::sync::OnceLock::new()).collect();
    crate::threads::scope(|jobs| {
        for ((path, graph), slot) in paths.iter().zip(&graphs).zip(&rows) {
            let images = &images;
            // A job a wait inside phase 0 runs on its thread would be read as phase 0's own file (`rr::read_file`
            // reads with the builtin reader there): it is left, and described below, after the others.
            jobs.spawn("a rule file's description", move |_| {
                if !phase0::active() {
                    let _ = slot.set(row(images, path, graph.clone()));
                }
            });
        }
    });
    let described = rows.into_iter().zip(paths).zip(graphs).map(|((slot, path), graph)| slot.into_inner().unwrap_or_else(|| row(&images, path, graph))).collect();
    // The last wave sealed, then the store's last handle let go: its writer takes the wave, and the checkpoint follows.
    drop(waves);
    drop(images);
    described
}

/// The file `path` names as phase 0 seeds a program file (`rr::read_file`): canonical, and none for a JSON policy (read
/// as its translation, without phase 0) or a file that is not there.
fn seed(path: &Path) -> Option<phase0::Seed> {
    if is_policy_path(path) {
        return None;
    }
    dunce::canonicalize(path).ok().map(phase0::Seed::File)
}

/// Phase 0's include graph of each file of `paths` (none for a file `seed` takes none of), derived by one run of
/// `bootstrap.rerail` for all of them, as a pack's run derives its programs' (`settings::program_texts`), and kept:
/// each file's read (`rr::read_file`) finds its graph there. One run each took 0.4 s a file, and the Python pack's 538
/// files 4 minutes. Where the run for all fails, each file's graph is derived alone, as its read would.
fn graphs(paths: &[PathBuf]) -> Vec<Option<Arc<phase0::Graph>>> {
    let seeds: Vec<Option<phase0::Seed>> = paths.iter().map(|path| seed(path)).collect();
    let wanted: Vec<phase0::Seed> = seeds.iter().flatten().cloned().collect();
    if phase0::active() || wanted.is_empty() {
        return vec![None; paths.len()];
    }
    let mut derived = match phase0::graphs(&wanted) {
        Ok(graphs) => graphs.into_iter().map(Some).collect::<Vec<_>>().into_iter(),
        Err(_) => wanted.iter().map(|seed| phase0::graph(seed).ok()).collect::<Vec<_>>().into_iter(),
    };
    seeds.iter().map(|seed| seed.as_ref().and_then(|_| derived.next().flatten())).collect()
}

/// The description kept for the file at `path`, as `describe` would read it, once its write is done: for the tests of
/// decision 0724.
#[cfg(any(test, feature = "test-hooks"))]
pub fn kept(path: &Path) -> Option<Value> {
    let graph = graphs(&[path.to_path_buf()]).pop().flatten()?;
    let kept = Descriptions::open();
    let key = kept.key(path, &graph);
    kept.settle(key);
    serde_json::from_slice(&kept.read(key)?).ok()
}

/// `path`'s row: the description `kept` holds under its key, else the file described, and kept where it describes
/// (`ok`) and its graph held throughout. A file with no graph (`seed`) is described, and not kept.
fn row(kept: &Descriptions, path: &Path, graph: Option<Arc<phase0::Graph>>) -> Value {
    let key = graph.as_deref().map(|graph| kept.key(path, graph));
    if let Some(row) = key.and_then(|key| serde_json::from_slice(&kept.read(key)?).ok()) {
        return row;
    }
    let row = described(path).unwrap_or_else(|error| json!({"path": path, "ok": false, "error": error}));
    if let (Some(key), Some(graph)) = (key, graph)
        && row["ok"] == true
        && held(path, &graph)
        && let Ok(bytes) = serde_json::to_vec(&row)
    {
        kept.keep(key, bytes);
    }
    row
}

/// Whether `graph` is still the graph of the file at `path` (phase 0 keeps it while every file it names is as it was):
/// the file's read, after the key was made of it, read what the key names.
fn held(path: &Path, graph: &Arc<phase0::Graph>) -> bool {
    seed(path).and_then(|seed| phase0::graph(&seed).ok()).is_some_and(|now| Arc::ptr_eq(&now, graph))
}

fn described(path: &Path) -> Result<Value, String> {
    let (program, files) = checked(path)?;
    let settings = ProgramFields::settings(&*program);
    let header = Header::of(&settings).map_err(|e| format!("{}: {e}", path.display()))?;
    let options = Options::of(&program, &settings).map_err(|e| format!("{}: {e}", path.display()))?;
    let takes = option_takes(&program).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(json!({
        "path": path, "ok": true, "id": header.id, "revision": header.revision, "description": header.description,
        "mode": header.mode, "language": header.language, "tags": header.tags,
        "engine": header.engine, "engineWarning": header.engine_warning,
        "fileLocal": is_file_local(&program, &header),
        "scope": scope(&program, &header),
        "codes": codes(&program, &header.id).map_err(|e| format!("{}: {e}", path.display()))?,
        "tests": tests(path)?,
        "cases": cases(path),
        "violations": violations(&program, &settings, &header.id, &templates(path, &files)).map_err(|e| format!("{}: {e}", path.display()))?,
        "options": options.names, "listOptions": options.lists, "anyOption": options.any, "runSettings": super::run::RUN_SETTINGS,
        "optionTakes": takes,
        "files": read_files(path, &files)?,
    }))
}

/// Whether the policy's findings for a file depend only on that file (plus options and repository settings, which
/// `inputFiles` still populates from the checkout): reads documents, is not `.scope tool_calls`, reaches no phase
/// export (`phases::is_phased`), and every reachable derived relation is file-local or constant under the engine's
/// version split (`file_local::FileLocal`).
fn is_file_local(program: &Arc<Version>, header: &Header) -> bool {
    use crate::code_rule_dsl::logic::plan::corpus::phases;
    use crate::code_rule_dsl::logic::program_image::manager;
    use crate::code_rule_dsl::typing::file_local::FileLocal;
    if header.tool_calls || program.outputs().next().is_none() {
        return false;
    }
    let reachable = reachable_relations(program);
    let derived: std::collections::BTreeSet<&str> = program.rules().map(|rule| program.rel_name(rule.head().rel())).collect();
    if reachable.iter().any(|rel| !derived.contains(rel.as_str()) && phases::is_phased(rel) && (program.declares(rel) || program.has_input(rel))) {
        return false;
    }
    let Ok(split) = manager::analysis::<FileLocal>(program) else {
        return false;
    };
    reachable.iter().all(|rel| !derived.contains(rel.as_str()) || split.local.contains(rel.as_str()) || split.constants.contains(rel.as_str()))
}

/// Every relation name reachable backwards from the policy's finding and fix outputs through `program.rules()` and
/// `program.native_map()`. Skips the synthetic `violation` summary index when `.violation` / diagnostic outputs exist,
/// since `violation` alone attaches the lowering's `rr_scope_drop` path filter (stripped at run time by `doc_scopes`).
fn reachable_relations(program: &Version) -> std::collections::BTreeSet<String> {
    let mut by_head: std::collections::HashMap<&str, Vec<RuleRef<'_>>> = std::collections::HashMap::new();
    for rule in program.rules() {
        by_head.entry(program.rel_name(rule.head().rel())).or_default().push(rule);
    }
    let outputs: Vec<&str> = program.outputs().map(|a| program.text(a)).collect();
    let has_own_outputs = outputs.iter().any(|&output| output != "violation");
    let roots: Vec<String> = outputs.into_iter().filter(|&output| !has_own_outputs || output != "violation").map(str::to_owned).collect();
    let natives = program.native_map().unwrap_or_default();
    let mut visited: std::collections::BTreeSet<String> = roots.iter().cloned().collect();
    let mut queue: std::collections::VecDeque<String> = roots.into_iter().collect();
    while let Some(rel) = queue.pop_front() {
        if let Some(rules) = by_head.get(rel.as_str()) {
            for rule in rules {
                for literal in rule.body() {
                    if let Some(atom) = literal.atom() {
                        let name = program.rel_name(atom.rel());
                        if visited.insert(name.to_owned()) {
                            queue.push_back(name.to_owned());
                        }
                    }
                }
            }
        }
        if let Some(native) = natives.get(rel.as_str()) {
            for dep in native.reads() {
                if visited.insert(dep.to_owned()) {
                    queue.push_back(dep.to_owned());
                }
            }
        }
    }
    visited
}

/// What the policy states an option of it takes: core.rerail's `option_takes(name, pattern, what)` facts, its
/// includes' among them (an included file's before the file's own), each `{name, pattern, what}`: a value whose JSON
/// text the regex `pattern` matches whole, `what` saying which in words. The rule reads no other value of the option as
/// it means to, so the product refuses a setting that gives one (decision 0720 §1). An error for a fact that is no
/// three texts, or whose pattern is no regex the engine reads.
fn option_takes(program: &Version) -> Result<Vec<Value>, String> {
    let text = |value: Option<&FactValue>| match value {
        Some(FactValue::Str(text)) => Some(text.as_str().to_owned()),
        _ => None,
    };
    let rows = ProgramFields::fact_rows(program, "option_takes");
    rows.iter()
        .map(|row| {
            let (Some(name), Some(pattern), Some(what)) = (text(row.first()), text(row.get(1)), text(row.get(2))) else {
                return Err("an option_takes fact is no three texts: option_takes(name, pattern, what)".to_owned());
            };
            if let Err(error) = regex::Regex::new(&format!("^(?:{pattern})$")) {
                let reason = error.to_string().lines().last().unwrap_or_default().trim_start_matches("error: ").to_owned();
                return Err(format!("option_takes({name:?}, {pattern:?}, …) gives no regex the engine reads ({reason})"));
            }
            Ok(json!({"name": name, "pattern": pattern, "what": what}))
        })
        .collect()
}

/// The policy's `.violation`s, each once in the order its `violation` rules come (`finding_of`), with the `suppress`
/// and `fix` lines lowering kept as settings of the findings layer (`suppress V tool "rule", … [over {c}]`,
/// `fix V [safe] F "title"`), the code its findings carry (an error where a column gives it, as `codes`) and its
/// message template as the file writes it (`templates`; null for none):
/// `{name, code, message, suppress: [{tool, rules}], fixes: [F]}`.
fn violations(program: &Version, settings: &[(String, String)], policy: &str, templates: &std::collections::HashMap<String, String>) -> Result<Vec<Value>, String> {
    let mut found: Vec<(&str, String)> = Vec::new();
    for head in program.rules().map(|rule| rule.head()).filter(|&head| finding_of(program, head, policy)) {
        let Some(TermRef::Str(clause)) = head.args().nth(1) else { continue };
        let clause = program.text(clause);
        if !found.iter().any(|(name, _)| *name == clause) {
            found.push((clause, code(program, head)?));
        }
    }
    let lines = |key: &'static str| settings.iter().filter(move |(k, _)| k == key).filter_map(|(_, text)| tokens(text).ok());
    Ok(found
        .into_iter()
        .map(|(name, code)| {
            let suppress: Vec<Value> = lines("suppress").filter_map(|line| suppress_line(name, &line)).collect();
            let fixes: Vec<Value> = lines("fix").filter_map(|line| fix_line(name, &line)).collect();
            json!({"name": name, "code": code, "message": templates.get(name), "suppress": suppress, "fixes": fixes})
        })
        .collect())
}

/// Each `.violation`'s message template, by its name, as the rule file and the files it includes write it. Read from
/// the files, not the program: a program's key holds a template's placeholders alone (`rr::message_masked`), so a
/// program kept from before an edit of a message's words holds the words it had then. An empty template is none.
fn templates(path: &Path, included: &[rr::LibraryFile]) -> std::collections::HashMap<String, String> {
    let mut templates = std::collections::HashMap::new();
    let files = std::iter::once(path).chain(included.iter().map(|file| file.path.as_path()));
    for statements in files.filter_map(|file| rr::read(file).ok().map(|(statements, _)| statements)) {
        for st in statements.iter().filter(|st| matches!(st.what(), Some(S::Violation(_)))) {
            let (t, node) = st.tape();
            if let Ok((name, _, message)) = t.violation(node)
                && !message.is_empty()
            {
                templates.entry(name).or_insert(message);
            }
        }
    }
    templates
}

/// A `suppress V tool "rule", … [over {c}]` setting's tool and rules, where it is violation `name`'s.
fn suppress_line(name: &str, line: &[(Tok<'_>, usize, usize)]) -> Option<Value> {
    let [(Tok::Id(v), ..), (Tok::Id(tool), ..), rest @ ..] = line else { return None };
    let texts = rest.iter().take_while(|(tok, ..)| !matches!(tok, Tok::Id("over")));
    let rules: Vec<String> = texts
        .filter_map(|(tok, ..)| match tok {
            Tok::Str(rule) => Some(rule.to_string()),
            _ => None,
        })
        .collect();
    (*v == name).then(|| json!({"tool": tool, "rules": rules}))
}

/// A `fix V [safe] F "title"` setting's fix relation F, where it is violation `name`'s.
fn fix_line(name: &str, line: &[(Tok<'_>, usize, usize)]) -> Option<Value> {
    let [(Tok::Id(v), ..), rest @ ..] = line else { return None };
    let fix = rest.iter().rev().find_map(|(tok, ..)| match tok {
        Tok::Id(f) => Some(*f),
        _ => None,
    })?;
    (*v == name).then(|| json!(fix))
}

/// The options the policy takes: the names its rules, and those of the files it includes, read `option` or
/// `option_item` by, sorted, each once. Nothing declares them: a rule says what an option left unset means
/// (`!option("max", _)`). `lists`: the names read by `option_item` alone, whose value the rule reads only as a list's
/// items (a value that is no list gives no `option_item` row); none where some `option` read's name cannot be listed.
/// `any`: some read's name is a variable the rule's own facts do not give (`names_of`), so the names cannot be listed,
/// and the policy may read any.
struct Options {
    names: Vec<String>,
    lists: Vec<String>,
    any: bool,
}

impl Options {
    /// The policy's options. An error for a policy that carries the converter's `.options {…}` declaration, which a
    /// rule does not state, or that reads an option named as a run's own setting (`run::RUN_SETTINGS`): the two share
    /// the object a run's option values come in.
    fn of(program: &Version, settings: &[(String, String)]) -> Result<Options, String> {
        if settings.iter().any(|(key, _)| key == "options") {
            return Err("it carries an `.options {…}` declaration; a rule declares no options: its rules say what an option left unset means".to_owned());
        }
        let mut reads = Reads::default();
        for rule in program.rules() {
            for atom in rule.body().filter_map(|lit| lit.atom()).filter(|&atom| reads_option(program, atom)) {
                reads.add(program.rel_name(atom.rel()) == "option_item", names_of(program, rule, atom));
            }
        }
        let options = reads.options();
        if let Some(name) = options.names.iter().find(|name| super::run::RUN_SETTINGS.contains(&name.as_str())) {
            return Err(format!("it reads an option named {name}, the name of a run's own setting; give the option another name"));
        }
        Ok(options)
    }
}

/// The names a policy reads by `option_item` (`items`) and by `option` (`values`), and whether a read of either has
/// a name that cannot be listed.
#[derive(Default)]
struct Reads {
    items: std::collections::BTreeSet<String>,
    values: std::collections::BTreeSet<String>,
    any_item: bool,
    any_value: bool,
}

impl Reads {
    fn add(&mut self, item: bool, names: Option<Vec<String>>) {
        let (read, any) = if item { (&mut self.items, &mut self.any_item) } else { (&mut self.values, &mut self.any_value) };
        match names {
            Some(names) => read.extend(names),
            None => *any = true,
        }
    }

    fn options(self) -> Options {
        let lists = if self.any_value { Vec::new() } else { self.items.difference(&self.values).cloned().collect() };
        Options { names: self.items.union(&self.values).cloned().collect(), lists, any: self.any_item || self.any_value }
    }
}

/// Whether `atom` reads a policy's options.
fn reads_option(program: &Version, atom: AtomRef<'_>) -> bool {
    matches!(program.rel_name(atom.rel()), "option" | "option_item")
}

/// The names `atom`, a read of `option` or `option_item` in `rule`, reads: the text it is written with, or, for a
/// variable, the texts the rule's facts give it (`limit(o, k) :- limit_rule(o, d), option(o, v)` beside
/// `limit_rule("max", 3).`). `None` where they cannot be listed.
fn names_of(program: &Version, rule: RuleRef<'_>, atom: AtomRef<'_>) -> Option<Vec<String>> {
    match atom.args().next()? {
        TermRef::Str(name) => Some(vec![program.text(name).to_owned()]),
        TermRef::Var(variable) => {
            // The rule's own positive atoms alone: an aggregate's atom binds nothing outside it.
            let mut beside = rule.body().filter_map(|literal| match literal.view() {
                Lit::Atom(other) if !other.neg() && !reads_option(program, other) => Some(other),
                _ => None,
            });
            beside.find_map(|other| fact_texts(program, other, variable))
        }
        _ => None,
    }
}

/// The texts `variable` holds where `atom` reads it: its column's values, where the atom's relation is facts alone
/// (no rule derives it and no run gives it; none, for a library's relation this policy states no fact of) and each
/// is a text. `None` where the atom does not read the variable, or reads it otherwise.
fn fact_texts(program: &Version, atom: AtomRef<'_>, variable: Slot) -> Option<Vec<String>> {
    let column = atom.args().position(|term| matches!(term, TermRef::Var(slot) if slot == variable))?;
    let rel = program.rel_name(atom.rel());
    if program.input_names().iter().any(|input| input == rel) || program.rules().any(|rule| program.rel_name(rule.head().rel()) == rel) {
        return None;
    }
    let rows = ProgramFields::fact_rows(program, rel);
    let texts = rows.iter().map(|row| match row.get(column) {
        Some(FactValue::Str(text)) => Some(text.as_str().to_owned()),
        _ => None,
    });
    texts.collect()
}

/// The options policy `path` reads as a regex's pattern: an `option(name, p)` whose `p` its rule's regex test
/// (`match`, lowered to `rx`) builds its pattern from. A value that is no regex would make the test match nothing,
/// so a run refuses one (`run::refused`). None where the file does not read.
pub(super) fn pattern_options(path: &Path) -> Vec<String> {
    let Ok((program, _)) = rr::read_file(path) else { return Vec::new() };
    let mut names = std::collections::BTreeSet::new();
    for rule in program.rules() {
        let patterns = pattern_vars(&program, rule);
        let reads = rule.body().filter_map(|lit| lit.atom()).filter(|atom| !atom.neg() && program.rel_name(atom.rel()) == "option");
        for atom in reads.filter(|atom| matches!(atom.args().nth(1), Some(TermRef::Var(p)) if patterns.contains(&p))) {
            names.extend(names_of(&program, rule, atom).unwrap_or_default());
        }
    }
    names.into_iter().collect()
}

/// The variables `rule`'s regex tests build their patterns from: those in an `rx` test's pattern, and those a
/// variable among them is computed from (`q = cat(p, ")")`).
fn pattern_vars(program: &Version, rule: RuleRef<'_>) -> std::collections::BTreeSet<Slot> {
    let mut vars = std::collections::BTreeSet::new();
    for literal in rule.body() {
        if let Lit::Cmp { l, r, .. } = literal.view() {
            rx_pattern_vars(program, l, &mut vars);
            rx_pattern_vars(program, r, &mut vars);
        }
    }
    loop {
        let known = vars.len();
        for literal in rule.body() {
            let Lit::Cmp { l, op: CmpOp::Eq, r } = literal.view() else { continue };
            match (l, r) {
                (TermRef::Var(v), other) | (other, TermRef::Var(v)) if vars.contains(&v) => term_vars(other, &mut vars),
                _ => {}
            }
        }
        if vars.len() == known {
            return vars;
        }
    }
}

/// The variables of the pattern of each `rx` test in `term`.
fn rx_pattern_vars(program: &Version, term: TermRef<'_>, vars: &mut std::collections::BTreeSet<Slot>) {
    if let TermRef::Call(name, args) = term {
        let args: Vec<TermRef<'_>> = args.collect();
        match args.get(1) {
            Some(&pattern) if program.text(name) == "rx" => term_vars(pattern, vars),
            _ => args.into_iter().for_each(|arg| rx_pattern_vars(program, arg, vars)),
        }
    }
}

/// The variables of `term`.
fn term_vars(term: TermRef<'_>, vars: &mut std::collections::BTreeSet<Slot>) {
    match term {
        TermRef::Var(v) => {
            vars.insert(v);
        }
        TermRef::Call(_, args) => args.for_each(|arg| term_vars(arg, vars)),
        _ => {}
    }
}

/// The file read and checked as `check-rr` checks it (its reader, then its types, `tools::check_rr`), with what it
/// read: the error otherwise, naming the file once (the reader's errors name it already, the type check's do not).
fn checked(path: &Path) -> Result<(Arc<Version>, Vec<rr::LibraryFile>), String> {
    let named = |error: String| {
        let named = path.display().to_string();
        if error.starts_with(&named) { error } else { format!("{named}: {error}") }
    };
    let (program, files) = rr::read_file(path).map_err(|e| named(e.to_string()))?;
    crate::tools::types_checked(&program).map_err(named)?;
    Ok((program, files))
}

/// The settings a rule states of itself.
struct Header {
    id: String,
    revision: i64,
    description: Option<String>,
    /// The words of its `.tags` lines (`.tags "testing", "api"`), in order. Which tags a rule may have is core's to
    /// check (`RULE_TAGS`): the engine runs a rule whatever its tags.
    tags: Vec<String>,
    mode: String,
    language: Option<String>,
    engine: Option<String>,
    engine_warning: Option<String>,
    tool_calls: bool,
}

impl Header {
    fn of(settings: &[(String, String)]) -> Result<Header, String> {
        let (id, revision) = policy(setting(settings, "policy").ok_or("no `.policy \"id\" revision N`")?)?;
        let StatedTexts { description, tags, language } = stated_texts(settings)?;
        let (engine, engine_warning) = rr::lower::engine_version::summarize_settings(settings)?;
        Ok(Header {
            id,
            revision,
            description,
            tags,
            mode: mode(settings)?,
            language,
            engine,
            engine_warning,
            tool_calls: reads_tool_calls(settings),
        })
    }
}

/// The files the rule reads, as the run selects them (`corpus::scoped`): `include`, a glob of which a file matches (any
/// file, when none), its `dirs` and `include` forms; `exclude`, its `exclude` forms and `tests false`; `text`, the files
/// it reads as text, whatever their language (`.scope text`). An `include` taken from a policy option is known only at
/// the run, so a rule with one takes any file; an `exclude` from one is left out, which takes more files, never fewer.
/// `calls`: of a rule that reads tool calls, the calls a finding of it can be at (`calls`); null for one that reads files.
fn scope(program: &Version, header: &Header) -> Value {
    let (within, out) = ProgramFields::doc_scopes(program).into_iter().flatten().next().unwrap_or_default();
    let known = |globs: Vec<String>| globs.into_iter().filter(|g| !g.starts_with(OPTION_GLOB)).collect::<Vec<_>>();
    let include = if within.iter().any(|g| g.starts_with(OPTION_GLOB)) { Vec::new() } else { within };
    let calls = if header.tool_calls { calls(program, &header.id) } else { Value::Null };
    json!({"include": include, "exclude": known(out), "text": ProgramFields::text_globs(program), "toolCalls": header.tool_calls, "calls": calls})
}

/// The calls a finding of tool-call policy `policy` can be at, in a run given one call (as the product runs it at each
/// of a session's calls): `tools`, the tools one of which the call is of (`tool_call`'s), and `inputs`, the arguments
/// one of which it has as a string (`tool_input`'s keys); null where the rules leave it open: any tool, or a call with
/// none of its arguments read as well. A run given a call of no listed tool, or with none of the listed arguments,
/// finds nothing at it, so the product starts none (`rr-tool-calls.ts`). An empty list: no call is found.
fn calls(program: &Version, policy: &str) -> Value {
    let listed = |need: Need| need.map_or(Value::Null, |names| json!(names));
    json!({"tools": listed(need(program, policy, TOOL_CALLS[0])), "inputs": listed(need(program, policy, TOOL_CALLS[1]))})
}

/// What a row of a relation needs of the call in one respect: its tool, or its arguments (`need`). `Some`: one of the
/// names (none: the row is never derived); `None`: nothing, the row may be derived whatever the call's.
type Need = Option<std::collections::BTreeSet<String>>;

/// What `policy`'s findings need of the run's `rel` rows (`tool_call(call, tool)` or `tool_input(call, key, value)`):
/// the names one of which the call's row has in column 1. An atom of `rel` that writes the name needs it; one of a
/// relation the program derives needs what each rule of it needs (computed up to a fixpoint, each relation starting at
/// never derived), where a rule needs what its narrowest positive atom does; anything else needs nothing: a negated
/// atom, an aggregate's, a relation the program states facts of or is given, and `rel` itself where the program states
/// rows of it. Each value only grows, so the loop ends; where it does, each relation's value holds what each of its
/// rules needs, so a row derived at a call has what its value names, by induction on its derivation.
fn need(program: &Version, policy: &str, rel: &str) -> Need {
    let inputs: std::collections::HashSet<String> = program.input_names().into_iter().collect();
    let facts: std::collections::HashSet<String> = program.fact_names().into_iter().collect();
    let given = |name: &str| facts.contains(name) || inputs.contains(name);
    let mut needs: std::collections::HashMap<&str, Need> =
        program.rules().map(|rule| program.rel_name(rule.head().rel())).filter(|name| !given(name)).map(|name| (name, Some(Default::default()))).collect();
    // A program that derives or states rows of `rel` has them whatever the call's.
    let rel_named = !given(rel) && !needs.contains_key(rel);
    needs.remove(rel);
    let mut changed = true;
    while changed {
        changed = false;
        for rule in program.rules() {
            let need = rule_need(program, rule, rel, rel_named, &needs);
            if let Some(held) = needs.get_mut(program.rel_name(rule.head().rel())) {
                let joined = joined(held.clone(), need);
                changed |= joined != *held;
                *held = joined;
            }
        }
    }
    program.rules().filter(|rule| finding_of(program, rule.head(), policy)).map(|rule| rule_need(program, rule, rel, rel_named, &needs)).fold(Some(Default::default()), joined)
}

/// What `rule` needs of the call: what its narrowest positive atom needs (`need`), or nothing where none needs any.
fn rule_need(program: &Version, rule: RuleRef<'_>, rel: &str, rel_named: bool, needs: &std::collections::HashMap<&str, Need>) -> Need {
    let atom_need = |atom: AtomRef<'_>| -> Need {
        let name = program.rel_name(atom.rel());
        if name != rel {
            return needs.get(name).cloned().flatten();
        }
        match atom.args().nth(1) {
            Some(TermRef::Str(name)) if rel_named => Some([program.text(name).to_owned()].into()),
            _ => None,
        }
    };
    let positive = rule.body().filter_map(|literal| match literal.view() {
        Lit::Atom(atom) if !atom.neg() && !atom.gated() => Some(atom),
        _ => None,
    });
    positive.filter_map(atom_need).min_by_key(|names| names.len())
}

/// What one of two rows needs, where either may be the one derived.
fn joined(a: Need, b: Need) -> Need {
    let (mut a, b) = (a?, b?);
    a.extend(b);
    Some(a)
}

/// The first setting named `key`, as written.
fn setting<'s>(settings: &'s [(String, String)], key: &str) -> Option<&'s str> {
    settings.iter().find(|(k, _)| k == key).map(|(_, text)| text.as_str())
}

/// A setting's words and texts, in order (`include "a", "b"`: `include`, `a`, `b`).
fn words(text: &str) -> Result<Vec<String>, String> {
    let tokens = tokens(text).map_err(syntax_error)?;
    Ok(tokens
        .into_iter()
        .filter_map(|(tok, _, _)| match tok {
            Tok::Id(word) => Some(word.to_owned()),
            Tok::Str(text) => Some(text.into_owned()),
            _ => None,
        })
        .collect())
}

/// A setting's first word or text (`.language python`, `.description "…"`).
fn first_text(text: &str) -> Result<Option<String>, String> {
    Ok(words(text)?.into_iter().next())
}

/// The rule's `.description`, the words of its `.tags` lines and its `.language`, where it states them.
struct StatedTexts {
    description: Option<String>,
    tags: Vec<String>,
    language: Option<String>,
}

fn stated_texts(settings: &[(String, String)]) -> Result<StatedTexts, String> {
    Ok(StatedTexts {
        description: first_text_of(settings, "description")?,
        tags: tags(settings)?,
        language: first_text_of(settings, "language")?,
    })
}

/// The first word or text of the setting `key`, if the rule states it.
fn first_text_of(settings: &[(String, String)], key: &str) -> Result<Option<String>, String> {
    Ok(setting(settings, key).map(first_text).transpose()?.flatten())
}

/// Whether the rule reads the coding agent's tool calls (`.scope tool_calls`).
fn reads_tool_calls(settings: &[(String, String)]) -> bool {
    settings.iter().any(|(key, text)| key == "scope" && text.trim() == "tool_calls")
}

/// The words of every `.tags` line, in order.
fn tags(settings: &[(String, String)]) -> Result<Vec<String>, String> {
    Ok(settings.iter().filter(|(key, _)| key == "tags").map(|(_, text)| words(text)).collect::<Result<Vec<_>, _>>()?.concat())
}

/// `.policy "id" revision N`.
fn policy(text: &str) -> Result<(String, i64), String> {
    let tokens = tokens(text).map_err(syntax_error)?;
    let Some((Tok::Str(id), _, _)) = tokens.first() else { return Err("`.policy` names no quoted id".to_owned()) };
    let revision = tokens.windows(2).find_map(|pair| match (&pair[0].0, &pair[1].0) {
        (Tok::Id("revision"), Tok::Num(n)) => Some(n.to_owned()),
        _ => None,
    });
    Ok((id.to_string(), revision.ok_or("`.policy` states no revision")?))
}

/// A setting's text that does not read, as the reader says it.
fn syntax_error(error: rerail_rr_syntax::Error) -> String {
    rr::Error::from(error).to_string()
}

/// The policy's mode: its one `.mode`. A mode for some codes alone (`.mode log CODE, …`) is not described.
fn mode(settings: &[(String, String)]) -> Result<String, String> {
    let mut modes = settings.iter().filter(|(key, _)| key == "mode").map(|(_, text)| words(text));
    let (Some(only), None) = (modes.next().transpose()?, modes.next()) else {
        return Err("a rule states one mode, `.mode block|steer|log`".to_owned());
    };
    match only.as_slice() {
        [mode] if ["block", "steer", "log"].contains(&mode.as_str()) => Ok(mode.clone()),
        _ => Err(format!("`.mode {}`: a mode for some codes is not described; state one mode", only.join(" "))),
    }
}

/// The codes the policy's findings can have, sorted, each once: each `.violation`'s and each `.on … report CODE`'s,
/// as its `violation` rules hold them. A code a finding takes from a column cannot be listed.
fn codes(program: &Version, policy: &str) -> Result<Vec<String>, String> {
    let heads = program.rules().map(|rule| rule.head()).filter(|&head| finding_of(program, head, policy));
    let mut codes = heads.map(|head| code(program, head)).collect::<Result<Vec<_>, _>>()?;
    codes.sort();
    codes.dedup();
    Ok(codes)
}

/// Whether `head` is one of `policy`'s `violation` rules (`rr::lower`'s findings: policy, clause, code, …).
fn finding_of(program: &Version, head: AtomRef<'_>, policy: &str) -> bool {
    program.rel_name(head.rel()) == "violation" && matches!(head.args().next(), Some(TermRef::Str(p)) if program.text(p) == policy)
}

/// A `violation` rule's code: a text, or an error naming the clause whose code is a column.
fn code(program: &Version, head: AtomRef<'_>) -> Result<String, String> {
    let mut args = head.args().skip(1);
    match (args.next(), args.next()) {
        (_, Some(TermRef::Str(code))) => Ok(program.text(code).to_owned()),
        (Some(TermRef::Str(clause)), _) => Err(format!(".violation {}: its code is a column; its codes cannot be listed", program.text(clause))),
        _ => Err("a finding's code is a column; its codes cannot be listed".to_owned()),
    }
}

/// The file's tests as its `.test` blocks write them (`testing::cases`), for what a rule's page shows of what it
/// catches: each one's name, whether it lists every finding its run has (`exactly`), its fixtures, with the text of
/// those written in the file and null for those read from a file beside it (which a published pack leaves out), its
/// tool calls, and its finding expectations (`.expect [no] CODE [at "path"[:line[:column]]]`, `code` null for `_`).
/// Row and count expectations, and the clauses a unit test adds, are left out. None for a file whose tests do not
/// read: running its tests says why, and its rule runs as it would without them.
fn cases(path: &Path) -> Vec<Value> {
    use crate::code_rule_dsl::logic::rr::testing::{self, Expected, Fixture};
    let Ok(cases) = testing::cases(path) else { return Vec::new() };
    cases
        .into_iter()
        .map(|case| {
            let fixtures: Vec<Value> = case
                .fixtures
                .iter()
                .map(|(name, fixture)| match fixture {
                    Fixture::Inline(bytes) => json!({"path": name, "text": String::from_utf8_lossy(bytes)}),
                    Fixture::From { .. } => json!({"path": name, "text": null}),
                })
                .collect();
            let expects: Vec<Value> = case
                .expects
                .iter()
                .filter_map(|expect| match &expect.what {
                    Expected::Finding { code, path, line, column } => Some(json!({
                        "negated": expect.negated, "code": (code != "_").then_some(code), "path": path, "line": line, "column": column,
                    })),
                    Expected::Row { .. } | Expected::Count { .. } => None,
                })
                .collect();
            json!({"name": case.name, "exactly": case.exactly, "fixtures": fixtures, "calls": case.calls, "expects": expects})
        })
        .collect()
}

/// The number of `.test` blocks the file holds.
fn tests(path: &Path) -> Result<usize, String> {
    let (statements, _) = rr::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(statements.iter().filter(|s| s.what() == Some(S::Test)).count())
}

/// The rule file, then each file it includes that the engine read, each by its canonical path and its bytes' SHA-256.
fn read_files(path: &Path, included: &[rr::LibraryFile]) -> Result<Vec<Value>, String> {
    let own = dunce::canonicalize(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let bytes = std::fs::read(&own).map_err(|e| format!("{}: {e}", own.display()))?;
    let mut files = vec![json!({"path": own, "sha256": hex(&Sha256::digest(&bytes))})];
    for file in included {
        let canonical = dunce::canonicalize(&file.path).unwrap_or_else(|_| file.path.clone());
        if let (Some(sha), true) = (file.sha256, canonical != own) {
            files.push(json!({"path": canonical, "sha256": hex(&sha)}));
        }
    }
    Ok(files)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
