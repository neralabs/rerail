//! Python's scope table, built by one sweep of the module in node order (design "Reference Graph in One Sweep"):
//! Ruff's `Checker` visit expressed as handlers on `scope::sweep`, beside which other jobs' handlers run (the
//! summary's `Recorder`: `visit_with`).
//!
//! Ruff reads chosen children in its own order (an assignment's value before its targets, a function's defaults and
//! annotations before its body). The sweep reads every node once, in order: what Ruff does on reaching a node is done
//! when the node opens (its tag's handler), what it does after its children when the node's subtree closes (a
//! definition's name bound in the outer scope, its `global` placeholders, a statement's target bindings), and the
//! state Ruff holds around a child (its scope, branch, deferral, typing, position, `until`, `in_literal`,
//! `store_subscript`) is the child's frame. A child's role is decided by its parent: by a mark on its id, made when
//! the parent opened (the handlers look into the parent's fields), or by the parent's frame when it comes, where the
//! decision depends on what came before it (a branch's number, the function scope opening at the body, a stub's typing
//! call once its callee is read).
//!
//! Bindings carry their offsets, so the order they are made in does not change what they mean; where Ruff makes a
//! statement's bindings after reading its value (an assignment's, a `for`'s, a comprehension clause's, an `as`
//! target's), the sweep collects them as the targets pass and makes them where Ruff does, so the table's reads of
//! itself as it is built (a bare annotation, a `global` mark, `nonlocal` redirection, `imports_member`, a stub's
//! `qualified`) see what Ruff's see. A comprehension's scope, and a PEP 695 function's type-parameter scope, are
//! numbered before the scopes of a first iterable's or a default's lambdas.

use super::*;
use crate::code_rule_dsl::scope::sweep::{Pair, Sweep, sweep};
use rustc_hash::FxHashMap as HashMap;

/// What the visit held while it read a node.
#[derive(Clone, Copy)]
struct State {
    scope: u32,
    branch: u32,
    position: Option<usize>,
    deferring: bool,
    forwarding: bool,
    typing: bool,
    in_literal: bool,
    store_subscript: bool,
    until: Option<usize>,
}

/// How a node is read, as its parent decided.
#[derive(Clone, Copy)]
enum Role {
    /// Nothing of the table's; its children are read as marked, or not at all.
    Inert,
    /// Evaluated where it is (Ruff's `visit_expr`, `visit_stmt`).
    Visit,
    /// An assignment target; a name binds when its statement's bindings are made (`pending`).
    Targets { offset: usize, site: Site, pending: u32 },
    /// A `del` target.
    Delete { conditional: bool, site: Site },
    /// A `case` pattern.
    Case { offset: usize },
    /// A name a `case` pattern captures (`Visitor::capture`).
    Capture { offset: usize },
    /// A display whose values are types.
    DictValues { splat_is_type: bool },
    /// `NamedTuple`'s fields.
    NamedTupleFields,
    /// A PEP 695 type parameter list of the node `owner` (spanning `start..end`).
    TypeParams { owner: usize, start: usize, end: usize },
    /// A comprehension's `for` clause, whose targets bind when it ends.
    ComprehensionFor { pending: u32 },
}

/// What a mark changes of the state its node is read in.
#[derive(Clone, Copy, Default)]
struct Change {
    /// Read after the module (Ruff's deferred visits).
    lazily: bool,
    /// In a definition's type scope.
    typing: bool,
    /// An annotation: a type definition, read after the module under `from __future__ import
    /// annotations`.
    annotation: bool,
    /// Inside a `Literal[...]` slice.
    literal: bool,
    /// Read after the source at this offset.
    after: Option<usize>,
    scope: Option<u32>,
    store_subscript: bool,
    until: Option<usize>,
    /// A type definition (`Visitor::definition`).
    definition: bool,
}

struct Mark {
    role: Role,
    change: Change,
}

/// A function, class or lambda: its scopes and parameters.
struct Def<S> {
    tag: Tag,
    /// The definition's node id and span.
    owner: usize,
    range: std::ops::Range<usize>,
    outer: u32,
    parameters: Option<S>,
    body: Option<usize>,
    parameters_id: Option<usize>,
    return_type: Option<usize>,
    superclasses: Option<usize>,
    /// Its own scope, once its body opened it.
    scope: Option<u32>,
    /// Its `global` names and the visits Ruff's `set_globals` makes for them (`Sweeper::globals`).
    globals: Option<u32>,
}

/// The ids of a parent's children its `Kids` waits for by field (a clause, a body, a definition's return type), each
/// claimed by the first child that fills its field as the children open (design "Reference Graph in One Sweep", T3):
/// `child_by_field_id`'s child, found without reading ahead. Every child claims, marked or not.
fn claim<'r, S: Syntax<'r>>(node: &S, up: &S, parent: &mut Frame<S>) {
    let fields = fields();
    let take = |slot: &mut Option<usize>, field: u16| {
        if slot.is_none() && node.fills(up, field) {
            *slot = Some(id(node));
        }
    };
    match &mut parent.kids {
        Kids::If { condition } => take(condition, fields.condition),
        Kids::Try { body, .. } | Kids::With { body } => take(body, fields.body),
        Kids::CaseClause { consequence, .. } => take(consequence, fields.consequence),
        Kids::For { body, alternative, .. } => {
            take(body, fields.body);
            take(alternative, fields.alternative);
        }
        Kids::Alias { right, .. } => take(right, fields.right),
        Kids::Def(def) => match def.tag {
            Tag::FunctionDefinition => take(&mut def.return_type, fields.return_type),
            Tag::ClassDefinition => take(&mut def.superclasses, fields.superclasses),
            _ => {}
        },
        _ => {}
    }
}

/// How a node's children are read (unmarked ones; a mark decides first).
enum Kids<S> {
    /// Not at all.
    Inert,
    /// The named ones evaluated.
    Named,
    Targets { offset: usize, site: Site, pending: u32 },
    Delete { conditional: bool, site: Site },
    /// The named ones are patterns.
    Case { offset: usize },
    /// A case or `as` pattern's: a name is captured, the rest are patterns.
    Captures { offset: usize },
    If { condition: Option<usize> },
    Try { body: Option<usize>, shared: Option<u32> },
    With { body: Option<usize> },
    CaseClause { consequence: Option<usize>, offset: usize },
    Def(Box<Def<S>>),
    For { body: Option<usize>, alternative: Option<usize>, pending: u32 },
    /// A type alias, whose value opens in its type parameters' scope.
    Alias { right: Option<usize>, owner: usize },
    /// A stub's typing call, its arguments read once its callee is.
    TypingCall { function: S, arguments: Option<usize> },
    /// A stub's typing subscript, its slices planned once its value is read.
    TypingSubscript { value: S, planned: bool },
    DictValues { splat_is_type: bool },
    NamedTuple,
}

/// What a node does when its subtree closes.
enum Close<S> {
    None,
    /// A statement's target bindings.
    Flush(u32),
    /// A walrus's name.
    Named(S),
    /// `x: T` without a value (`Visitor::annotate`).
    Annotate(S),
    /// `x += v`'s name.
    Augmented(S),
}

pub(super) struct Frame<S> {
    st: State,
    kids: Kids<S>,
    close: Close<S>,
    /// The builder levels the node entered (`Builder::enter`), left when it closes.
    entered: u8,
    /// The `global` names (`Sweeper::globals`) Ruff's `set_globals` collects from this node's children: a definition's
    /// body and the compound statements in it.
    globals: Option<u32>,
}

/// A statement's target bindings, made where Ruff makes them; the values unpacking pairs with its names.
#[derive(Default)]
struct Pending {
    binds: Vec<(u32, String, Binding)>,
    unpacked: Vec<(usize, NodeRef)>,
    made: bool,
}

pub(super) struct Sweeper<'v, 'b, 'd, S> {
    v: &'v mut Visitor<'b, 'd>,
    marks: HashMap<usize, Mark>,
    pending: Vec<Pending>,
    /// Per definition: the `global` names its body declares, and the levels `declared_globals` enters for them.
    globals: Vec<(Vec<String>, u32)>,
    /// The type parameter scope each owner (by node id) opened.
    type_scopes: HashMap<usize, u32>,
    /// A sub-document's root (`sweep_at`) is evaluated in this state; a module's root is not (`None`).
    start: Option<State>,
    /// The open nodes' frames, innermost last: pushed and filled where they lie, never moved (V6).
    frames: Vec<Frame<S>>,
}

/// Builds a module's table by the sweep, `extra`'s handlers beside the table's.
pub(super) fn sweep_module<'r, S: Syntax<'r>, H: Sweep<'r, S, Error = BuildError>>(
    builder: &mut Builder,
    root: &S,
    reading: Reading,
    extra: &mut H,
) -> Visit {
    let mut visitor = Visitor::new(builder, reading);
    let mut sweeper = Sweeper {
        v: &mut visitor,
        marks: HashMap::default(),
        pending: Vec::new(),
        globals: Vec::new(),
        type_scopes: HashMap::default(),
        start: None,
        frames: Vec::new(),
    };
    sweep(root, &mut Pair(&mut sweeper, extra))?;
    // Declared in function bodies, which Ruff visits after the module.
    for name in std::mem::take(&mut visitor.deferred_globals) {
        if !visitor.builder.table.bindings.of(0, name.as_str()).is_some_and(|bindings| {
            bindings.iter().any(|binding| binding.site.form != Form::Annotation)
        }) {
            visitor.declare(&name, root.range().end, true);
        }
    }
    Ok(())
}

/// Evaluates `root`, a sub-document's (a string annotation's: `typedefs`), in the scope, branch, position and
/// deferral `builder` holds.
pub(super) fn sweep_at<'r, S: Syntax<'r>>(builder: &mut Builder, root: &S, reading: Reading) -> Visit {
    let start = State {
        scope: builder.current,
        branch: builder.branch,
        position: builder.position,
        deferring: builder.deferring,
        forwarding: builder.forwarding,
        typing: builder.typing,
        in_literal: false,
        store_subscript: false,
        until: None,
    };
    let mut visitor = Visitor::new(builder, reading);
    let mut sweeper = Sweeper::<S> {
        v: &mut visitor,
        marks: HashMap::default(),
        pending: Vec::new(),
        globals: Vec::new(),
        type_scopes: HashMap::default(),
        start: Some(start),
        frames: Vec::new(),
    };
    sweep(root, &mut sweeper)
}

const ROOT: State = State {
    scope: 0,
    branch: 0,
    position: None,
    deferring: false,
    forwarding: false,
    typing: false,
    in_literal: false,
    store_subscript: false,
    until: None,
};

fn id<'r, S: Syntax<'r>>(node: &S) -> usize {
    node.node_id()
}

fn is<'r, S: Syntax<'r>>(node: &S, other: Option<usize>) -> bool {
    other == Some(node.node_id())
}

impl<'r, S: Syntax<'r>> Sweep<'r, S> for Sweeper<'_, '_, '_, S> {
    type Error = BuildError;

    /// The frames are taken from the sweeper for the call (the stack's three words), so the frame being filled and
    /// the sweeper are borrowed apart.
    #[inline(always)]
    fn open(&mut self, node: &S, up: Option<&S>) -> Visit {
        let mut frames = std::mem::take(&mut self.frames);
        let opened = self.open_in(node, up, &mut frames);
        self.frames = frames;
        opened
    }

    /// An unnamed child's role is `Inert` in every `Kids` (a mark or a claimed field is a named node's), and an
    /// inert leaf changes nothing.
    fn unnamed_leaves(&self) -> bool {
        false
    }

    #[inline(always)]
    fn close(&mut self, node: &S) -> Visit {
        let mut frames = std::mem::take(&mut self.frames);
        let closed = self.close_in(node, frames.last_mut().expect("an open node's frame"));
        frames.pop();
        self.frames = frames;
        closed
    }
}

impl<'r, S: Syntax<'r>> Sweeper<'_, '_, '_, S> {
    /// `node` opens: its frame pushed on `frames` and filled there.
    fn open_in(&mut self, node: &S, up: Option<&S>, frames: &mut Vec<Frame<S>>) -> Visit {
        let Some(up) = up else {
            if let Some(st) = self.start {
                self.apply(&st);
                frames.push(Frame { st, kids: Kids::Inert, close: Close::None, entered: 0, globals: None });
                return self.read(node, Role::Visit, frames.last_mut().expect("the frame just pushed"));
            }
            // The module: its named children evaluated, the module itself not.
            frames.push(Frame { st: ROOT, kids: Kids::Named, close: Close::None, entered: 0, globals: None });
            return Ok(());
        };
        let parent = frames.last_mut().expect("the parent's frame");
        claim(node, up, parent);
        let mut st = parent.st;
        let mut globals = self.globals_of(node, parent.globals);
        if let Kids::Def(def) = &parent.kids
            && is(node, def.body)
        {
            globals = def.globals;
        }
        let mark = if self.marks.is_empty() { None } else { self.marks.remove(&id(node)) };
        let role = match mark {
            Some(mark) => {
                self.change(node, mark.change, &mut st);
                mark.role
            }
            None => self.kid(node, parent, &mut st),
        };
        self.apply(&st);
        frames.push(Frame { st, kids: Kids::Inert, close: Close::None, entered: 0, globals });
        self.read(node, role, frames.last_mut().expect("the frame just pushed"))
    }

    /// `node`'s subtree has been read: its frame, the top one, closed where it lies (its close and kids taken).
    fn close_in(&mut self, node: &S, frame: &mut Frame<S>) -> Visit {
        self.apply(&frame.st);
        match std::mem::replace(&mut frame.close, Close::None) {
            Close::None => {}
            Close::Flush(pending) => self.flush(pending),
            Close::Named(name) => {
                let fields = fields();
                let mut scope = self.v.builder.current;
                while self.v.builder.scope(scope).kind == ScopeKind::Comprehension {
                    scope = self.v.builder.scope(scope).parent.unwrap_or(0);
                }
                let site = Site {
                    value: field(node, fields.value).map(|value| NodeRef::of(&value)),
                    ..site(Form::Named, node)
                };
                let binding = Binding {
                    deferred: self.v.builder.deferring,
                    ..self.v.binding(node.range().end, None, site, NodeRef::of(&name))
                };
                self.v.bind_name(scope, &identifier(&name), binding);
            }
            Close::Annotate(target) => self.v.annotate(node, &target),
            Close::Augmented(left) => {
                let site = site(Form::Augmented, node);
                self.v.bind_here(&left, node.range().end, None, site);
            }
        }
        match std::mem::replace(&mut frame.kids, Kids::Inert) {
            Kids::Def(def) => self.close_definition(node, *def)?,
            Kids::For { pending, .. } => self.flush(pending),
            _ => {}
        }
        for _ in 0..frame.entered {
            self.v.builder.leave();
        }
        Ok(())
    }
}

impl<'r, S: Syntax<'r>> Sweeper<'_, '_, '_, S> {
    /// Sets the builder and visitor as the visit held them for a node read in `st`.
    fn apply(&mut self, st: &State) {
        let builder = &mut *self.v.builder;
        builder.current = st.scope;
        builder.branch = st.branch;
        builder.position = st.position;
        builder.deferring = st.deferring;
        builder.forwarding = st.forwarding;
        builder.typing = st.typing;
        self.v.in_literal = st.in_literal;
        self.v.store_subscript = st.store_subscript;
        self.v.until = st.until;
    }

    fn mark(&mut self, node: &S, role: Role, change: Change) {
        self.marks.insert(id(node), Mark { role, change });
    }

    fn visit(&mut self, node: &S) {
        self.mark(node, Role::Visit, Change::default());
    }

    fn change(&mut self, node: &S, change: Change, st: &mut State) {
        if change.definition {
            self.v.definition(node);
        }
        if change.annotation {
            self.v.definition(node);
            st.deferring |= self.v.future_annotations;
            st.forwarding |= self.v.future_annotations;
        }
        if change.lazily {
            st.deferring = true;
        }
        if change.typing {
            st.typing = true;
        }
        if change.literal {
            st.in_literal = true;
        }
        if let Some(offset) = change.after {
            st.position = Some(st.position.map_or(offset, |current| current.max(offset)));
        }
        if let Some(scope) = change.scope {
            st.scope = scope;
        }
        if change.store_subscript {
            st.store_subscript = true;
        }
        if change.until.is_some() {
            st.until = change.until;
        }
    }

    /// A new Ruff branch.
    fn branch(&mut self, st: &mut State) -> u32 {
        self.v.builder.branches += 1;
        st.branch = self.v.builder.branches;
        st.branch
    }

    /// Ruff's `set_globals` reads a definition's body for `global` statements, through compound statements only.
    fn globals_of(&mut self, node: &S, parent: Option<u32>) -> Option<u32> {
        let index = parent?;
        match self.v.tag(node) {
            Tag::GlobalStatement => {
                let names = node
                    .named()
                    .filter(|name| self.v.tag(name) == Tag::Identifier)
                    .map(|name| identifier(&name).into_owned())
                    .collect::<Vec<_>>();
                let (declared, levels) = &mut self.globals[index as usize];
                declared.extend(names);
                *levels += 1;
                None
            }
            Tag::Compound
            | Tag::ForStatement
            | Tag::CaseClause
            | Tag::If
            | Tag::Elif
            | Tag::Else
            | Tag::Try
            | Tag::Except
            | Tag::Finally
            | Tag::With
            | Tag::While
            | Tag::Match => {
                self.globals[index as usize].1 += 1;
                Some(index)
            }
            _ => None,
        }
    }

    /// An unmarked child's role, by its parent's kids.
    fn kid(&mut self, node: &S, parent: &mut Frame<S>, st: &mut State) -> Role {
        let named = node.is_named();
        match &mut parent.kids {
            Kids::Inert => Role::Inert,
            Kids::Named => if named { Role::Visit } else { Role::Inert },
            &mut Kids::Targets { offset, site, pending } => {
                if named { Role::Targets { offset, site, pending } } else { Role::Inert }
            }
            &mut Kids::Delete { conditional, site } => {
                if named { Role::Delete { conditional, site } } else { Role::Inert }
            }
            &mut Kids::Case { offset } => if named { Role::Case { offset } } else { Role::Inert },
            &mut Kids::Captures { offset } => match (named, self.v.tag(node)) {
                (false, _) => Role::Inert,
                (true, Tag::Identifier) => Role::Capture { offset },
                (true, _) => Role::Case { offset },
            },
            &mut Kids::If { condition } => {
                if !named {
                    Role::Inert
                } else if is(node, condition) || self.v.tag(node) == Tag::Comment {
                    Role::Visit
                } else {
                    self.branch(st);
                    Role::Visit
                }
            }
            Kids::Try { body, shared } => {
                if !named {
                    return Role::Inert;
                }
                match self.v.tag(node) {
                    Tag::Comment => {}
                    Tag::Else => {
                        st.branch = shared.unwrap_or_else(|| self.branch_number());
                        *shared = Some(st.branch);
                    }
                    _ if is(node, *body) => {
                        st.branch = shared.unwrap_or_else(|| self.branch_number());
                        *shared = Some(st.branch);
                    }
                    _ => {
                        self.branch(st);
                    }
                }
                Role::Visit
            }
            &mut Kids::With { body } => {
                if !named {
                    return Role::Inert;
                }
                if is(node, body) {
                    self.branch(st);
                }
                Role::Visit
            }
            &mut Kids::CaseClause { consequence, offset } => {
                if !named {
                    Role::Inert
                } else if self.v.tag(node) == Tag::CasePattern {
                    Role::Case { offset }
                } else {
                    if is(node, consequence) {
                        self.branch(st);
                    }
                    Role::Visit
                }
            }
            Kids::Def(def) => self.definition_kid(node, def, st),
            &mut Kids::For { body, alternative, pending } => {
                if is(node, body) || is(node, alternative) {
                    self.flush(pending);
                    Role::Visit
                } else {
                    Role::Inert
                }
            }
            &mut Kids::Alias { right, owner } => {
                if is(node, right) {
                    self.v.definition(node);
                    st.deferring = true;
                    if let Some(&scope) = self.type_scopes.get(&owner) {
                        st.scope = scope;
                    }
                    Role::Visit
                } else {
                    Role::Inert
                }
            }
            Kids::TypingCall { function, arguments } => {
                if is(node, *arguments) {
                    let function = function.clone();
                    self.typing_arguments(&function, node)
                } else {
                    Role::Inert
                }
            }
            Kids::TypingSubscript { value, planned } => {
                if !*planned && named && node.node_id() != value.node_id() && self.v.tag(node) != Tag::Comment {
                    *planned = true;
                    let value = value.clone();
                    if let Some(subscript) = node.parent() {
                        self.typing_slices(&subscript, &value);
                    }
                    return match self.marks.remove(&id(node)) {
                        Some(mark) => {
                            self.change(node, mark.change, st);
                            mark.role
                        }
                        None => Role::Inert,
                    };
                }
                Role::Inert
            }
            &mut Kids::DictValues { splat_is_type } => {
                if !named || self.v.tag(node) == Tag::Comment {
                    return Role::Inert;
                }
                if node.kind() == "pair" {
                    if let Some(key) = node.field("key") {
                        self.visit(&key);
                    }
                    if let Some(value) = node.field("value") {
                        self.mark(&value, Role::Visit, Change { lazily: true, ..Change::default() });
                    }
                    Role::Inert
                } else {
                    if splat_is_type && node.kind() == "dictionary_splat" {
                        st.deferring = true;
                    }
                    Role::Visit
                }
            }
            Kids::NamedTuple => {
                if !named || node.kind() == "comment" {
                    return Role::Inert;
                }
                let pair = matches!(node.kind().as_ref(), "list" | "tuple")
                    .then(|| node.named().filter(|part| self.v.tag(part) != Tag::Comment).collect::<Vec<_>>())
                    .filter(|parts| parts.len() == 2);
                match pair {
                    Some(parts) => {
                        self.visit(&parts[0]);
                        self.mark(&parts[1], Role::Visit, Change { lazily: true, ..Change::default() });
                        Role::Inert
                    }
                    None => Role::Visit,
                }
            }
        }
    }

    fn branch_number(&mut self) -> u32 {
        self.v.builder.branches += 1;
        self.v.builder.branches
    }

    /// Reads `node` in `role`: the visit's work on reaching it, and how its children are read.
    fn read(&mut self, node: &S, role: Role, frame: &mut Frame<S>) -> Visit {
        match role {
            Role::Inert => frame.kids = Kids::Inert,
            Role::Visit => {
                self.v.builder.enter()?;
                frame.entered += 1;
                self.visit_node(node, frame)?;
            }
            Role::Targets { offset, site, pending } => match self.v.tag(node) {
                Tag::Identifier => {
                    let start = node.range().start;
                    let value = self.pending[pending as usize]
                        .unpacked
                        .iter()
                        .find(|(at, _)| *at == start)
                        .map(|(_, value)| *value);
                    let site = Site { value: site.value.or(value), ..site };
                    let binding = self.v.binding(offset, None, site, NodeRef::of(node));
                    let scope = self.v.builder.current;
                    self.pending[pending as usize].binds.push((scope, identifier(node).into_owned(), binding));
                }
                Tag::TargetGroup | Tag::ListSplatPattern | Tag::AsPatternTarget | Tag::CasePattern => {
                    self.v.builder.enter()?;
                    frame.entered += 1;
                    frame.kids = Kids::Targets { offset, site, pending };
                }
                _ => self.store(node, frame)?,
            },
            Role::Delete { conditional, site } => match self.v.tag(node) {
                Tag::Identifier => {
                    // Ruff resolves a `del` in place, stubs included.
                    let deferring = std::mem::replace(&mut self.v.builder.deferring, false);
                    let name = self.v.builder.name_id(&identifier(node));
                    self.v.builder.access_reference_named(node.range(), VALUE, false, false, Access::Del, name);
                    self.v.builder.deferring = deferring;
                    if !conditional {
                        let binding = Binding {
                            name: Some(NodeRef::of(node)),
                            branch: self.v.builder.branch,
                            ..Binding::new(node.range().end, VALUE, site)
                        };
                        let current = self.v.builder.current;
                        self.v.builder.bind(current, &identifier(node), binding);
                    }
                }
                Tag::TargetGroup => {
                    self.v.builder.enter()?;
                    frame.entered += 1;
                    frame.kids = Kids::Delete { conditional, site };
                }
                _ => self.store(node, frame)?,
            },
            Role::Case { offset } => {
                self.v.builder.enter()?;
                frame.entered += 1;
                self.case_pattern(node, offset, frame)?;
            }
            Role::Capture { offset } => self.v.capture(node, offset),
            Role::DictValues { splat_is_type } => {
                self.v.builder.enter()?;
                frame.entered += 1;
                frame.kids = Kids::DictValues { splat_is_type };
            }
            Role::NamedTupleFields => {
                self.v.builder.enter()?;
                frame.entered += 1;
                frame.kids = Kids::NamedTuple;
            }
            Role::TypeParams { owner, start, end } => self.type_parameters(node, owner, start..end, frame),
            Role::ComprehensionFor { pending } => {
                frame.kids = Kids::Inert;
                frame.close = Close::Flush(pending);
            }
        }
        Ok(())
    }

    /// A target that is no name: evaluated, a subscript's parts as Ruff walks them.
    fn store(&mut self, node: &S, frame: &mut Frame<S>) -> Visit {
        if self.v.tag(node) == Tag::Subscript {
            frame.st.store_subscript = true;
            self.v.store_subscript = true;
        }
        self.v.builder.enter()?;
        frame.entered += 1;
        self.visit_node(node, frame)
    }

    fn pending(&mut self, unpacked: Vec<(usize, NodeRef)>) -> u32 {
        self.pending.push(Pending { binds: Vec::new(), unpacked, made: false });
        self.pending.len() as u32 - 1
    }

    /// Makes a statement's target bindings, once.
    fn flush(&mut self, pending: u32) {
        let entry = &mut self.pending[pending as usize];
        if entry.made {
            return;
        }
        entry.made = true;
        for (scope, text, binding) in std::mem::take(&mut entry.binds) {
            self.v.bind_name(scope, &text, binding);
        }
    }

    /// The visit's work on reaching an evaluated node.
    fn visit_node(&mut self, node: &S, frame: &mut Frame<S>) -> Visit {
        let fields = fields();
        frame.kids = Kids::Named;
        match self.v.tag(node) {
            Tag::Identifier => {
                let name = self.v.builder.name_id(&identifier(node));
                self.v.builder.access_reference_named(node.range(), VALUE, false, false, Access::Load, name);
                frame.kids = Kids::Inert;
            }
            Tag::Comment => frame.kids = Kids::Inert,
            Tag::FunctionDefinition | Tag::ClassDefinition | Tag::Lambda => self.open_definition(node, frame),
            Tag::TypeAliasStatement => {
                let mut name = None;
                let mut parameters = None;
                if let Some(left) = field(node, fields.left) {
                    let inner = if self.v.tag(&left) == Tag::Type { left.named().next() } else { Some(left) };
                    match inner.as_ref().map(|inner| self.v.tag(inner)) {
                        Some(Tag::Identifier) => name = inner,
                        Some(Tag::GenericType) => {
                            let inner = inner.expect("tagged node");
                            for child in inner.named() {
                                match self.v.tag(&child) {
                                    Tag::Identifier if name.is_none() => name = Some(child),
                                    Tag::TypeParameter => parameters = Some(child),
                                    _ => {}
                                }
                            }
                        }
                        _ => {}
                    }
                }
                if let Some(name) = &name {
                    self.v.bind_here(name, node.range().start, None, site(Form::TypeAlias, node));
                }
                if let Some(parameters) = &parameters {
                    let range = node.range();
                    let role = Role::TypeParams { owner: id(node), start: range.start, end: range.end };
                    self.mark(parameters, role, Change::default());
                }
                frame.kids = Kids::Alias { right: None, owner: id(node) };
            }
            Tag::Assignment => {
                self.v.dunder_all(node);
                let (ty, right) = (field(node, fields.ty), field(node, fields.right));
                if let (Some(annotation), Some(value)) = (&ty, &right)
                    && identifier(annotation).ends_with("TypeAlias")
                {
                    self.v.builder.type_roots.push(TypeRoot {
                        node: NodeRef::of(value),
                        kind: RootKind::AliasValue(annotation_ref(annotation)),
                    });
                }
                let lazily = self.v.typing_aware()
                    && ty.as_ref().is_some_and(|annotation| {
                        self.v.qualified(annotation).is_some_and(|name| typing_member(&name, "TypeAlias", self.v.settings()))
                    });
                if let Some(right) = &right {
                    self.mark(right, Role::Visit, Change { lazily, ..Change::default() });
                }
                if let Some(ty) = &ty {
                    self.mark(ty, Role::Visit, Change { annotation: true, ..Change::default() });
                }
                frame.kids = Kids::Inert;
                if let Some(left) = field(node, fields.left) {
                    if right.is_some() {
                        let site = self.v.assignment_site(node, &left);
                        let mut unpacked = Vec::new();
                        if site.value.is_none()
                            && let Some(value) = innermost_value(node)
                        {
                            unpack(&left, &value, &mut unpacked);
                        }
                        let pending = self.pending(unpacked);
                        self.mark(&left, Role::Targets { offset: node.range().end, site, pending }, Change::default());
                        frame.close = Close::Flush(pending);
                    } else {
                        // `x: int` and `(x): int` bind an annotation; `a.b: int` loads `a`.
                        let target = unparenthesized(&left, &["parenthesized_expression", "tuple_pattern"]);
                        if self.v.tag(&target) == Tag::Identifier {
                            frame.close = Close::Annotate(target);
                        } else {
                            self.visit(&left);
                        }
                    }
                }
            }
            Tag::AugmentedAssignment => {
                self.v.dunder_all(node);
                frame.kids = Kids::Inert;
                if let Some(right) = field(node, fields.right) {
                    self.visit(&right);
                }
                if let Some(left) = field(node, fields.left) {
                    let store_subscript = self.v.tag(&left) == Tag::Subscript;
                    self.mark(&left, Role::Visit, Change { store_subscript, ..Change::default() });
                    if self.v.tag(&left) == Tag::Identifier {
                        frame.close = Close::Augmented(left);
                    }
                }
            }
            Tag::ForStatement => {
                let right = field(node, fields.right);
                if let Some(right) = &right {
                    self.visit(right);
                }
                let pending = self.pending(Vec::new());
                if let Some(left) = field(node, fields.left) {
                    let offset = right.as_ref().map_or(left.range().end, |right| right.range().end);
                    self.mark(&left, Role::Targets { offset, site: site(Form::For, node), pending }, Change::default());
                }
                frame.kids = Kids::For { body: None, alternative: None, pending };
            }
            Tag::NamedExpression => {
                frame.kids = Kids::Inert;
                if let Some(value) = field(node, fields.value) {
                    self.visit(&value);
                }
                if let Some(name) = field(node, fields.name) {
                    frame.close = Close::Named(name);
                }
            }
            Tag::Comprehension => self.comprehension(node, frame),
            Tag::AsPattern => {
                // `with a as b` and `except E as e`; Python deletes an `except` name when its handler ends.
                let alias = field(node, fields.alias);
                let handler = node
                    .parent()
                    .filter(|parent| matches!(parent.kind().as_ref(), "except_clause" | "except_group_clause"));
                let form = if handler.is_some() { Form::Except } else { Form::With };
                let pending = self.pending(Vec::new());
                for child in node.named() {
                    if same(&child, alias.as_ref()) {
                        let until = handler.as_ref().map(|handler| handler.range().end);
                        let role = Role::Targets { offset: node.range().end, site: site(form, node), pending };
                        self.mark(&child, role, Change { until, ..Change::default() });
                    } else {
                        self.visit(&child);
                    }
                }
                frame.kids = Kids::Inert;
                frame.close = Close::Flush(pending);
            }
            Tag::ImportStatement => {
                self.v.import(node);
                frame.kids = Kids::Inert;
            }
            Tag::ImportFromStatement | Tag::FutureImportStatement => {
                self.v.import_from(node);
                frame.kids = Kids::Inert;
            }
            Tag::GlobalStatement => {
                // Ruff binds the name in the declaring scope only; the module is not rebound.
                let current = self.v.builder.current;
                if self.v.builder.scope(current).kind != ScopeKind::Module {
                    let names = node.named().filter(|child| self.v.tag(child) == Tag::Identifier).collect::<Vec<_>>();
                    for child in names {
                        let binding = Binding {
                            origin: Origin::Global,
                            name: Some(NodeRef::of(&child)),
                            branch: self.v.builder.branch,
                            outer: true,
                            ..Binding::new(node.range().start, VALUE, site(Form::Global, node))
                        };
                        self.v.builder.bind(current, &identifier(&child), binding);
                    }
                }
                frame.kids = Kids::Inert;
            }
            Tag::NonlocalStatement => {
                // Each name also reads the enclosing binding, which Ruff marks used.
                for child in node.named() {
                    if self.v.tag(&child) != Tag::Identifier {
                        continue;
                    }
                    let scope = &mut self.v.builder.table.scopes[self.v.builder.current as usize];
                    scope.nonlocals.insert(identifier(&child).as_ref().into());
                    let name = self.v.builder.name_id(&identifier(&child));
                    self.v.builder.access_reference_named(child.range(), VALUE, false, false, Access::Nonlocal, name);
                }
                frame.kids = Kids::Inert;
            }
            Tag::If => frame.kids = Kids::If { condition: None },
            Tag::Try => frame.kids = Kids::Try { body: None, shared: None },
            Tag::With => frame.kids = Kids::With { body: None },
            Tag::Delete => {
                frame.kids = Kids::Delete {
                    conditional: conditional_delete(node),
                    site: site(Form::Deletion, node),
                };
            }
            Tag::WildcardImport => frame.kids = Kids::Inert,
            Tag::String => {
                let range = node.range();
                self.v.builder.strings.insert((range.start, range.end), self.v.builder.current);
            }
            // A typing callable's or generic's arguments may be type definitions.
            Tag::Call | Tag::Subscript | Tag::GenericType => {
                let tag = self.v.tag(node);
                let head = match tag {
                    Tag::Call => field(node, fields.function),
                    Tag::Subscript => field(node, fields.value),
                    _ => node.named().next(),
                };
                let call = tag == Tag::Call;
                let settings = self.v.settings();
                let member = |name: &str| {
                    if call {
                        TYPING_CALLABLES.contains(&name)
                    } else {
                        SUBSCRIPT_MEMBERS.contains(&name) || settings.is_some_and(|settings| settings.generic_member(name))
                    }
                };
                if head.as_ref().is_some_and(|head| member(&last_segment(head)) || self.v.imports_member(head, &member)) {
                    self.v.builder.type_roots.push(TypeRoot { node: NodeRef::of(node), kind: RootKind::Candidate });
                }
                match tag {
                    Tag::Call => {
                        // `locals()` marks its own scope (Ruff's `set_uses_locals`), whatever `locals` is.
                        if head
                            .as_ref()
                            .map(|function| unparenthesized(function, &["parenthesized_expression"]))
                            .is_some_and(|function| {
                                self.v.tag(&function) == Tag::Identifier && identifier(&function) == "locals"
                            })
                        {
                            let current = self.v.builder.current;
                            self.v.builder.table.locals_scopes.push(current);
                        }
                        if self.v.typing_aware()
                            && let Some(function) = head
                        {
                            self.visit(&function);
                            let arguments = node.field("arguments");
                            frame.kids = Kids::TypingCall { function, arguments: arguments.as_ref().map(id) };
                        }
                    }
                    Tag::Subscript if self.v.typing_aware() && !self.v.store_subscript => {
                        if let Some(value) = head {
                            self.visit(&value);
                            frame.kids = Kids::TypingSubscript { value, planned: false };
                        }
                    }
                    _ => {}
                }
            }
            Tag::ConditionalExpression => {
                // `body if test else orelse` runs the test first (Ruff visits it first too).
                let parts = node.named().filter(|part| self.v.tag(part) != Tag::Comment).collect::<Vec<_>>();
                if let [body, test, rest @ ..] = parts.as_slice() {
                    self.visit(test);
                    self.mark(body, Role::Visit, Change { after: Some(test.range().end), ..Change::default() });
                    for part in rest {
                        self.visit(part);
                    }
                    frame.kids = Kids::Inert;
                }
            }
            Tag::Attribute => {
                if let Some(object) = field(node, fields.object) {
                    self.visit(&object);
                }
                frame.kids = Kids::Inert;
            }
            Tag::KeywordArgument => {
                if let Some(value) = field(node, fields.value) {
                    self.visit(&value);
                }
                frame.kids = Kids::Inert;
            }
            Tag::CaseClause => {
                frame.kids = Kids::CaseClause { consequence: None, offset: node.range().start };
            }
            Tag::DottedName => {
                // Outside imports and patterns: only the head names a binding.
                if let Some(head) = node.named().next() {
                    self.visit(&head);
                }
                frame.kids = Kids::Inert;
            }
            _ => {}
        }
        Ok(())
    }

    /// A function, class or lambda: its parts read where Ruff reads them,
    /// its scope opened when its body comes.
    fn open_definition(&mut self, node: &S, frame: &mut Frame<S>) {
        let fields = fields();
        let tag = self.v.tag(node);
        let outer = self.v.builder.current;
        let parameters = if tag == Tag::ClassDefinition { None } else { field(node, fields.parameters) };
        let body = field(node, fields.body);
        let range = node.range();
        if let Some(type_parameters) = field(node, fields.type_parameters).filter(|_| tag != Tag::Lambda) {
            let role = Role::TypeParams { owner: id(node), start: range.start, end: range.end };
            self.mark(&type_parameters, role, Change::default());
        }
        let globals = (tag != Tag::Lambda && body.is_some()).then(|| {
            self.globals.push((Vec::new(), 0));
            self.globals.len() as u32 - 1
        });
        let def = Def {
            tag,
            owner: id(node),
            range,
            outer,
            parameters_id: parameters.as_ref().map(id),
            parameters,
            body: body.as_ref().map(id),
            return_type: None,
            superclasses: None,
            scope: None,
            globals,
        };
        frame.kids = Kids::Def(Box::new(def));
    }

    fn definition_kid(&mut self, node: &S, def: &mut Def<S>, st: &mut State) -> Role {
        let fields = fields();
        let type_scope = self.type_scopes.get(&def.owner).copied();
        let inner = type_scope.unwrap_or(def.outer);
        if is(node, def.parameters_id) {
            // Defaults run in the enclosing scope when the function is defined; annotations in the type scope.
            for parameter in node.named() {
                let tag = self.v.tag(&parameter);
                if matches!(tag, Tag::DefaultParameter | Tag::TypedDefaultParameter)
                    && let Some(value) = field(&parameter, fields.value)
                {
                    self.mark(&value, Role::Visit, Change { scope: Some(def.outer), ..Change::default() });
                }
                if def.tag == Tag::FunctionDefinition
                    && matches!(tag, Tag::TypedParameter | Tag::TypedDefaultParameter)
                    && let Some(ty) = field(&parameter, fields.ty)
                {
                    let change = Change { annotation: true, typing: true, scope: Some(inner), ..Change::default() };
                    self.mark(&ty, Role::Visit, change);
                }
            }
            Role::Inert
        } else if is(node, def.return_type) {
            self.change(node, Change { annotation: true, typing: true, scope: Some(inner), ..Change::default() }, st);
            Role::Visit
        } else if is(node, def.superclasses) {
            let lazily = self.v.stub;
            self.change(node, Change { typing: true, lazily, scope: Some(inner), ..Change::default() }, st);
            Role::Visit
        } else if is(node, def.body) {
            let scope = self.open_scope(def, inner);
            st.scope = scope;
            Role::Visit
        } else {
            Role::Inert
        }
    }

    /// Opens a definition's own scope and binds its parameters (`bind_parameters`).
    fn open_scope(&mut self, def: &mut Def<S>, inner: u32) -> u32 {
        let kind = match def.tag {
            Tag::ClassDefinition => ScopeKind::Class,
            Tag::Lambda => ScopeKind::Lambda,
            _ => ScopeKind::Function,
        };
        self.v.builder.current = inner;
        let range = def.range.clone();
        let scope = self.v.builder.push(kind, range.clone());
        if let Some(parameters) = &def.parameters {
            self.v.bind_parameters(parameters, range.start);
        }
        def.scope = Some(scope);
        scope
    }

    fn close_definition(&mut self, node: &S, mut def: Def<S>) -> Visit {
        let fields = fields();
        if def.scope.is_none() {
            let inner = self.type_scopes.get(&def.owner).copied().unwrap_or(def.outer);
            self.open_scope(&mut def, inner);
        }
        if def.tag == Tag::Lambda {
            return Ok(());
        }
        if let Some(name) = field(node, fields.name) {
            let site = site(Form::Definition, node);
            self.v.bind_in(def.outer, &name, node.range().end, Some(Import::Definition), site);
        }
        // Ruff's `set_globals`, its names collected as the body passed.
        let Some(index) = def.globals else { return Ok(()) };
        let (declared, levels) = std::mem::take(&mut self.globals[index as usize]);
        for _ in 0..levels {
            self.v.builder.enter()?;
            self.v.builder.leave();
        }
        let offset = node.range().end;
        if self.v.crosses_function(def.outer, 0) {
            self.v.deferred_globals.extend(declared);
            return Ok(());
        }
        for name in declared {
            let bound = self.v.builder.table.bindings.of(0, name.as_str()).is_some_and(|bindings| {
                bindings.iter().any(|binding| {
                    !binding.deferred && binding.offset <= offset && binding.site.form != Form::Annotation
                })
            });
            if !bound {
                self.v.declare(&name, offset, false);
            }
        }
        Ok(())
    }
}

impl<'r, S: Syntax<'r>> Sweeper<'_, '_, '_, S> {
    /// The first iterable runs in the enclosing scope; targets, conditions, later iterables and the element in the
    /// comprehension's own.
    fn comprehension(&mut self, node: &S, frame: &mut Frame<S>) {
        let fields = fields();
        let clauses = node.named().filter(|child| self.v.tag(child) != Tag::Comment).collect::<Vec<_>>();
        let body = field(node, fields.body);
        let first = clauses
            .iter()
            .find(|clause| self.v.tag(*clause) == Tag::ForInClause)
            .and_then(|clause| field(clause, fields.right));
        let outer = self.v.builder.current;
        let scope = self.v.builder.push(ScopeKind::Comprehension, node.range());
        if let Some(first) = &first {
            self.mark(first, Role::Visit, Change { scope: Some(outer), ..Change::default() });
        }
        let inside = Change { scope: Some(scope), ..Change::default() };
        for clause in &clauses {
            if same(clause, body.as_ref()) {
                continue;
            }
            if self.v.tag(clause) == Tag::ForInClause {
                // Each clause's iterable runs before its target binds (Ruff's `visit_generators`): `for x in x` reads
                // the enclosing `x`.
                let right = field(clause, fields.right);
                let pending = self.pending(Vec::new());
                self.mark(clause, Role::ComprehensionFor { pending }, inside);
                if let Some(right) = &right
                    && !same(right, first.as_ref())
                {
                    self.visit(right);
                }
                if let Some(left) = field(clause, fields.left) {
                    let offset = right.as_ref().map_or(left.range().end, |right| right.range().end);
                    let role = Role::Targets { offset, site: site(Form::For, clause), pending };
                    self.mark(&left, role, Change::default());
                }
            } else {
                self.mark(clause, Role::Visit, inside);
            }
        }
        if let Some(body) = &body {
            self.mark(body, Role::Visit, Change { after: Some(node.range().end), ..inside });
        }
        frame.kids = Kids::Inert;
    }

    /// A `case` pattern: capture names bind for the guard and body; value patterns load.
    fn case_pattern(&mut self, node: &S, offset: usize, frame: &mut Frame<S>) -> Visit {
        frame.kids = Kids::Inert;
        match self.v.tag(node) {
            Tag::CasePattern | Tag::AsPattern => frame.kids = Kids::Captures { offset },
            Tag::DottedName => {
                let parts = node.named().collect::<Vec<_>>();
                match parts.as_slice() {
                    [name] => self.v.capture(name, offset),
                    [head, ..] => self.visit(head),
                    [] => {}
                }
            }
            Tag::Identifier | Tag::SplatPattern => {
                let name = if self.v.tag(node) == Tag::Identifier {
                    Some(node.clone())
                } else {
                    node.named().find(|child| self.v.tag(child) == Tag::Identifier)
                };
                if let Some(name) = name {
                    self.v.capture(&name, offset);
                }
            }
            Tag::ClassPattern => {
                if let Some(class) = node.named().next() {
                    if self.v.tag(&class) == Tag::DottedName {
                        self.mark(&class, Role::Inert, Change::default());
                        if let Some(head) = class.named().next() {
                            self.visit(&head);
                        }
                    } else {
                        self.visit(&class);
                    }
                }
                frame.kids = Kids::Case { offset };
            }
            Tag::KeywordPattern => {
                // The first identifier names an attribute.
                if let Some(first) = node.named().next()
                    && self.v.tag(&first) == Tag::Identifier
                {
                    self.mark(&first, Role::Inert, Change::default());
                }
                frame.kids = Kids::Case { offset };
            }
            Tag::DictPattern => {
                for key in node.field_children("key").collect::<Vec<_>>() {
                    self.visit(&key);
                }
                frame.kids = Kids::Case { offset };
            }
            _ => {
                self.v.builder.enter()?;
                frame.entered += 1;
                self.visit_node(node, frame)?;
            }
        }
        Ok(())
    }

    /// Opens a PEP 695 type parameter scope and binds its parameters; a bound and a
    /// default are read lazily in it.
    fn type_parameters(&mut self, list: &S, owner: usize, range: std::ops::Range<usize>, frame: &mut Frame<S>) {
        let fields = fields();
        let offset = range.start;
        let scope = self.v.builder.push(ScopeKind::TypeParams, range);
        self.type_scopes.insert(owner, scope);
        frame.st.scope = scope;
        frame.kids = Kids::Inert;
        let lazily = Change { lazily: true, ..Change::default() };
        let defined = Change { lazily: true, definition: true, ..Change::default() };
        for item in list.named() {
            let (parameter, default) = if self.v.tag(&item) == Tag::TypeDefault {
                (field(&item, fields.name), field(&item, fields.value))
            } else {
                (Some(item.clone()), None)
            };
            let inner = parameter.and_then(|parameter| {
                if self.v.tag(&parameter) == Tag::Type { parameter.named().next() } else { Some(parameter) }
            });
            let site = site(Form::TypeParameter, &item);
            match inner.as_ref().map(|inner| (inner, self.v.tag(inner))) {
                None => {}
                Some((inner, Tag::Identifier)) => self.v.bind_here(inner, offset, None, site),
                Some((inner, Tag::SplatType)) => {
                    if let Some(name) = inner.named().find(|child| self.v.tag(child) == Tag::Identifier) {
                        self.v.bind_here(&name, offset, None, site);
                    }
                }
                Some((inner, Tag::ConstrainedType)) => {
                    let mut parts = inner.named();
                    if let Some(name) = parts.next() {
                        let name = if self.v.tag(&name) == Tag::Type { name.named().next() } else { Some(name) };
                        if let Some(name) = name.filter(|name| self.v.tag(name) == Tag::Identifier) {
                            self.v.bind_here(&name, offset, None, site);
                        }
                    }
                    for bound in parts.collect::<Vec<_>>() {
                        self.mark(&bound, Role::Visit, defined);
                    }
                }
                Some((inner, _)) => self.mark(inner, Role::Visit, lazily),
            }
            if let Some(default) = default {
                self.mark(&default, Role::Visit, defined);
            }
        }
    }

    /// A stub's typing call's arguments, once its callee is read: each a type definition
    /// where Ruff reads one for `typing`'s special callables.
    fn typing_arguments(&mut self, function: &S, arguments: &S) -> Role {
        let callable = self
            .v
            .qualified(function)
            .and_then(|name| typing_callable(&name, self.v.settings()))
            .filter(|_| arguments.kind() == "argument_list");
        let Some(callable) = callable else {
            return Role::Visit;
        };
        let items = arguments.named().filter(|item| self.v.tag(item) != Tag::Comment).collect::<Vec<_>>();
        // Ruff's `Arguments::args` (positional and starred) and `keywords` (named and `**`).
        let keywords = items.iter().map(keyword_argument).collect::<Vec<_>>();
        let positional = items
            .iter()
            .filter(|item| !matches!(item.kind().as_ref(), "keyword_argument" | "dictionary_splat"))
            .collect::<Vec<_>>();
        let legacy_fields = self.v.minor < 13
            && match positional.as_slice() {
                [_] => true,
                [_, second] => unparenthesized::<S>(second, &["parenthesized_expression"]).kind() == "none",
                _ => false,
            };
        let mut first_positional = true;
        for (index, (item, named_keyword)) in items.iter().zip(keywords).enumerate() {
            match (callable, named_keyword) {
                (Callable::Cast | Callable::NewType | Callable::TypeAliasType, Some((None, _))) => {
                    // Ruff does not visit a `**` argument of these.
                }
                (Callable::Cast, Some((Some(name), value))) => self.type_definition(&value, name == "typ"),
                (Callable::Cast, None) => self.type_definition(item, index == 0),
                (Callable::TypeForm, Some((_, value))) => self.type_definition(&value, false),
                (Callable::TypeForm, None) => self.type_definition(item, first_positional),
                (Callable::NewType, Some((Some(name), value))) => self.type_definition(&value, name == "tp"),
                (Callable::NewType, None) => self.type_definition(item, index == 1),
                (Callable::TypeVar, Some((name, value))) => {
                    let bound = name.is_some_and(|name| matches!(name.as_str(), "bound" | "default"));
                    self.type_definition(&value, bound);
                }
                (Callable::TypeVar, None) => self.type_definition(item, !first_positional),
                (Callable::TypeAliasType, Some((Some(name), value))) => {
                    let value_or_parameters = matches!(name.as_str(), "value" | "type_params");
                    self.type_definition(&value, value_or_parameters);
                }
                (Callable::TypeAliasType, None) => self.type_definition(item, index == 1),
                (Callable::NamedTuple, Some((None, value))) => {
                    if value.kind() == "dictionary" {
                        self.mark(&value, Role::DictValues { splat_is_type: false }, Change::default());
                    } else {
                        self.visit(&value);
                    }
                }
                (Callable::NamedTuple, Some((Some(_), value))) => self.type_definition(&value, true),
                (Callable::NamedTuple, None) if first_positional => self.visit(item),
                (Callable::NamedTuple, None) => {
                    if matches!(item.kind().as_ref(), "list" | "tuple") {
                        self.mark(item, Role::NamedTupleFields, Change::default());
                    } else {
                        self.visit(item);
                    }
                }
                (Callable::TypedDict, Some((name, value))) => {
                    let is_type = match name.as_deref() {
                        Some("total") => false,
                        Some("extra_items") | None => true,
                        Some(_) => legacy_fields,
                    };
                    self.type_definition(&value, is_type);
                }
                (Callable::TypedDict, None) if first_positional => self.visit(item),
                (Callable::TypedDict, None) => {
                    if item.kind() == "dictionary" {
                        self.mark(item, Role::DictValues { splat_is_type: true }, Change::default());
                    } else {
                        self.visit(item);
                    }
                }
                (Callable::MypyExtension, Some((name, value))) => {
                    let typed = positional.is_empty() && name.as_deref() == Some("type");
                    self.type_definition(&value, typed);
                }
                (Callable::MypyExtension, None) => self.type_definition(item, first_positional),
            }
            if !matches!(item.kind().as_ref(), "keyword_argument" | "dictionary_splat") {
                first_positional = false;
            }
        }
        Role::Inert
    }

    /// `node` read as a type definition, after the module, or in place.
    fn type_definition(&mut self, node: &S, type_definition: bool) {
        self.mark(node, Role::Visit, Change { lazily: type_definition, ..Change::default() });
    }

    /// A stub's typing subscript's slices, once its value is read: a generic's slice is
    /// a type definition, `Annotated`'s first element, a `TypedDict` display's values; a `Literal`'s defers nothing.
    fn typing_slices(&mut self, node: &S, value: &S) {
        let slices = node
            .named()
            .filter(|child| child.node_id() != value.node_id() && self.v.tag(child) != Tag::Comment)
            .collect::<Vec<_>>();
        let kind = self.v.qualified(value).and_then(|name| subscript_kind(&name, self.v.settings()));
        match kind {
            Some(SubscriptKind::Literal) => {
                for slice in &slices {
                    self.mark(slice, Role::Visit, Change { literal: true, ..Change::default() });
                }
            }
            Some(SubscriptKind::Generic) => {
                for slice in &slices {
                    self.type_definition(slice, true);
                }
            }
            Some(SubscriptKind::Annotated) => {
                // Ruff's slice is a tuple when there are several, or one written in parentheses.
                let elements = match slices.as_slice() {
                    [single] if single.kind() == "tuple" => {
                        single.named().filter(|element| self.v.tag(element) != Tag::Comment).collect::<Vec<_>>()
                    }
                    [single] => {
                        self.visit(single);
                        return;
                    }
                    _ => slices,
                };
                for (index, element) in elements.iter().enumerate() {
                    self.type_definition(element, index == 0);
                }
            }
            Some(SubscriptKind::TypedDict) => match slices.as_slice() {
                [single] if single.kind() == "dictionary" => {
                    self.mark(single, Role::DictValues { splat_is_type: false }, Change::default());
                }
                _ => {
                    for slice in &slices {
                        self.visit(slice);
                    }
                }
            },
            None => {
                for slice in &slices {
                    self.visit(slice);
                }
            }
        }
    }
}

/// Lab (V6): the bytes the sweep moves a node, for node type `S`: its handle, the scope frame (its kids, close and
/// state), the recorder's frame, the stack's entry, and `open`'s result.
#[cfg(any(test, feature = "test-hooks"))]
pub fn frame_sizes<S>() -> [usize; 8] {
    type Rec = crate::code_rule_dsl::calls::summary::python::RecorderFrame;
    [
        size_of::<S>(),
        size_of::<Frame<S>>(),
        size_of::<Kids<S>>(),
        size_of::<Close<S>>(),
        size_of::<State>(),
        size_of::<Rec>(),
        size_of::<(S, (Frame<S>, Rec))>(),
        size_of::<Result<(Frame<S>, Rec), BuildError>>(),
    ]
}
