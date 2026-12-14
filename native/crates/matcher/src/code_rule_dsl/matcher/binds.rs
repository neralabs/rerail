use super::AstMatcher;
use super::binding::{binding_node_facts, match_binding_nodes, match_occurrence, occurrence_facts};
use super::resolve::{
    file_declaration_sites, file_source_type_for, file_table, file_usage, table_reading,
};
use super::util::{THREE_VALUED, UNKNOWN};
use crate::code_rule_dsl::language::adapter::pack as language_pack;
use crate::code_rule_dsl::language::{Family, GrammarDialect};
use crate::code_rule_dsl::scope::options::{LanguageOptions, PythonOptions};
use crate::code_rule_dsl::scope::usage::{BindingId, PrivateMember, Usage};
use crate::code_rule_dsl::scope::{Form, ScopeKind, ScopeTable, TYPE, VALUE};
use crate::code_rule_dsl::transducer::semantic_facts::{BindsRequest, Facts, Target, slot};
use ast_grep_core::meta_var::MetaVarEnv;
use ast_grep_core::{Doc, Node};
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::Arc;

pub use crate::code_rule_dsl::scope::ScopeName;

/// Filters over a binding: how and where it binds, and whether it is read.
#[derive(Clone, Default)]
pub struct BindingFilter {
    /// The binding's form is one of these.
    pub forms: Option<Vec<Form>>,
    /// The scope that holds it is one of these.
    pub scopes: Option<Vec<ScopeName>>,
    /// Some read resolves to it (with what it inherits); unknown where a read may be unseen.
    pub used: Option<bool>,
    /// Some reference resolves to it, writes included.
    pub referenced: Option<bool>,
    /// Some such read comes from another scope.
    pub nested_use: Option<bool>,
    /// Python: an explicit re-export, or named by a static module `__all__`. TypeScript: a
    /// definition is exported (with `directives`, or a global `/* exported */` comment names it).
    pub exported: Option<bool>,
    /// It is the live binding of its name in its scope (Ruff's `scope.bindings()`).
    pub latest: Option<bool>,
    /// It is made under a `global` or `nonlocal` declaration.
    pub outer: Option<bool>,
    /// How many bindings of its name its scope holds, within a captured node or in all.
    pub bindings: Option<BindingCount>,
    /// TypeScript: it is the global variable of a configured global, in a script's top level
    /// (ESLint's `eslintImplicitGlobalSetting`, which no-redeclare's `builtinGlobals` reads).
    pub builtin: Option<bool>,
    /// TypeScript `directives: "eslint"`: `/* exported */` comments export global variables.
    pub directives: bool,
    pub language: Option<GrammarDialect>,
    /// ESLint's settings declaring the family's globals (`ScopeRules::eslint_options`): the
    /// query's `languageOptions` (script or module, the JSX pragma), else ESLint's defaults;
    /// `None` for a family they do not configure.
    pub options: Option<Arc<LanguageOptions>>,
}

/// `bindings`: the bindings of the binding's name in its scope (Ruff's `scope.get_all`, deletions
/// included), counted where their name node lies inside the node captured as `within`.
#[derive(Clone, Debug, Default)]
pub struct BindingCount {
    /// The capture whose node bounds the count; `None` counts the whole scope.
    pub within: Option<String>,
    pub min: usize,
    pub max: Option<usize>,
}

/// The byte range of a capture in the environment a filter runs in.
pub(crate) type Region<'a> = &'a dyn Fn(&str) -> Option<(usize, usize)>;

impl BindingCount {
    /// `holds` for a private member: its declarations.
    fn holds_private(&self, member: &PrivateMember, region: Region<'_>) -> bool {
        let count = match &self.within {
            None => member.declarations.len(),
            Some(capture) => region(capture).map_or(0, |(start, end)| {
                member
                    .declarations
                    .iter()
                    .filter(|declaration| {
                        start <= declaration.name.start as usize
                            && declaration.name.end as usize <= end
                    })
                    .count()
            }),
        };
        self.min <= count && self.max.is_none_or(|max| count <= max)
    }

    fn holds(&self, table: &ScopeTable, id: BindingId<'_>, region: Region<'_>) -> bool {
        let count = match &self.within {
            None => table.chain(id).len(),
            Some(capture) => region(capture).map_or(0, |(start, end)| {
                table
                    .chain(id)
                    .iter()
                    .filter_map(|binding| binding.name.or(binding.site.node))
                    .filter(|name| start <= name.start as usize && name.end as usize <= end)
                    .count()
            }),
        };
        self.min <= count && self.max.is_none_or(|max| count <= max)
    }
}

/// `region` over a matcher's environment: a single-node capture's range.
pub(crate) fn capture_range<D: Doc>(
    env: &MetaVarEnv<'_, D>,
    capture: &str,
) -> Option<(usize, usize)> {
    env.get_match(capture).map(|node| {
        let range = node.range();
        (range.start, range.end)
    })
}

/// The filters without the language options, whose globals table would swamp a profile.
impl std::fmt::Debug for BindingFilter {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BindingFilter")
            .field("forms", &self.forms)
            .field("scopes", &self.scopes)
            .field("used", &self.used)
            .field("referenced", &self.referenced)
            .field("nested_use", &self.nested_use)
            .field("exported", &self.exported)
            .field("latest", &self.latest)
            .field("outer", &self.outer)
            .field("bindings", &self.bindings)
            .field("builtin", &self.builtin)
            .field("directives", &self.directives)
            .finish()
    }
}

impl BindingFilter {
    /// Whether a filter reads the usage index.
    pub(crate) fn reads_usage(&self) -> bool {
        self.used.is_some()
            || self.referenced.is_some()
            || self.nested_use.is_some()
            || self.exported.is_some()
    }

    /// The name a filter gives the scope at `index`.
    pub(crate) fn scope_name(&self, table: &ScopeTable, index: u32) -> ScopeName {
        let kind = table.scopes[index as usize].kind;
        let global = index == 0
            && self
                .options
                .as_deref()
                .is_some_and(|options| options.global_top_level(file_source_type_for(options)));
        if global {
            ScopeName::Global
        } else {
            ScopeName::Kind(kind)
        }
    }

    /// Whether the binding's variable is a configured global's: a script's top level, and the
    /// query's `languageOptions` declare the name; with `directives`, or a `/* global */` comment
    /// names it.
    fn builtin(&self, table: &ScopeTable, id: BindingId<'_>) -> bool {
        let commented = self.directives
            && (table.directives.declared.contains(id.name)
                || table.directives.off.contains(id.name));
        self.scope_name(table, id.scope) == ScopeName::Global
            && (commented
                || self.options.as_deref().is_some_and(|options| {
                    options.declares_in(id.name, VALUE | TYPE, None, file_source_type_for(options))
                }))
    }

    /// Whether typescript-eslint's JSX pragma (or, for fragments, fragment name) reads the variable
    /// `id` belongs to: the first JSX element whose scope sees a variable of that name reads it.
    fn pragma_reads(&self, table: &ScopeTable, id: BindingId<'_>) -> bool {
        let Some(options) = self.options.as_deref() else {
            return false;
        };
        if table.jsx.is_empty() {
            return false;
        }
        let pragma = options.jsx_pragma.as_deref();
        let fragment = options.jsx_fragment_name.as_deref();
        [(pragma, false), (fragment, true)]
            .into_iter()
            .any(|(name, fragments_only)| {
                name == Some(id.name)
                    && pragma_variable(table, id.name, fragments_only) == Some(id.scope)
            })
    }

    /// Whether declaration `index` of a private member passes. Its scope is its class body's
    /// (`class`); it is never exported nor a configured global; `nestedUse` is unknown.
    fn private_verdict(
        &self,
        member: &PrivateMember,
        index: usize,
        region: Region<'_>,
    ) -> Option<bool> {
        let holds =
            |wanted: Option<bool>, actual: bool| wanted.is_none_or(|wanted| wanted == actual);
        let form = member.declarations[index].form;
        if !self
            .forms
            .as_ref()
            .is_none_or(|forms| forms.contains(&form))
            || !self
                .scopes
                .as_ref()
                .is_none_or(|scopes| scopes.contains(&ScopeName::Kind(ScopeKind::Class)))
            || !holds(self.exported, false)
            || !holds(self.builtin, false)
            || !holds(self.used, member.used)
            || !holds(self.referenced, member.referenced)
            || !self
                .bindings
                .as_ref()
                .is_none_or(|count| count.holds_private(member, region))
        {
            return Some(false);
        }
        self.nested_use.is_none().then_some(true)
    }

    /// Whether the binding passes: `None` when a fact it reads is unknown and nothing else fails.
    /// PHP reads `latest` and `outer` from its variables' flow, where a path may decide them.
    pub(crate) fn verdict(
        &self,
        table: &ScopeTable,
        usage: Option<&Usage>,
        id: BindingId<'_>,
        region: Region<'_>,
    ) -> Option<bool> {
        let binding = table.binding_of(id);
        let holds =
            |wanted: Option<bool>, actual: bool| wanted.is_none_or(|wanted| wanted == actual);
        // The flow keys a binding by where it is made: its name node, or a Blade marker.
        let php = table.flow.as_deref().filter(|_| {
            self.language
                .is_some_and(|language| flow(Family::of(language)))
        });
        let (latest, outer) = match php {
            Some(flow) => {
                let start = binding.offset as u32;
                (flow.latest(id.scope, start), flow.outer(start))
            }
            None => (
                Some(id.index + 1 == table.chain(id).len()),
                Some(binding.outer),
            ),
        };
        let fails = |wanted: Option<bool>, actual: Option<bool>| {
            wanted.is_some_and(|wanted| actual.is_some_and(|actual| actual != wanted))
        };
        if !self
            .forms
            .as_ref()
            .is_none_or(|forms| forms.contains(&binding.site.form))
            || !self
                .scopes
                .as_ref()
                .is_none_or(|scopes| scopes.contains(&self.scope_name(table, id.scope)))
            || fails(self.latest, latest)
            || fails(self.outer, outer)
            || !self
                .bindings
                .as_ref()
                .is_none_or(|count| count.holds(table, id, region))
            || !holds(
                self.builtin,
                self.builtin.is_some() && self.builtin(table, id),
            )
        {
            return Some(false);
        }
        let mut unknown = (self.latest.is_some() && latest.is_none())
            || (self.outer.is_some() && outer.is_none());
        let Some(usage) = usage.filter(|_| self.reads_usage()) else {
            return (!unknown).then_some(true);
        };
        let mut facts = usage.facts(id);
        if (self.used.is_some() || self.referenced.is_some()) && self.pragma_reads(table, id) {
            facts.used = Some(true);
            facts.referenced = Some(true);
        }
        if self.directives
            && facts.exported == Some(false)
            && self.scope_name(table, id.scope) == ScopeName::Global
            && usage.comment_exports.contains(id.name)
        {
            facts.exported = Some(true);
        }
        for (wanted, actual) in [
            (self.used, facts.used),
            (self.referenced, facts.referenced),
            (self.nested_use, facts.nested_use),
            (self.exported, facts.exported),
        ] {
            let Some(wanted) = wanted else { continue };
            match actual {
                Some(actual) if actual != wanted => return Some(false),
                Some(_) => {}
                None => unknown = true,
            }
        }
        (!unknown).then_some(true)
    }
}

/// The scope of the variable named `name` that typescript-eslint's `referenceInSomeUpperScope`
/// finds from the first JSX element (or fragment) whose scope chain has one.
fn pragma_variable(table: &ScopeTable, name: &str, fragments_only: bool) -> Option<u32> {
    for (scope, fragment) in &table.jsx {
        if fragments_only && !fragment {
            continue;
        }
        let mut current = Some(*scope);
        while let Some(index) = current {
            let scope = &table.scopes[index as usize];
            if table.bindings.of(index, name).is_some() {
                return Some(index);
            }
            current = scope.parent;
        }
    }
    None
}

/// `binds.redefines`: the binding shadows one that passes these filters and sub-rules, on the same
/// fork (Ruff's branch path).
#[derive(Clone)]
pub struct Redefines {
    pub filter: BindingFilter,
    /// Whether the shadowed binding is of the same scope.
    pub same_scope: Option<bool>,
    /// TypeScript: every other definition of the variable passes, rather than some earlier one.
    pub every: bool,
    /// Whether both are imports of the same qualified name.
    pub same_import: Option<bool>,
    pub site: Option<AstMatcher>,
    pub value: Option<AstMatcher>,
    pub annotation: Option<AstMatcher>,
}

/// `binds` (a Rerail extension): the node is the name node of a binding (where a linter reports
/// it) that passes the filters, and each listed sub-rule matches that binding's node. The
/// sub-rules share the caller's environment, as `has` does, so they may bind captures.
#[derive(Clone)]
pub struct Binds {
    pub language: GrammarDialect,
    /// Kinds a name node can have.
    pub name_kinds: BTreeSet<u16>,
    pub options: Option<Arc<LanguageOptions>>,
    pub python: Option<Arc<PythonOptions>>,
    pub filter: BindingFilter,
    pub site: Option<AstMatcher>,
    pub value: Option<AstMatcher>,
    pub annotation: Option<AstMatcher>,
    /// TypeScript: matches some definition name or reference of the binding's variable.
    pub occurrence: Option<AstMatcher>,
    pub redefines: Option<Box<Redefines>>,
}

impl Binds {
    pub(super) fn declaration_only(&self) -> bool {
        Family::of(self.language) == Family::Python
            && !self.filter.reads_usage()
            && self.redefines.is_none()
            && self.occurrence.is_none()
    }

    /// Whether this `binds` predicate asks solely whether a Python identifier is bound as a function or lambda
    /// parameter (`form: ["parameter"]`, with no scope/usage/latest/outer/count/builtin filter and no sub-rule or
    /// `redefines`). In valid Python, parameter bindings are purely syntactic (`parameters` / `lambda_parameters` of
    /// `function_definition` / `lambda`), so `Fact::write_bits` answers them off the tape without building a
    /// `ScopeTable`.
    pub(super) fn is_pure_python_parameter(&self) -> bool {
        self.language == GrammarDialect::Python
            && self.filter.forms.as_deref() == Some(&[Form::Parameter])
            && self.filter.scopes.is_none()
            && !self.filter.reads_usage()
            && self.filter.latest.is_none()
            && self.filter.outer.is_none()
            && self.filter.bindings.is_none()
            && self.filter.builtin.is_none()
            && self.site.is_none()
            && self.value.is_none()
            && self.annotation.is_none()
            && self.occurrence.is_none()
            && self.redefines.is_none()
    }
    /// The sub-rules, the shadowed binding's included, which may bind captures.
    pub fn sub_rules(&self) -> impl Iterator<Item = &AstMatcher> {
        let redefines = self.redefines.as_deref();
        [
            &self.site,
            &self.value,
            &self.annotation,
            &self.occurrence,
            redefines.map_or(&None, |redefines| &redefines.site),
            redefines.map_or(&None, |redefines| &redefines.value),
            redefines.map_or(&None, |redefines| &redefines.annotation),
        ]
        .into_iter()
        .flatten()
    }

    /// Whether `id` shadows a binding the redefines term accepts, on the same fork: the shadowed
    /// binding, or `None` when a usage fact the filters read is unknown.
    fn shadowed<'t>(
        redefines: &Redefines,
        table: &'t ScopeTable,
        usage: &Usage,
        id: BindingId<'t>,
        region: Region<'_>,
    ) -> Option<Option<BindingId<'t>>> {
        let Some((shadowed, same_scope)) = table.shadowed(id) else {
            return Some(None);
        };
        let (binding, previous) = (table.binding_of(id), table.binding_of(shadowed));
        let same_import = ScopeTable::imported(binding)
            .is_some_and(|name| ScopeTable::imported(previous).as_ref() == Some(&name));
        if binding.branch != previous.branch
            || redefines
                .same_scope
                .is_some_and(|wanted| wanted != same_scope)
            || redefines
                .same_import
                .is_some_and(|wanted| wanted != same_import)
        {
            return Some(None);
        }
        match redefines
            .filter
            .verdict(table, Some(usage), shadowed, region)?
        {
            true => Some(Some(shadowed)),
            false => Some(None),
        }
    }

    /// The bindings `redefines` reads beside `id`, each with whether `sameScope` admits it, and
    /// whether others may exist the table does not know of; `None` where `id` redefines nothing.
    /// TypeScript: the variable's other definitions (eslint-scope's `identifiers`, `arguments`
    /// aside) in document order, the earlier ones only unless `every`. PHP: the bindings of the
    /// variable some path reaches `id`'s site with (the ones it overwrites, itself in a loop),
    /// whatever `every`; PHP's dynamic symbol table may add others.
    #[allow(clippy::type_complexity)]
    fn others<'t>(
        redefines: &Redefines,
        table: &'t ScopeTable,
        id: BindingId<'t>,
    ) -> Option<(Vec<(BindingId<'t>, bool)>, bool)> {
        if flow(table.family) {
            let start = table.binding_of(id).offset as u32;
            let reach = table.flow.as_deref()?.reach(start)?;
            if reach.bindings.is_empty() && !reach.unknown {
                return None;
            }
            let others = reach
                .bindings
                .iter()
                .map(|&(scope, index)| {
                    let same = scope == id.scope;
                    (
                        BindingId { scope, index, ..id },
                        redefines.same_scope.is_none_or(|wanted| wanted == same),
                    )
                })
                .collect();
            return Some((others, reach.unknown));
        }
        if redefines.same_scope == Some(false) {
            return None;
        }
        let others = table
            .chain(id)
            .iter()
            .enumerate()
            .filter(|(index, binding)| {
                binding.name.is_some()
                    && if redefines.every {
                        *index != id.index
                    } else {
                        *index < id.index
                    }
            })
            .map(|(index, _)| (BindingId { index, ..id }, true))
            .collect();
        Some((others, false))
    }

    /// TypeScript's and PHP's `redefines` over `Binds::others`: some other binding passes the
    /// filters and sub-rules, or, with `every`, each one does. `None` when a fact decides and is
    /// unknown, or a binding the table does not know of might.
    #[allow(clippy::too_many_arguments)]
    fn redefines_others<'tree, D: Doc>(
        redefines: &Redefines,
        table: &ScopeTable,
        usage: &Usage,
        id: BindingId<'_>,
        node: &Node<'tree, D>,
        trial: &mut Cow<MetaVarEnv<'tree, D>>,
        region: Region<'_>,
    ) -> Option<bool> {
        let Some((others, incomplete)) = Self::others(redefines, table, id) else {
            return Some(false);
        };
        let mut unknown = false;
        for (other, admitted) in others {
            let passes = if admitted {
                match redefines.filter.verdict(table, Some(usage), other, region) {
                    Some(passes) => passes,
                    None => {
                        unknown = true;
                        false
                    }
                }
            } else {
                false
            };
            let previous = table.binding_of(other);
            let targets = [
                (&redefines.site, previous.site.node),
                (&redefines.value, previous.site.value),
                (&redefines.annotation, previous.site.annotation),
            ];
            if redefines.every {
                if !passes || match_binding_nodes(node, targets, trial).is_none() {
                    return if unknown { None } else { Some(false) };
                }
            } else if passes {
                let mut attempt = Cow::Borrowed(trial.as_ref());
                if match_binding_nodes(node, targets, &mut attempt).is_some() {
                    if super::each::active() && super::each::excluded(&attempt) {
                        continue;
                    }
                    if let Cow::Owned(bound) = attempt {
                        *trial = Cow::Owned(bound);
                    }
                    return Some(true);
                }
            }
        }
        if incomplete || unknown {
            None
        } else {
            Some(redefines.every)
        }
    }

    /// A private name's declaration `index` of `member`: the filters, the sub-rules on its
    /// definition, and `redefines` over the member's other declarations.
    fn match_private<'tree, D: Doc>(
        &self,
        node: Node<'tree, D>,
        env: &mut Cow<MetaVarEnv<'tree, D>>,
        member: &PrivateMember,
        index: usize,
    ) -> Option<Node<'tree, D>> {
        let caller: &MetaVarEnv<'tree, D> = env.as_ref();
        let region = |capture: &str| capture_range(caller, capture);
        let unknown = || {
            UNKNOWN.set(true);
            None
        };
        match self.filter.private_verdict(member, index, &region) {
            Some(true) => {}
            Some(false) => return None,
            None => return unknown(),
        }
        let targets = |index: usize, site, value, annotation| {
            let declaration = &member.declarations[index];
            [
                (site, Some(declaration.site)),
                (value, declaration.value),
                (annotation, declaration.annotation),
            ]
        };
        let mut trial = Cow::Borrowed(env.as_ref());
        match_binding_nodes(
            &node,
            targets(index, &self.site, &self.value, &self.annotation),
            &mut trial,
        )?;
        if let Some(rule) = &self.occurrence {
            match_occurrence(&node, rule, &member.occurrences, &mut trial)?;
        }
        if let Some(redefines) = self.redefines.as_deref() {
            // The member's other declarations, as TypeScript's variables: some earlier one passes,
            // or with `every` each other one does. All are of the same class body. One whose
            // sub-rules are unknown leaves the answer open unless a later one passes.
            if redefines.same_scope == Some(false) {
                return None;
            }
            let others = (0..member.declarations.len()).filter(|other| {
                if redefines.every {
                    *other != index
                } else {
                    *other < index
                }
            });
            let three = THREE_VALUED.get();
            let saved = three && UNKNOWN.replace(false);
            let mut open = false;
            let mut found = redefines.every;
            for other in others {
                let passes = match redefines.filter.private_verdict(member, other, &region) {
                    Some(passes) => passes,
                    None => return unknown(),
                };
                let nodes = targets(
                    other,
                    &redefines.site,
                    &redefines.value,
                    &redefines.annotation,
                );
                let mut attempt = Cow::Borrowed(trial.as_ref());
                let matched = passes && match_binding_nodes(&node, nodes, &mut attempt).is_some();
                if redefines.every && !matched {
                    if saved {
                        UNKNOWN.set(true);
                    }
                    return None;
                }
                if matched {
                    if super::each::active() && super::each::excluded(&attempt) {
                        continue;
                    }
                    if let Cow::Owned(bound) = attempt {
                        trial = Cow::Owned(bound);
                    }
                    if !redefines.every {
                        found = true;
                        break;
                    }
                } else if three && UNKNOWN.replace(false) {
                    open = true;
                }
            }
            if three {
                UNKNOWN.set(saved || (open && !found));
            }
            if !found {
                return None;
            }
        }
        if let Cow::Owned(bound) = trial {
            *env = Cow::Owned(bound);
        }
        Some(node)
    }

    pub(super) fn match_node<'tree, D: Doc>(
        &self,
        node: Node<'tree, D>,
        env: &mut Cow<MetaVarEnv<'tree, D>>,
    ) -> Option<Node<'tree, D>> {
        if !self.name_kinds.contains(&node.kind_id()) {
            return None;
        }
        let table = file_table(
            &node,
            self.language,
            table_reading(self.options.as_deref(), self.python.as_deref()),
        )?;
        let usage = if self.declaration_only() {
            file_declaration_sites(&node, &table)?
        } else {
            file_usage(&node, &table)?
        };
        let range = node.range();
        if let Some((member, index)) = usage.private_at(range.start, range.end) {
            return self.match_private(node, env, member, index);
        }
        let three = THREE_VALUED.get();
        let saved = three && UNKNOWN.replace(false);
        let mut unknown = false;
        let caller: &MetaVarEnv<'tree, D> = env.as_ref();
        let region = |capture: &str| capture_range(caller, capture);
        for id in usage.named_at(range.start, range.end, node.kind_id()) {
            // A sub-rule the binding before left unknown is that binding's verdict.
            unknown |= three && UNKNOWN.replace(false);
            match self.filter.verdict(&table, Some(&usage), id, &region) {
                Some(true) => {}
                Some(false) => continue,
                None => {
                    unknown = true;
                    continue;
                }
            }
            let shadowed_only = {
                let pack = language_pack::pack(table.family);
                pack.scope_redefines_shadowed()
            };
            let shadowed = match self.redefines.as_deref().filter(|_| shadowed_only) {
                None => None,
                Some(redefines) => match Self::shadowed(redefines, &table, &usage, id, &region) {
                    Some(Some(shadowed)) => Some((redefines, shadowed)),
                    Some(None) => continue,
                    None => {
                        unknown = true;
                        continue;
                    }
                },
            };
            let binding = table.binding_of(id);
            let targets = [
                (&self.site, binding.site.node),
                (&self.value, binding.site.value),
                (&self.annotation, binding.site.annotation),
            ];
            let mut trial = Cow::Borrowed(env.as_ref());
            if match_binding_nodes(&node, targets, &mut trial).is_none() {
                continue;
            }
            if let Some(rule) = &self.occurrence
                && match_occurrence(&node, rule, usage.occurrences(id), &mut trial).is_none()
            {
                continue;
            }
            if let Some((redefines, shadowed)) = shadowed {
                let previous = table.binding_of(shadowed);
                let targets = [
                    (&redefines.site, previous.site.node),
                    (&redefines.value, previous.site.value),
                    (&redefines.annotation, previous.site.annotation),
                ];
                if match_binding_nodes(&node, targets, &mut trial).is_none() {
                    continue;
                }
            }
            if let Some(redefines) = self.redefines.as_deref().filter(|_| !shadowed_only) {
                let verdict = Self::redefines_others(
                    redefines, &table, &usage, id, &node, &mut trial, &region,
                );
                match verdict {
                    Some(true) => {}
                    Some(false) => continue,
                    None => {
                        unknown = true;
                        continue;
                    }
                }
            }
            if three {
                UNKNOWN.set(saved);
            }
            if let Cow::Owned(bound) = trial {
                *env = Cow::Owned(bound);
            }
            return Some(node);
        }
        if unknown || saved {
            UNKNOWN.set(true);
        }
        None
    }
}

/// Whether `family` reads the file's flow (`ScopeRules::FLOW`).
fn flow(family: Family) -> bool {
    {
        let pack = language_pack::pack(family);
        pack.scope_flow()
    }
}

impl Binds {
    #[cfg_attr(not(any(test, feature = "test-hooks")), allow(dead_code))]
    pub fn facts<'tree, D: Doc>(
        &self,
        node: Node<'tree, D>,
        env: &MetaVarEnv<'tree, D>,
        facts: &mut Facts<'tree, D>,
        request: BindsRequest,
    ) {
        if !self.name_kinds.contains(&node.kind_id()) {
            return;
        }
        let Some(table) = file_table(
            &node,
            self.language,
            table_reading(self.options.as_deref(), self.python.as_deref()),
        ) else {
            return;
        };
        let Some(usage) = file_usage(&node, &table) else {
            return;
        };
        let range = node.range();
        let region = |capture: &str| capture_range(env, capture);
        if let Some((member, index)) = usage.private_at(range.start, range.end) {
            return self.private_facts(&node, member, index, &region, facts, request);
        }
        let python = self.language == GrammarDialect::Python;
        for id in usage.named_at(range.start, range.end, node.kind_id()) {
            match self.filter.verdict(&table, Some(&usage), id, &region) {
                Some(true) => {}
                Some(false) => continue,
                None => {
                    facts.gate(-1, Target::None);
                    continue;
                }
            }
            let shadowed = match self.redefines.as_deref().filter(|_| python) {
                None => None,
                Some(redefines) => match Self::shadowed(redefines, &table, &usage, id, &region) {
                    Some(Some(shadowed)) => Some((redefines, shadowed)),
                    Some(None) => continue,
                    None => {
                        facts.gate(-1, Target::None);
                        continue;
                    }
                },
            };
            // TypeScript's and PHP's (and Blade's embedded PHP's) other bindings; a PHP binding
            // that overwrites none fails.
            let others = match self.redefines.as_deref().filter(|_| !python) {
                None => None,
                Some(redefines) => match Self::others(redefines, &table, id) {
                    Some(others) => Some((redefines, others)),
                    None if flow(Family::of(self.language)) => continue,
                    None => None,
                },
            };
            let key = facts.gate(1, Target::None);
            let binding = table.binding_of(id);
            binding_node_facts(
                &node,
                [
                    (request.binding.site, slot::SITE, binding.site.node),
                    (request.binding.value, slot::VALUE, binding.site.value),
                    (
                        request.binding.annotation,
                        slot::ANNOTATION,
                        binding.site.annotation,
                    ),
                ],
                key,
                facts,
            );
            if request.binding.occurrence {
                occurrence_facts(&node, usage.occurrences(id), key, facts);
            }
            if let Some((_redefines, shadowed)) = shadowed {
                let previous = table.binding_of(shadowed);
                binding_node_facts(
                    &node,
                    [
                        (
                            request.redefines.is_some_and(|request| request.site),
                            slot::SHADOWED_SITE,
                            previous.site.node,
                        ),
                        (
                            request.redefines.is_some_and(|request| request.value),
                            slot::SHADOWED_SITE + 1,
                            previous.site.value,
                        ),
                        (
                            request.redefines.is_some_and(|request| request.annotation),
                            slot::SHADOWED_SITE + 2,
                            previous.site.annotation,
                        ),
                    ],
                    key,
                    facts,
                );
            }
            if let Some((redefines, (others, incomplete))) = others {
                for (other, admitted) in others {
                    let flag = if admitted {
                        match redefines
                            .filter
                            .verdict(&table, Some(&usage), other, &region)
                        {
                            Some(true) => 1,
                            Some(false) => 0,
                            None => -1,
                        }
                    } else {
                        0
                    };
                    let pos = facts.push(slot::OTHERS, key, flag, Target::None);
                    let previous = table.binding_of(other);
                    binding_node_facts(
                        &node,
                        [
                            (
                                request.redefines.is_some_and(|request| request.site),
                                slot::OTHER_SITE,
                                previous.site.node,
                            ),
                            (
                                request.redefines.is_some_and(|request| request.value),
                                slot::OTHER_SITE + 1,
                                previous.site.value,
                            ),
                            (
                                request.redefines.is_some_and(|request| request.annotation),
                                slot::OTHER_SITE + 2,
                                previous.site.annotation,
                            ),
                        ],
                        key << slot::OTHER_BITS | pos,
                        facts,
                    );
                }
                // A binding PHP's dynamic symbol table may have made, after every known one.
                if incomplete {
                    facts.push(slot::OTHERS, key, -1, Target::None);
                }
            }
        }
    }
}

impl Binds {
    #[cfg_attr(not(any(test, feature = "test-hooks")), allow(dead_code))]
    fn private_facts<'tree, D: Doc>(
        &self,
        node: &Node<'tree, D>,
        member: &PrivateMember,
        index: usize,
        region: Region<'_>,
        facts: &mut Facts<'tree, D>,
        request: BindsRequest,
    ) {
        match self.filter.private_verdict(member, index, region) {
            Some(true) => {}
            Some(false) => return,
            None => {
                facts.gate(-1, Target::None);
                return;
            }
        }
        let key = facts.gate(1, Target::None);
        let declaration = &member.declarations[index];
        binding_node_facts(
            node,
            [
                (request.binding.site, slot::SITE, Some(declaration.site)),
                (request.binding.value, slot::VALUE, declaration.value),
                (
                    request.binding.annotation,
                    slot::ANNOTATION,
                    declaration.annotation,
                ),
            ],
            key,
            facts,
        );
        if request.binding.occurrence {
            occurrence_facts(node, &member.occurrences, key, facts);
        }
        let Some(redefines) = self.redefines.as_deref() else {
            return;
        };
        if redefines.same_scope == Some(false) {
            return;
        }
        let others = (0..member.declarations.len()).filter(|other| {
            if redefines.every {
                *other != index
            } else {
                *other < index
            }
        });
        for other in others {
            let flag = match redefines.filter.private_verdict(member, other, region) {
                Some(true) => 2,
                Some(false) => 0,
                None => -2,
            };
            let pos = facts.push(slot::OTHERS, key, flag, Target::None);
            let declaration = &member.declarations[other];
            binding_node_facts(
                node,
                [
                    (
                        request.redefines.is_some_and(|request| request.site),
                        slot::OTHER_SITE,
                        Some(declaration.site),
                    ),
                    (
                        request.redefines.is_some_and(|request| request.value),
                        slot::OTHER_SITE + 1,
                        declaration.value,
                    ),
                    (
                        request.redefines.is_some_and(|request| request.annotation),
                        slot::OTHER_SITE + 2,
                        declaration.annotation,
                    ),
                ],
                key << slot::OTHER_BITS | pos,
                facts,
            );
        }
    }
}
