//! Python bindings and references, after Ruff's `Checker` visitor.

use super::options::python_builtins;
use super::{
    Access, Binding, BuildError, Builder, Form, Grammar, Import, ImportKind, NodeRef, Origin,
    Reading, Reference, ScopeKind, ScopeTable, Site, VALUE,
};
use crate::code_rule_dsl::identifier::python_name;
use crate::code_rule_dsl::language::GrammarDialect;
use crate::code_rule_dsl::tree::Tree;
use ast_grep_core::{Doc, Node};
use rerail_lang::code_rule_dsl::tape::direct::Syntax;
use std::sync::OnceLock;

mod sweep;
pub mod typedefs;
#[cfg(any(test, feature = "test-hooks"))]
pub use sweep::frame_sizes;

use super::options::PythonTyping;
use typedefs::{
    RootKind, SUBSCRIPT_MEMBERS, SubscriptKind, TYPING_CALLABLES, last_segment, subscript_kind,
    typing as typing_member,
};
pub use typedefs::{TypeRoot, string_type_definitions};

#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) enum Tag {
    #[default]
    Other,
    Identifier,
    Comment,
    FunctionDefinition,
    ClassDefinition,
    Lambda,
    Parameters,
    DefaultParameter,
    TypedParameter,
    TypedDefaultParameter,
    ListSplatPattern,
    DictionarySplatPattern,
    TypeParameter,
    TypeDefault,
    Type,
    ConstrainedType,
    SplatType,
    GenericType,
    TypeAliasStatement,
    Assignment,
    AugmentedAssignment,
    ForStatement,
    NamedExpression,
    Comprehension,
    ForInClause,
    AsPattern,
    AsPatternTarget,
    ImportStatement,
    ImportFromStatement,
    FutureImportStatement,
    DottedName,
    AliasedImport,
    RelativeImport,
    GlobalStatement,
    NonlocalStatement,
    Attribute,
    KeywordArgument,
    CaseClause,
    CasePattern,
    ClassPattern,
    KeywordPattern,
    SplatPattern,
    DictPattern,
    /// Target shapes that only group other targets.
    TargetGroup,
    ConditionalExpression,
    /// Statements and clauses whose bodies may hold a `global` statement of the same function.
    Compound,
    /// Compound statements and clauses that open Ruff branches, or decide whether a `del` is
    /// conditional; their bodies may hold `global` statements too.
    If,
    Elif,
    Else,
    Try,
    Except,
    Finally,
    With,
    While,
    Match,
    Delete,
    WildcardImport,
    /// String literals, whose scope a string type definition is read in.
    String,
    Call,
    Subscript,
}

fn tag(name: &str) -> Tag {
    match name {
        "identifier" => Tag::Identifier,
        "comment" => Tag::Comment,
        "function_definition" => Tag::FunctionDefinition,
        "class_definition" => Tag::ClassDefinition,
        "lambda" => Tag::Lambda,
        "parameters" | "lambda_parameters" => Tag::Parameters,
        "default_parameter" => Tag::DefaultParameter,
        "typed_parameter" => Tag::TypedParameter,
        "typed_default_parameter" => Tag::TypedDefaultParameter,
        "list_splat_pattern" | "list_splat" => Tag::ListSplatPattern,
        "dictionary_splat_pattern" => Tag::DictionarySplatPattern,
        "type_parameter" => Tag::TypeParameter,
        "type_default" => Tag::TypeDefault,
        "type" => Tag::Type,
        "constrained_type" => Tag::ConstrainedType,
        "splat_type" => Tag::SplatType,
        "generic_type" => Tag::GenericType,
        "type_alias_statement" => Tag::TypeAliasStatement,
        "assignment" => Tag::Assignment,
        "augmented_assignment" => Tag::AugmentedAssignment,
        "for_statement" => Tag::ForStatement,
        "named_expression" => Tag::NamedExpression,
        "list_comprehension"
        | "set_comprehension"
        | "dictionary_comprehension"
        | "generator_expression" => Tag::Comprehension,
        "for_in_clause" => Tag::ForInClause,
        "as_pattern" => Tag::AsPattern,
        "as_pattern_target" => Tag::AsPatternTarget,
        "import_statement" => Tag::ImportStatement,
        "import_from_statement" => Tag::ImportFromStatement,
        "future_import_statement" => Tag::FutureImportStatement,
        "dotted_name" => Tag::DottedName,
        "aliased_import" => Tag::AliasedImport,
        "relative_import" => Tag::RelativeImport,
        "global_statement" => Tag::GlobalStatement,
        "nonlocal_statement" => Tag::NonlocalStatement,
        "attribute" => Tag::Attribute,
        "keyword_argument" => Tag::KeywordArgument,
        "case_clause" => Tag::CaseClause,
        "case_pattern" | "union_pattern" | "list_pattern" | "tuple_pattern" => Tag::CasePattern,
        "class_pattern" => Tag::ClassPattern,
        "keyword_pattern" => Tag::KeywordPattern,
        "splat_pattern" => Tag::SplatPattern,
        "dict_pattern" => Tag::DictPattern,
        "pattern_list" | "tuple" | "list" | "expression_list" | "parenthesized_expression" => {
            Tag::TargetGroup
        }
        "conditional_expression" => Tag::ConditionalExpression,
        "block" | "decorated_definition" => Tag::Compound,
        "if_statement" => Tag::If,
        "elif_clause" => Tag::Elif,
        "else_clause" => Tag::Else,
        "try_statement" => Tag::Try,
        "except_clause" | "except_group_clause" => Tag::Except,
        "finally_clause" => Tag::Finally,
        "with_statement" => Tag::With,
        "while_statement" => Tag::While,
        "match_statement" => Tag::Match,
        "delete_statement" => Tag::Delete,
        "wildcard_import" => Tag::WildcardImport,
        "string" | "concatenated_string" => Tag::String,
        "call" => Tag::Call,
        "subscript" => Tag::Subscript,
        _ => Tag::Other,
    }
}

pub(crate) struct Fields {
    pub(crate) name: u16,
    pub(crate) alias: u16,
    pub(crate) left: u16,
    pub(crate) right: u16,
    pub(crate) value: u16,
    pub(crate) body: u16,
    pub(crate) parameters: u16,
    pub(crate) type_parameters: u16,
    pub(crate) return_type: u16,
    pub(crate) superclasses: u16,
    pub(crate) ty: u16,
    pub(crate) object: u16,
    pub(crate) alternative: u16,
    pub(crate) module_name: u16,
    pub(crate) condition: u16,
    pub(crate) consequence: u16,
    pub(crate) attribute: u16,
    pub(crate) function: u16,
}

struct Python {
    grammar: Grammar<Tag>,
    fields: Fields,
}

/// `node`'s kind as the scope visit tags it: one tag per kind it reads (`tag`).
pub(crate) fn tag_of<'r, S: Syntax<'r>>(node: &S) -> Tag {
    python().grammar.tag_of(node.kind_id())
}

fn python() -> &'static Python {
    static PYTHON: OnceLock<Python> = OnceLock::new();
    PYTHON.get_or_init(|| {
        let grammar = Grammar::new(GrammarDialect::Python, tag);
        let fields = Fields {
            name: grammar.field("name"),
            attribute: grammar.field("attribute"),
            function: grammar.field("function"),
            alias: grammar.field("alias"),
            left: grammar.field("left"),
            right: grammar.field("right"),
            value: grammar.field("value"),
            body: grammar.field("body"),
            parameters: grammar.field("parameters"),
            type_parameters: grammar.field("type_parameters"),
            return_type: grammar.field("return_type"),
            superclasses: grammar.field("superclasses"),
            ty: grammar.field("type"),
            object: grammar.field("object"),
            alternative: grammar.field("alternative"),
            module_name: grammar.field("module_name"),
            condition: grammar.field("condition"),
            consequence: grammar.field("consequence"),
        };
        Python { grammar, fields }
    })
}

type Visit = Result<(), BuildError>;

/// The name a Python identifier node (or a dotted name's part, an attribute) denotes.
/// An ASCII document's names are NFKC already (V3).
pub(crate) fn identifier<'r, S: Syntax<'r>>(node: &S) -> std::borrow::Cow<'r, str> {
    if node.ascii() {
        node.text()
    } else {
        python_name(node.text())
    }
}

pub(crate) fn fields() -> &'static Fields {
    &python().fields
}

pub(crate) fn field<'r, S: Syntax<'r>>(node: &S, id: u16) -> Option<S> {
    if id == 0 {
        None
    } else {
        node.child_by_field_id(id)
    }
}

fn same<'r, S: Syntax<'r>>(left: &S, right: Option<&S>) -> bool {
    right.is_some_and(|right| right.node_id() == left.node_id())
}

/// Builds a Python file's table: Ruff's visit of the module, then its string type definitions.
pub(crate) fn visit<'r, S: Syntax<'r>>(builder: &mut Builder, root: &S, reading: Reading) -> Visit {
    visit_with(
        builder,
        root,
        reading,
        &mut crate::code_rule_dsl::scope::sweep::Nothing::default(),
    )
}

/// `visit`, `extra`'s handlers on the same sweep (Python's summary: `CallRules::summarize`).
pub(crate) fn visit_with<
    'r,
    S: Syntax<'r>,
    H: crate::code_rule_dsl::scope::sweep::Sweep<'r, S, Error = BuildError>,
>(
    builder: &mut Builder,
    root: &S,
    reading: Reading,
    extra: &mut H,
) -> Visit {
    sweep::sweep_module(builder, root, reading, extra)?;
    builder.table.sort_references();
    string_type_definitions(builder, root, reading)
}

/// Orders each name's bindings as Ruff adds them: the body in order, then what function bodies
/// bind into the scope (`nonlocal`, placeholders). Marks what a nested `nonlocal` rebinds.
pub(crate) fn finish<'r, S: Syntax<'r>>(table: &mut ScopeTable, root: &S) {
    for bindings in table.bindings.every_mut() {
        bindings.sort_by_key(|binding| (binding.deferred, binding.offset));
    }
    if table
        .references
        .iter()
        .any(|reference| reference.access == Access::Nonlocal)
    {
        table.mark_rebound(&root.text(), root.range().start);
    }
}

struct Visitor<'b, 'd> {
    builder: &'b mut Builder<'d>,
    py: &'static Python,
    future_annotations: bool,
    /// A `.pyi` stub, which Ruff reads typing-aware: see `typing_aware`.
    stub: bool,
    /// The target version's minor, for a stub's builtins and TypedDict's keyword fields.
    minor: u8,
    /// Names nested functions and classes declare `global`, settled after the module.
    deferred_globals: Vec<String>,
    /// The end of the `except` handler whose name is being bound.
    until: Option<usize>,
    /// Inside a `Literal[...]` slice, where Ruff defers nothing (`in_typing_literal`).
    in_literal: bool,
    /// Inside a subscript that is assigned or deleted, which Ruff walks without reading it as a
    /// typing subscript (`in_subscript`).
    store_subscript: bool,
}

impl<'b, 'd> Visitor<'b, 'd> {
    fn new(builder: &'b mut Builder<'d>, reading: Reading) -> Self {
        Self {
            builder,
            py: python(),
            future_annotations: reading.deferred_annotations || reading.stub,
            stub: reading.stub,
            minor: reading.target_minor(),
            deferred_globals: Vec::new(),
            until: None,
            in_literal: false,
            store_subscript: false,
        }
    }
}

impl Visitor<'_, '_> {
    fn tag<'r, S: Syntax<'r>>(&self, node: &S) -> Tag {
        self.py.grammar.tag_of(node.kind_id())
    }

    /// Binds `name` where an assignment in the current scope lands: the nearest enclosing function
    /// for a `nonlocal` name, else the current scope (a `global` name too, as in Ruff).
    fn bind_here<'r, S: Syntax<'r>>(
        &mut self,
        name: &S,
        offset: usize,
        import: Option<Import>,
        site: Site,
    ) {
        self.bind_in(self.builder.current, name, offset, import, site);
    }

    fn bind_in<'r, S: Syntax<'r>>(
        &mut self,
        scope: u32,
        name: &S,
        offset: usize,
        import: Option<Import>,
        site: Site,
    ) {
        let text = identifier(name);
        let binding = self.binding(offset, import, site, NodeRef::of(name));
        self.bind_name(scope, &text, binding);
    }

    /// A binding made here, named by the node `name`.
    fn binding(&self, offset: usize, import: Option<Import>, site: Site, name: NodeRef) -> Binding {
        Binding {
            import,
            until: self.until,
            name: Some(name),
            branch: self.builder.branch,
            ..Binding::new(offset, VALUE, site)
        }
    }

    /// A bare annotation `x: T` (Ruff's `Annotation` binding, which does not count as assigned):
    /// added only where its scope binds no such name yet, a `nonlocal` declaration included
    /// (Ruff then keeps it as a delayed annotation, outside the scope).
    fn annotate<'r, S: Syntax<'r>>(&mut self, statement: &S, name: &S) {
        let scope = self.builder.current;
        let text = identifier(name);
        let offset = statement.range().end;
        let declared = self.builder.scope(scope);
        if declared.nonlocals.contains(text.as_ref())
            || self
                .builder
                .table
                .bindings
                .of(scope, text.as_ref())
                .is_some_and(|bindings| {
                    bindings
                        .iter()
                        .any(|earlier| !earlier.deferred && earlier.offset <= offset)
                })
        {
            return;
        }
        let site = Site {
            annotation: field(statement, fields().ty).as_ref().map(annotation_ref),
            ..site(Form::Annotation, statement)
        };
        let binding = self.binding(offset, None, site, NodeRef::of(name));
        self.bind_name(scope, &text, binding);
    }

    /// Records a module-level `__all__ =`, `+=` or `: T =` (Ruff's `in_dunder_all_assignment`).
    /// Of a chained `a = b = v`, only the first target counts.
    fn dunder_all<'r, S: Syntax<'r>>(&mut self, node: &S) {
        if self.builder.current == 0
            && field(node, fields().right).is_some()
            && node
                .parent()
                .is_none_or(|parent| parent.kind() != "assignment")
            && field(node, fields().left).is_some_and(|left| {
                self.tag(&left) == Tag::Identifier && identifier(&left) == "__all__"
            })
        {
            self.builder.table.dunder_all.push(NodeRef::of(node));
        }
    }

    /// Where `x = v` (or `x: T = v`) binds `left`: the value is the innermost right-hand side
    /// (`a = b = v` gives both `v`), for a plain name (Ruff's `find_binding_value`; unpacked
    /// targets take their element, see `unpack`).
    fn assignment_site<'r, S: Syntax<'r>>(&self, node: &S, left: &S) -> Site {
        let fields = fields();
        let value = innermost_value(node);
        // `(x) = v` is a plain name; tree-sitter reads the parentheses as a tuple pattern.
        let mut target = left.clone();
        while matches!(
            target.kind().as_ref(),
            "parenthesized_expression" | "tuple_pattern"
        ) && !target.children().any(|child| child.kind() == ",")
        {
            match target
                .named()
                .filter(|child| self.tag(child) != Tag::Comment)
                .collect::<Vec<_>>()
                .as_slice()
            {
                [inner] => target = inner.clone(),
                _ => break,
            }
        }
        let plain = self.tag(&target) == Tag::Identifier;
        let annotation = field(node, fields.ty);
        Site {
            form: if annotation.is_some() {
                Form::Annotated
            } else {
                Form::Assignment
            },
            node: Some(NodeRef::of(node)),
            value: value.filter(|_| plain).map(|value| NodeRef::of(&value)),
            annotation: annotation.as_ref().map(annotation_ref),
        }
    }

    fn bind_name(&mut self, scope: u32, text: &str, binding: Binding) {
        let declared = self.builder.scope(scope);
        let (target, redirected) = if declared.nonlocals.contains(text) {
            let mut outer = declared.parent;
            while let Some(index) = outer {
                let kind = self.builder.scope(index).kind;
                if matches!(kind, ScopeKind::Function | ScopeKind::Lambda) {
                    break;
                }
                outer = self.builder.scope(index).parent;
            }
            (outer.unwrap_or(scope), outer.is_some())
        } else {
            (scope, false)
        };
        // A name its scope declares `global` stays marked (Ruff copies the flag down the chain).
        let global = self
            .builder
            .table
            .bindings
            .of(scope, text)
            .is_some_and(|bindings| {
                bindings.iter().any(|earlier| {
                    earlier.origin == Origin::Global && earlier.offset <= binding.offset
                })
            });
        // A method's `nonlocal __class__` names the class cell (Ruff's `DunderClassCell` scope
        // binds it): the binding is `nonlocal`, though no enclosing function holds it.
        let cell = !redirected
            && text == "__class__"
            && declared.nonlocals.contains(text)
            && self.encloses_cell(scope);
        let outer = binding.outer || redirected || global || cell;
        self.builder.bind(
            target,
            text,
            Binding {
                deferred: binding.deferred || redirected,
                outer,
                ..binding
            },
        );
    }

    /// Whether `scope` is a method: a function whose scope is a class body's, type parameters
    /// aside, so Python gives it a `__class__` cell.
    fn encloses_cell(&self, scope: u32) -> bool {
        if self.builder.scope(scope).kind != ScopeKind::Function {
            return false;
        }
        let mut parent = self.builder.scope(scope).parent;
        while let Some(index) =
            parent.filter(|index| self.builder.scope(*index).kind == ScopeKind::TypeParams)
        {
            parent = self.builder.scope(index).parent;
        }
        parent.is_some_and(|index| self.builder.scope(index).kind == ScopeKind::Class)
    }

    /// Whether a function or lambda body lies between `inner` and its ancestor `outer`: bindings
    /// made there are visited after the enclosing body.
    fn crosses_function(&self, inner: u32, outer: u32) -> bool {
        let mut current = Some(inner);
        while let Some(index) = current.filter(|index| *index != outer) {
            let scope = self.builder.scope(index);
            if matches!(scope.kind, ScopeKind::Function | ScopeKind::Lambda) {
                return true;
            }
            current = scope.parent;
        }
        false
    }

    /// Parameter names of a `parameters` or `lambda_parameters` node, bound at `offset`.
    fn bind_parameters<'r, S: Syntax<'r>>(&mut self, parameters: &S, offset: usize) {
        let fields = fields();
        for parameter in parameters.named() {
            let name = match self.tag(&parameter) {
                Tag::Identifier => Some(parameter.clone()),
                Tag::DefaultParameter | Tag::TypedDefaultParameter => {
                    field(&parameter, fields.name)
                }
                Tag::TypedParameter => {
                    let ty = field(&parameter, fields.ty);
                    parameter.named().find(|child| !same(child, ty.as_ref()))
                }
                Tag::ListSplatPattern | Tag::DictionarySplatPattern => Some(parameter.clone()),
                _ => None,
            };
            let Some(name) = name else { continue };
            let name = if matches!(
                self.tag(&name),
                Tag::ListSplatPattern | Tag::DictionarySplatPattern
            ) {
                name.named().next()
            } else {
                Some(name)
            };
            let Some(name) = name else { continue };
            if self.tag(&name) == Tag::Identifier {
                let annotation = match self.tag(&parameter) {
                    Tag::TypedParameter | Tag::TypedDefaultParameter => {
                        field(&parameter, fields.ty)
                    }
                    _ => None,
                };
                let site = Site {
                    annotation: annotation.as_ref().map(annotation_ref),
                    ..site(Form::Parameter, &parameter)
                };
                self.bind_here(&name, offset, None, site);
            }
        }
    }

    /// Ruff's typing settings the table is read under.
    fn settings(&self) -> Option<&'static PythonTyping> {
        self.builder.table.reading.typing
    }

    /// Whether this node is read typing-aware, as Ruff reads a stub (`future_annotations_or_stub`
    /// with `is_stub`): a type definition outside an annotation is read after the module. Not
    /// inside what is read after the module already, nor inside a `Literal[...]` slice.
    fn typing_aware(&self) -> bool {
        self.stub && !self.builder.deferring && !self.in_literal
    }

    /// The qualified name `node` denotes where it is read (Ruff's `resolve_qualified_name`): a name
    /// or an attribute chain on one whose head resolves to an import, or an unshadowed builtin of
    /// the target version (`["", name, ...]`).
    fn qualified<'r, S: Syntax<'r>>(&self, node: &S) -> Option<Vec<String>> {
        const WRAPPERS: &[&str] = &["parenthesized_expression", "type"];
        let mut tail = Vec::new();
        let mut head = unparenthesized(node, WRAPPERS);
        while self.tag(&head) == Tag::Attribute {
            tail.push(identifier(&head.field("attribute")?).into_owned());
            head = unparenthesized(&head.field("object")?, WRAPPERS);
        }
        if self.tag(&head) != Tag::Identifier {
            return None;
        }
        tail.reverse();
        let name = identifier(&head);
        let range = head.range();
        let reference = Reference {
            start: range.start,
            end: range.end,
            scope: self.builder.current,
            spaces: VALUE,
            at: self.builder.position.unwrap_or(range.start),
            deferred: self.builder.deferring,
            forward: self.builder.forwarding,
            type_scope: self.builder.typing,
            write: false,
            mutates: false,
            access: Access::Load,
            name: super::NO_NAME,
        };
        match self.builder.table.resolve(&reference, &name) {
            Some(binding) if binding.shadows() => {
                let module = self.builder.module.as_ref();
                let qualified = match binding.import.as_ref()? {
                    Import::Qualified(qualified) => qualified.to_string(),
                    Import::Relative { level, rest } => module?.relative(*level, rest, &[])?,
                    Import::Definition => module?.definition(&name, &[])?,
                };
                Some(
                    qualified
                        .split('.')
                        .map(str::to_owned)
                        .chain(tail)
                        .collect(),
                )
            }
            _ => python_builtins()
                .get(&self.minor)
                .is_some_and(|builtins| builtins.contains(name.as_ref()))
                .then(|| {
                    std::iter::once(String::new())
                        .chain(std::iter::once(name.into_owned()))
                        .chain(tail)
                        .collect()
                }),
        }
    }

    /// Whether `head` is a name an import bound so far to a member `members` holds under another
    /// name (`from typing import List as L`).
    fn imports_member<'r, S: Syntax<'r>>(&self, head: &S, members: &dyn Fn(&str) -> bool) -> bool {
        if self.tag(head) != Tag::Identifier {
            return false;
        }
        let text = identifier(head);
        [self.builder.current, 0].iter().any(|scope| {
            self.builder
                .table
                .bindings
                .of(*scope, text.as_ref())
                .is_some_and(|bindings| {
                    bindings.iter().any(|binding| match &binding.import {
                        Some(Import::Qualified(qualified)) => {
                            qualified.rsplit('.').next().is_some_and(members)
                        }
                        _ => false,
                    })
                })
        })
    }

    /// Records a type definition: an annotation, a type alias's value, a type parameter's bound.
    fn definition<'r, S: Syntax<'r>>(&mut self, node: &S) {
        self.builder.type_roots.push(TypeRoot {
            node: NodeRef::of(node),
            kind: RootKind::Definition,
        });
    }

    fn declare(&mut self, name: &str, offset: usize, deferred: bool) {
        let binding = Binding {
            deferred,
            origin: Origin::Declared,
            ..Binding::new(offset, VALUE, Site::IMPLICIT)
        };
        self.builder.bind(0, name, binding);
    }

    fn dotted<'r, S: Syntax<'r>>(&self, node: &S) -> String {
        node.named()
            .map(|part| identifier(&part).into_owned())
            .collect::<Vec<_>>()
            .join(".")
    }

    /// Records that Ruff's traversal sees `module` imported at `statement` (`add_module`): at the
    /// depth of the function bodies around it.
    fn seen<'r, S: Syntax<'r>>(&mut self, statement: &S, module: &str) {
        let mut depth = 0;
        let mut current = Some(self.builder.current);
        while let Some(index) = current {
            let scope = self.builder.scope(index);
            depth += u32::from(scope.kind == ScopeKind::Function);
            current = scope.parent;
        }
        self.builder.table.module_imports.push(super::ModuleImport {
            module: module.into(),
            depth,
            offset: statement.range().start,
        });
    }

    /// `import a.b` binds `a` (to `a`); `import a.b as c` binds `c` to `a.b`.
    fn import<'r, S: Syntax<'r>>(&mut self, node: &S) {
        let offset = node.range().end;
        let fields = fields();
        for item in node.named() {
            let module = match self.tag(&item) {
                Tag::DottedName => Some(item.clone()),
                Tag::AliasedImport => field(&item, fields.name),
                _ => None,
            };
            if let Some(head) = module.as_ref().and_then(|module| module.named().next()) {
                self.seen(node, &identifier(&head));
            }
            match self.tag(&item) {
                Tag::DottedName => {
                    if let Some(head) = item.named().next() {
                        let text = identifier(&head);
                        let import = Import::Qualified(text.as_ref().into());
                        let site = site(Form::Import, &item);
                        let dotted = self.dotted(&item);
                        let submodule = dotted != text;
                        let binding = Binding {
                            submodule: submodule.then(|| dotted.into()),
                            import_kind: Some(if submodule {
                                ImportKind::Submodule
                            } else {
                                ImportKind::Module
                            }),
                            ..self.binding(offset, Some(import), site, NodeRef::of(&item))
                        };
                        self.bind_name(self.builder.current, &text, binding);
                    }
                }
                Tag::AliasedImport => {
                    if let (Some(name), Some(alias)) =
                        (field(&item, fields.name), field(&item, fields.alias))
                    {
                        let dotted = self.dotted(&name);
                        let binding = Binding {
                            explicit_export: dotted == identifier(&alias),
                            import_kind: Some(ImportKind::Module),
                            ..self.binding(
                                offset,
                                Some(Import::Qualified(dotted.into())),
                                site(Form::Import, &item),
                                NodeRef::of(&alias),
                            )
                        };
                        self.bind_name(self.builder.current, &identifier(&alias), binding);
                    }
                }
                _ => {}
            }
        }
    }

    /// `from m import x as y` binds `y` to `m.x`. A relative module binds without a qualified name;
    /// `*` binds nothing (Ruff: star imports never shadow).
    fn import_from<'r, S: Syntax<'r>>(&mut self, node: &S) {
        let offset = node.range().end;
        let fields = fields();
        let module_node = field(node, fields.module_name);
        let module = match &module_node {
            Some(module) if self.tag(module) == Tag::DottedName => Some(self.dotted(module)),
            Some(_) => None,
            None => Some("__future__".to_owned()),
        };
        // Ruff marks only an absolute import's module seen.
        if let Some(head) = module
            .as_deref()
            .and_then(|module| module.split('.').next())
        {
            self.seen(node, head);
        }
        // `from ..a.b import c`: the level is the prefix's dots, `a.b` the module after them.
        let relative = module_node
            .as_ref()
            .filter(|_| module.is_none())
            .map(|node| {
                let text = node.text();
                let prefix = text.chars().take_while(|c| *c == '.' || c.is_whitespace());
                let level = prefix.filter(|c| *c == '.').count();
                let after = node
                    .named()
                    .find(|part| self.tag(part) == Tag::DottedName)
                    .map(|part| self.dotted(&part));
                (level, after)
            });
        let qualified = |name: &str| match (&module, &relative) {
            (Some(module), _) => Import::Qualified(format!("{module}.{name}").into()),
            (None, Some((level, Some(after)))) => Import::Relative {
                level: *level,
                rest: format!("{after}.{name}").into(),
            },
            (None, Some((level, None))) => Import::Relative {
                level: *level,
                rest: name.into(),
            },
            (None, None) => Import::Relative {
                level: usize::MAX,
                rest: name.into(),
            },
        };
        let member = if module.as_deref() == Some("__future__") {
            ImportKind::Future
        } else {
            ImportKind::Member
        };
        for item in node.named() {
            if same(&item, module_node.as_ref()) {
                continue;
            }
            match self.tag(&item) {
                Tag::DottedName => {
                    let name = self.dotted(&item);
                    if module.as_deref() == Some("__future__") && name == "annotations" {
                        self.future_annotations = true;
                    }
                    let import = qualified(&name);
                    let site = site(Form::Import, &item);
                    let binding = Binding {
                        import_kind: Some(member),
                        ..self.binding(offset, Some(import), site, NodeRef::of(&item))
                    };
                    self.bind_name(self.builder.current, &name, binding);
                }
                Tag::AliasedImport => {
                    if let (Some(name), Some(alias)) =
                        (field(&item, fields.name), field(&item, fields.alias))
                    {
                        let dotted = self.dotted(&name);
                        let binding = Binding {
                            explicit_export: dotted == identifier(&alias),
                            import_kind: Some(member),
                            ..self.binding(
                                offset,
                                Some(qualified(&dotted)),
                                site(Form::Import, &item),
                                NodeRef::of(&alias),
                            )
                        };
                        self.bind_name(self.builder.current, &identifier(&alias), binding);
                    }
                }
                // Ruff: star imports bind nothing, but a later unresolved name may come from one.
                Tag::WildcardImport => {
                    let current = self.builder.current as usize;
                    self.builder.table.scopes[current].stars.push(offset);
                }
                _ => {}
            }
        }
    }

    /// A capture binds at its pattern: the case, `as`, splat or keyword pattern around the name.
    fn capture<'r, S: Syntax<'r>>(&mut self, name: &S, offset: usize) {
        if identifier(name) != "_" {
            let pattern = name.parent().unwrap_or_else(|| name.clone());
            self.bind_here(name, offset, None, site(Form::Match, &pattern));
        }
    }
}

/// The innermost right-hand side of an assignment (`v` in `a = b = v`).
fn innermost_value<'r, S: Syntax<'r>>(node: &S) -> Option<S> {
    let right = fields().right;
    let mut value = field(node, right)?;
    while value.kind() == "assignment" {
        value = field(&value, right)?;
    }
    Some(value)
}

/// The named children of a node, comments aside.
fn elements<'r, S: Syntax<'r>>(node: &S) -> Vec<S> {
    node.named()
        .filter(|child| child.kind() != "comment")
        .collect()
}

/// What a pair of parentheses around one element holds: `(x)` as a target (tree-sitter reads it
/// as a tuple pattern without a comma) or an expression.
pub(super) fn unparenthesized<'r, S: Syntax<'r>>(node: &S, kinds: &[&str]) -> S {
    let mut node = node.clone();
    while kinds.contains(&node.kind().as_ref()) && !node.children().any(|child| child.kind() == ",")
    {
        match elements(&node).as_slice() {
            [inner] => node = inner.clone(),
            _ => break,
        }
    }
    node
}

/// Pairs the names of an unpacking target with the elements of a tuple or list display, as
/// Ruff's `find_binding_value` does (nested displays too), where Python binds that element: the
/// arities agree, or the element comes before a starred target (and, with arities that agree,
/// after it). A starred value hides every position from its own on; a set's order is unknown.
fn unpack<'r, S: Syntax<'r>>(target: &S, value: &S, out: &mut Vec<(usize, NodeRef)>) {
    let target = unparenthesized(target, &["parenthesized_expression", "tuple_pattern"]);
    let value = unparenthesized(value, &["parenthesized_expression"]);
    if target.kind() == "identifier" {
        out.push((target.range().start, NodeRef::of(&value)));
        return;
    }
    let groups = [
        "pattern_list",
        "tuple_pattern",
        "list_pattern",
        "tuple",
        "list",
    ];
    let displays = ["expression_list", "tuple", "list"];
    if !groups.contains(&target.kind().as_ref()) || !displays.contains(&value.kind().as_ref()) {
        return;
    }
    let (targets, values) = (elements(&target), elements(&value));
    let starred = |node: &S, kinds: &[&str]| kinds.contains(&node.kind().as_ref());
    let star_target = targets
        .iter()
        .position(|node| starred(node, &["list_splat_pattern", "list_splat"]));
    let star_value = values
        .iter()
        .position(|node| starred(node, &["list_splat", "parenthesized_list_splat"]));
    let aligned = targets.len() == values.len();
    if star_target.is_none() && star_value.is_none() && !aligned {
        return;
    }
    for (index, target) in targets.iter().enumerate() {
        let hidden = star_value.is_some_and(|star| index >= star)
            || star_target.is_some_and(|star| index == star || (index > star && !aligned));
        if let (false, Some(value)) = (hidden, values.get(index)) {
            unpack(target, value, out);
        }
    }
}

/// A binding site with no value or annotation.
fn site<'r, S: Syntax<'r>>(form: Form, node: &S) -> Site {
    Site {
        form,
        node: Some(NodeRef::of(node)),
        value: None,
        annotation: None,
    }
}

/// An annotation's expression, without the `type` node around it.
fn annotation_ref<'r, S: Syntax<'r>>(annotation: &S) -> NodeRef {
    let mut inner = annotation.named().filter(|child| child.kind() != "comment");
    match (inner.next(), inner.next()) {
        (Some(expression), None) if annotation.kind() == "type" => NodeRef::of(&expression),
        _ => NodeRef::of(annotation),
    }
}

/// Whether a `del` is conditional, so Ruff adds no `Deletion` for it: inside an `if`, `while` or
/// `match` anywhere above it, an `except` handler of its own function or class, or the `else` of
/// a loop or `try` (Ruff's `on_conditional_branch`, `in_exception_handler`, `in_orelse`).
fn conditional_delete<'r, S: Syntax<'r>>(statement: &S) -> bool {
    let mut own_body = true;
    for ancestor in statement.ancestors() {
        match ancestor.kind().as_ref() {
            "if_statement" | "while_statement" | "match_statement" => return true,
            "except_clause" | "except_group_clause" if own_body => return true,
            "else_clause"
                if ancestor.parent().is_some_and(|parent| {
                    matches!(
                        parent.kind().as_ref(),
                        "for_statement" | "while_statement" | "try_statement"
                    )
                }) =>
            {
                return true;
            }
            "function_definition" | "class_definition" => own_body = false,
            _ => {}
        }
    }
    false
}

/// `typing`'s callables whose arguments Ruff reads as type definitions (`typing::Callable`).
#[derive(Clone, Copy)]
enum Callable {
    Cast,
    TypeForm,
    NewType,
    TypeVar,
    TypeAliasType,
    NamedTuple,
    TypedDict,
    MypyExtension,
}

fn typing_callable(name: &[String], settings: Option<&PythonTyping>) -> Option<Callable> {
    let callables = [
        ("cast", Callable::Cast),
        ("TypeForm", Callable::TypeForm),
        ("NewType", Callable::NewType),
        ("TypeVar", Callable::TypeVar),
        ("TypeAliasType", Callable::TypeAliasType),
        ("NamedTuple", Callable::NamedTuple),
        ("TypedDict", Callable::TypedDict),
    ];
    if let Some((_, callable)) = callables
        .iter()
        .find(|(member, _)| typing_member(name, member, settings))
    {
        return Some(*callable);
    }
    match name {
        [module, member]
            if module == "mypy_extensions"
                && matches!(
                    member.as_str(),
                    "Arg" | "DefaultArg" | "NamedArg" | "DefaultNamedArg" | "VarArg" | "KwArg"
                ) =>
        {
            Some(Callable::MypyExtension)
        }
        _ => None,
    }
}

/// A call argument's keyword: `name=value` or, with no name, `**value`. `None` for a positional or
/// starred argument.
fn keyword_argument<'r, S: Syntax<'r>>(item: &S) -> Option<(Option<String>, S)> {
    match item.kind().as_ref() {
        "keyword_argument" => Some((
            item.field("name")
                .map(|name| identifier(&name).into_owned()),
            item.field("value")?,
        )),
        "dictionary_splat" => Some((None, item.named().find(|inner| inner.kind() != "comment")?)),
        _ => None,
    }
}
