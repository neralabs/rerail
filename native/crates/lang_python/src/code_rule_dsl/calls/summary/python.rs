//! Python's summary of a file (`Summary`): its definitions and what each calls, read through its scope table.

use super::*;
use crate::code_rule_dsl::identifier::python_name;
use crate::code_rule_dsl::scope::python::{fields, identifier};
use rerail_lang::code_rule_dsl::tape::direct::Syntax;
use crate::code_rule_dsl::scope::options::{DEFAULT_PYTHON_MINOR, PythonOptions};

mod chains;
mod names;
use chains::{Chains, Expr, Head, NO_EXPR, Shape, shapes};
use names::{NameTree, ROOT};

/// No number yet (`Extractor::number`).
const NONE: u32 = u32::MAX;

/// Extracts `root`'s summary through its scope table; without one (it could not be built), a
/// summary of its definitions alone, which is open. The summary's handler swept alone: where the table is built
/// here too, one sweep makes both (`CallRules::summarize`).
pub fn extract<'r, S: Syntax<'r>>(
    root: &S,
    table: Option<&ScopeTable>,
    module: Option<&ModulePath>,
    has_errors: bool,
) -> Summary {
    let mut recorder = Recorder::for_root(root);
    let _ = crate::code_rule_dsl::scope::sweep::sweep(root, &mut recorder);
    extract_recorded(root, recorder, table, module, has_errors)
}

/// Extracts `root`'s summary from a sweep's events (`Recorder`) through the table the same sweep built (`extract`'s
/// summary, from the events).
pub fn extract_recorded<'r, S: Syntax<'r>>(
    root: &S,
    recorder: Recorder<S>,
    table: Option<&ScopeTable>,
    module: Option<&ModulePath>,
    has_errors: bool,
) -> Summary {
    let resolver = table.map(Resolver::new);
    let mut extractor = Extractor::new(resolver.as_ref(), module);
    extractor.replay(root, recorder);
    if let Some(table) = table {
        extractor.members(root, table);
    }
    extractor.stars(root);
    let mut summary = extractor.finish(Family::Python);
    summary.open |= has_errors || table.is_none();
    summary
}

/// The kinds of node the summary reads.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Definition,
    Call,
    Identifier,
    Attribute,
    Other,
}

impl Kind {
    /// By the node's shape, which is one kind's for each of these.
    fn of_shape(shape: Shape) -> Kind {
        match shape {
            Shape::Function | Shape::Class => Kind::Definition,
            Shape::Call => Kind::Call,
            Shape::Identifier => Kind::Identifier,
            Shape::Attribute => Kind::Attribute,
            _ => Kind::Other,
        }
    }
}

/// Where an event's node is (`Event::Node`): an attribute's object, a call's function, in a loop.
#[derive(Clone, Copy, Default)]
struct Place {
    head_of_attribute: bool,
    call_target: bool,
    in_loop: bool,
}

/// What the replay carries from event to event: calls and references of local definitions, named at its end; the
/// references' cursor (`reference_at`).
#[derive(Default)]
struct Walk {
    local: Vec<(Option<u32>, u32, Vec<String>)>,
    local_references: Vec<(Option<u32>, u32, Vec<String>, Option<u32>)>,
    cursor: usize,
}


/// A node the summary reads, as the sweep met it: its context slot (a definition's body opens a new one), and its
/// place in its parent.
pub(crate) enum Event<S> {
    Definition { node: S, slot: u32, inner: u32 },
    /// `expr`: the node's expression (`Recorder::chains`), a call's its function's (`NO_EXPR`: none; an identifier's
    /// is made where `Extractor::at` reads it, `in_loop` its loop).
    Node { node: S, kind: Kind, slot: u32, head_of_attribute: bool, call_target: bool, in_loop: bool, expr: u32 },
}

/// The summary's handler on the sweep (`scope::sweep`): it records the nodes the summary reads, in node order, for
/// `extract_recorded` to read once the table the same sweep builds is done (a callee may be bound later in the file).
pub struct Recorder<S> {
    events: Vec<Event<S>>,
    slots: u32,
    /// The starts of the function definitions open around the node being read, innermost last.
    functions: Vec<u32>,
    /// Each function's and lambda's parameter list, in node order: its span and the start of the innermost function
    /// definition around it (`NO_OWNER`: none), a parameter's owner (`Extractor::parameter_owner`).
    parameter_lists: Vec<(u32, u32, u32)>,
    /// The recorded nodes' expressions, made as their parts are swept.
    chains: Chains<S>,
    shapes: &'static crate::code_rule_dsl::scope::Grammar<Shape>,
    /// The open nodes' frames, innermost last (V6).
    frames: Vec<RecorderFrame>,
}

impl<S> Recorder<S> {
    /// A recorder for `root`'s subtree: its events and expressions, at most one of each a node as the sweep makes
    /// them, held from the start where the reader knows the subtree's nodes (`Syntax::subtree_len`), not grown as
    /// they come (V6: growth was 48 samples under the sweep's loop).
    pub fn for_root<'r>(root: &S) -> Self
    where
        S: Syntax<'r>,
    {
        let mut recorder = Recorder::default();
        if let Some(nodes) = root.subtree_len() {
            recorder.events.reserve(nodes);
            recorder.chains.reserve(nodes);
        }
        recorder
    }
}

/// A parameter list no function definition holds (a lambda's at the top level).
const NO_OWNER: u32 = u32::MAX;

impl<S> Default for Recorder<S> {
    fn default() -> Self {
        Recorder {
            events: Vec::new(),
            slots: 1,
            functions: Vec::new(),
            parameter_lists: Vec::new(),
            chains: Chains::default(),
            shapes: shapes(),
            frames: Vec::new(),
        }
    }
}

/// An open node's facts for its children and its close: their context slot, a definition's body (which opens
/// `inner`), an attribute's object and name, a call's function, a function's parameters (node ids, `NO_NODE`: none);
/// what its parts made of the expression it is (`part`, `parts`, `name`).
pub struct RecorderFrame {
    slot: u32,
    inner: u32,
    body: u32,
    object: u32,
    attribute: u32,
    function: u32,
    parameters: u32,
    /// The node's `Event::Node` (`NO_NODE`: none).
    event: u32,
    /// The expression of an attribute's object, a call's function, a parenthesized expression's last named part.
    part: u32,
    /// A parenthesized expression's named parts.
    parts: u32,
    /// An attribute's name (`Chains::name`; `NO_NODE`: none yet).
    name: (u32, u32),
    shape: Shape,
    /// The node's parent reads its expression (an attribute's object, a call's function, a parenthesized part).
    wanted: bool,
    /// Whether a loop holds the node in its scope (`in_loop`); `loops`, whether one holds its children.
    in_loop: bool,
    loops: bool,
    /// A function definition, whose start `functions` holds until it closes.
    opens_function: bool,
}

/// No node.
const NO_NODE: u32 = u32::MAX;

impl<'r, S: Syntax<'r>> crate::code_rule_dsl::scope::sweep::Sweep<'r, S> for Recorder<S> {
    type Error = crate::code_rule_dsl::scope::BuildError;

    #[inline(always)]
    fn open(&mut self, node: &S, up: Option<&S>) -> Result<(), Self::Error> {
        let id = node.node_id() as u32;
        let shape = self.shapes.tag_of(node.kind_id());
        let mut wanted = false;
        let (slot, object, function, parameters, in_loop) = match up.zip(self.frames.last_mut()) {
            Some((up, parent)) => {
                // The parent's fields, each claimed by the first child that fills it (`child_by_field_id`'s), as the
                // children open (T3).
                let fields = fields();
                match parent.shape {
                    Shape::Attribute if parent.object == NO_NODE && node.fills(up, fields.object) => {
                        parent.object = id;
                        wanted = true;
                    }
                    Shape::Attribute if parent.attribute == NO_NODE && node.fills(up, fields.attribute) => {
                        parent.attribute = id;
                        parent.name = self.chains.name(node);
                    }
                    Shape::Call if parent.function == NO_NODE && node.fills(up, fields.function) => {
                        parent.function = id;
                        wanted = true;
                    }
                    Shape::Parenthesized if node.is_named() && shape != Shape::Comment => {
                        parent.parts += 1;
                        wanted = true;
                    }
                    Shape::Function | Shape::Class if parent.body == NO_NODE && node.fills(up, fields.body) => {
                        parent.body = id;
                    }
                    _ => {}
                }
                if matches!(parent.shape, Shape::Function | Shape::Lambda)
                    && parent.parameters == NO_NODE
                    && node.fills(up, fields.parameters)
                {
                    parent.parameters = id;
                }
                (
                    if parent.body == id { parent.inner } else { parent.slot },
                    parent.object,
                    parent.function,
                    parent.parameters,
                    parent.loops,
                )
            }
            None => (0, NO_NODE, NO_NODE, NO_NODE, false),
        };
        if parameters == id {
            let range = node.range();
            let owner = self.functions.last().copied().unwrap_or(NO_OWNER);
            self.parameter_lists.push((range.start as u32, range.end as u32, owner));
        }
        let mut frame = RecorderFrame {
            slot,
            inner: 0,
            body: NO_NODE,
            object: NO_NODE,
            attribute: NO_NODE,
            function: NO_NODE,
            parameters: NO_NODE,
            event: NO_NODE,
            part: NO_EXPR,
            parts: 0,
            name: (NO_NODE, NO_NODE),
            shape,
            wanted,
            in_loop,
            loops: shape.loops(in_loop),
            opens_function: false,
        };
        if shape == Shape::Function {
            self.functions.push(node.range().start as u32);
            frame.opens_function = true;
        }
        let kind = Kind::of_shape(shape);
        match kind {
            Kind::Definition => {
                let inner = self.slots;
                self.slots += 1;
                frame.inner = inner;
                self.events.push(Event::Definition { node: node.clone(), slot, inner });
            }
            Kind::Call | Kind::Identifier | Kind::Attribute => {
                frame.event = self.events.len() as u32;
                self.events.push(Event::Node {
                    node: node.clone(),
                    kind,
                    slot,
                    head_of_attribute: kind == Kind::Identifier && object == id,
                    call_target: kind != Kind::Call && function == id,
                    in_loop,
                    expr: NO_EXPR,
                });
            }
            Kind::Other => {}
        }
        self.frames.push(frame);
        Ok(())
    }

    /// An unnamed leaf is no shape the recorder reads (its shapes are named kinds', and a parenthesized expression
    /// counts named parts), fills none of the fields it waits for, and records nothing.
    fn unnamed_leaves(&self) -> bool {
        false
    }

    #[inline(always)]
    fn close(&mut self, node: &S) -> Result<(), Self::Error> {
        let frame = self.frames.pop().expect("an open node's frame");
        let parent = self.frames.last_mut();
        if frame.opens_function {
            self.functions.pop();
        }
        // The node's expression, where its parent or an attribute's event reads it; a call's event reads its
        // function's.
        let own = frame.event != NO_NODE && frame.shape == Shape::Attribute;
        if frame.wanted || own {
            let expr = match frame.shape {
                Shape::Attribute => self.chains.attribute(frame.part, (frame.name.0 != NO_NODE).then_some(frame.name)),
                Shape::Parenthesized => self.chains.wrap(frame.parts, frame.part),
                shape => self.chains.leaf(node, shape, Some(frame.in_loop)),
            };
            if own && let Event::Node { expr: at, .. } = &mut self.events[frame.event as usize] {
                *at = expr;
            }
            if frame.wanted && let Some(parent) = parent {
                parent.part = expr;
            }
        }
        if frame.shape == Shape::Call
            && frame.event != NO_NODE
            && let Event::Node { expr: at, .. } = &mut self.events[frame.event as usize]
        {
            *at = frame.part;
        }
        Ok(())
    }
}

/// `table.reference_index(range)` for a replay in order of start: `cursor` moves past the references that start
/// before `range`; where one reference starts there it is the answer, where several do the table's search decides,
/// as it always has.
fn reference_at(table: &ScopeTable, range: &std::ops::Range<usize>, cursor: &mut usize) -> Option<usize> {
    let references = &table.references;
    while *cursor < references.len() && references[*cursor].start < range.start {
        *cursor += 1;
    }
    let at = *cursor;
    if at < references.len()
        && references[at].start == range.start
        && references.get(at + 1).is_some_and(|next| next.start == range.start)
    {
        return table.reference_index(range);
    }
    let reference = references.get(at).filter(|reference| reference.start == range.start)?;
    (reference.end == range.end && reference.access != crate::code_rule_dsl::scope::Access::Nonlocal).then_some(at)
}

/// The file's table as the summary reads it: each reference's binding resolved once, by its name's id, in the
/// references' order (`ScopeTable::resolve_python_named`); `lazy`, each resolved where it is read (a query's
/// `callee_at`). A reference that recorded no name is resolved by its text where it is read.
pub(crate) struct Resolver<'t> {
    table: &'t ScopeTable,
    resolved: Vec<Option<(u32, u32)>>,
    /// Whether each of the file's names (by id) is a builtin's (`PythonOptions::declares`); empty where `lazy`.
    builtins: Vec<bool>,
}

impl std::ops::Deref for Resolver<'_> {
    type Target = ScopeTable;
    fn deref(&self) -> &ScopeTable {
        self.table
    }
}

/// What a reference reads: its name, and the binding it resolves to (its scope, its index in its chain, the chain).
struct Read<'t> {
    name: std::borrow::Cow<'t, str>,
    /// The name's id among the file's names (`NO_NAME`: the reference recorded none).
    id: u32,
    found: Option<((u32, usize), &'t [Binding])>,
    /// The name is a builtin's.
    builtin: bool,
}

impl<'t> Read<'t> {
    fn binding(&self) -> Option<((u32, usize), &'t Binding)> {
        self.found.map(|(found, chain)| (found, &chain[found.1]))
    }
}

impl<'t> Resolver<'t> {
    pub(crate) fn new(table: &'t ScopeTable) -> Self {
        let resolved = table
            .references
            .iter()
            .map(|reference| {
                table.resolve_python_named(reference).flatten().map(|(scope, index)| (scope, index as u32))
            })
            .collect();
        let options = PythonOptions::new(DEFAULT_PYTHON_MINOR);
        let names = &table.bindings.names;
        let builtins = (0..names.len() as u32).map(|id| options.declares(names.text(id))).collect();
        Resolver { table, resolved, builtins }
    }

    /// The table, as long as it lives.
    fn get(&self) -> &'t ScopeTable {
        self.table
    }

    pub(crate) fn lazy(table: &'t ScopeTable) -> Self {
        Resolver { table, resolved: Vec::new(), builtins: Vec::new() }
    }

    /// Reference `at`'s read; `text`, its name where the reference recorded none.
    fn read(&self, at: usize, text: impl FnOnce() -> String) -> Read<'t> {
        let table = self.table;
        let reference = &table.references[at];
        if reference.name == crate::code_rule_dsl::scope::NO_NAME {
            let name = text();
            let found = table.resolve_python_index(reference, &name).map(|found| {
                (found, table.bindings.of(found.0, &name).expect("a bound name"))
            });
            let builtin = PythonOptions::new(DEFAULT_PYTHON_MINOR).declares(&name);
            return Read { name: std::borrow::Cow::Owned(name), id: crate::code_rule_dsl::scope::NO_NAME, found, builtin };
        }
        let found = if self.resolved.is_empty() {
            table.resolve_python_named(reference).flatten()
        } else {
            self.resolved[at].map(|(scope, index)| (scope, index as usize))
        };
        let name = table.bindings.names.text(reference.name);
        let builtin = match self.builtins.get(reference.name as usize) {
            Some(&builtin) => builtin,
            None => PythonOptions::new(DEFAULT_PYTHON_MINOR).declares(name),
        };
        Read {
            name: std::borrow::Cow::Borrowed(name),
            id: reference.name,
            found: found.map(|found| (found, table.bindings.of_id(found.0, reference.name).expect("a bound name"))),
            builtin,
        }
    }
}

/// A method's receiver: its first parameter, the class whose body holds the method, and whether
/// the parameter is the class (a classmethod's `cls`) rather than an instance.
#[derive(Clone)]
struct Receiver {
    parameter: String,
    /// The class's name (`NameTree`).
    class: u32,
    class_bound: bool,
}

impl Receiver {
    /// A call through the receiver, late bound (`pkg.C.m^`): `self.m()` and `cls.m()` the method,
    /// `cls()` the class (`pkg.C.^`), `self()` its `__call__`. A deeper attribute is an
    /// attribute's value: unknown.
    fn late(&self, tail: &[String], names: &mut NameTree) -> Found {
        match tail {
            [] if self.class_bound => Found::Name(names.child(self.class, "^")),
            [] => Found::Name(names.child(self.class, "__call__^")),
            [method] => {
                let method = names.child(self.class, method);
                Found::Name(names.suffix(method, "^"))
            }
            _ => Found::Open,
        }
    }
}

/// The lexical context a node is visited in.
#[derive(Clone)]
struct Context {
    /// The definition whose body this is.
    owner: Option<u32>,
    reference_owner: Option<u32>,
    reference_receiver: Option<Receiver>,
    reference_class: Option<u32>,
    /// The parent of a definition's name here (`ROOT`: none).
    prefix: u32,
    /// In a class body: the class's qualified name.
    class: Option<u32>,
    receiver: Option<Receiver>,
}

/// A callee before the file's definitions are all named.
enum Found {
    /// A name (`NameTree`).
    Name(u32),
    /// A definition of this file, by its node's start, followed by attribute names.
    Local(u32, Vec<String>),
    Open,
}

/// Names followed through bindings (`run = helper`) before a callee is unknown.
const MAX_FOLLOW: u8 = 4;

/// Constructs whose parts may not run whenever the statement around them does.
const CONDITIONAL: [&str; 18] = [
    "if_statement",
    "elif_clause",
    "else_clause",
    "for_statement",
    "while_statement",
    "try_statement",
    "except_clause",
    "except_group_clause",
    "finally_clause",
    "with_statement",
    "match_statement",
    "case_clause",
    "conditional_expression",
    "boolean_operator",
    "list_comprehension",
    "dictionary_comprehension",
    "set_comprehension",
    "generator_expression",
];

struct Extractor<'t> {
    table: Option<&'t Resolver<'t>>,
    /// The file's module path, against which relative imports resolve.
    path: Option<&'t ModulePath>,
    /// The name others import the module by, which qualifies its definitions.
    module: Option<String>,
    /// The module's name (`NameTree`).
    module_name: Option<u32>,
    /// The names made, as parent and segment; `used`, those the summary holds in the order it numbers them, and
    /// `number`, each made name's number there (`NONE`: none).
    tree: NameTree<'t>,
    used: Vec<u32>,
    number: Vec<u32>,
    /// A name read unqualified's prefix (`unqualified`), by the class it is read in and the name's id.
    unqualified: HashMap<(u32, u32), Option<u32>>,
    defs: Vec<Def>,
    edges: Vec<(u32, u32)>,
    references: Vec<(u32, u32)>,
    reference_targets: Vec<u32>,
    reference_aliases: Vec<(u32, u32)>,
    reference_decorators: Vec<(u32, u32)>,
    targets: Vec<u32>,
    aliases: Vec<(u32, u32)>,
    opaque: Vec<u32>,
    stars: Vec<u32>,
    supers: Vec<(u32, u32, u8)>,
    open_sites: bool,
    /// The parameter lists the sweep met (`Recorder::parameter_lists`).
    parameter_lists: Vec<(u32, u32, u32)>,
}

impl<'t> Extractor<'t> {
    fn new(table: Option<&'t Resolver<'t>>, module: Option<&'t ModulePath>) -> Self {
        Self {
            table,
            path: module,
            module: module.and_then(ModulePath::import_name),
            module_name: None,
            // A name or two per reference read, at most: made once, never grown.
            tree: NameTree::with_capacity(table.map_or(0, |table| table.get().references.len())),
            used: Vec::new(),
            number: Vec::with_capacity(table.map_or(0, |table| table.get().references.len())),
            unqualified: HashMap::new(),
            defs: Vec::new(),
            edges: Vec::new(),
            references: Vec::new(),
            reference_targets: Vec::new(),
            reference_aliases: Vec::new(),
            reference_decorators: Vec::new(),
            targets: Vec::new(),
            aliases: Vec::new(),
            opaque: Vec::new(),
            stars: Vec::new(),
            supers: Vec::new(),
            open_sites: false,
            parameter_lists: Vec::new(),
        }
    }

    /// The summary's number of the name `text`.
    fn intern(&mut self, text: &str) -> u32 {
        let name = self.tree.path(ROOT, text);
        self.number(name)
    }

    /// The summary's number of `name` (`NameTree`), numbered at its first use.
    fn number(&mut self, name: u32) -> u32 {
        let at = name as usize;
        if self.number.len() <= at {
            self.number.resize(at + 1, NONE);
        }
        rerail_prof::code_rule_dsl::w_joins::count(rerail_prof::code_rule_dsl::w_joins::Site::Intern, 1, u64::from(self.number[at] == NONE));
        if self.number[at] == NONE {
            self.number[at] = self.used.len() as u32;
            self.used.push(name);
        }
        self.number[at]
    }

    /// The text of the summary's name `number`.
    fn name_text(&mut self, number: u32) -> String {
        self.tree.text(self.used[number as usize])
    }

    /// The definition whose node starts at `start`. Definitions are made in pre-order, which is
    /// by node start.
    fn def_index(&self, start: u32) -> Option<usize> {
        let index = self.defs.partition_point(|def| def.start < start);
        (self.defs.get(index)?.start == start).then_some(index)
    }

    /// `def`'s qualified name followed by `tail` (`NameTree`).
    fn def_name(&mut self, def: usize, tail: &[String]) -> u32 {
        let name = self.used[self.defs[def].name as usize];
        self.tree.tail(name, tail)
    }

    /// `def_name`'s text.
    fn def_text(&mut self, def: usize, tail: &[String]) -> String {
        qualify(&self.name_text(self.defs[def].name), tail)
    }

    fn finish(mut self, family: Family) -> Summary {
        debug_assert!(self.defs.is_sorted_by_key(|def| def.start));
        let module = self.module.clone().map(|module| self.intern(&module));
        for list in [
            &mut self.edges,
            &mut self.references,
            &mut self.aliases,
            &mut self.reference_aliases,
            &mut self.reference_decorators,
        ] {
            list.sort_unstable();
            list.dedup();
        }
        for list in [
            &mut self.targets,
            &mut self.reference_targets,
            &mut self.opaque,
            &mut self.stars,
        ] {
            list.sort_unstable();
            list.dedup();
        }
        // The names' texts and parents: the summary's names in their numbers' order, then each prefix no name gave,
        // numbered as `SummaryNames::link_parents` finds them.
        let given = self.used.len() as u32;
        let mut order = std::mem::take(&mut self.used);
        let mut parents = Vec::with_capacity(order.len() * 2);
        let mut at = 0;
        while at < order.len() {
            let parent = self.tree.parent(order[at]);
            parents.push(if parent == ROOT {
                crate::code_rule_dsl::calls::summary::NO_PARENT
            } else {
                if self.number.len() <= parent as usize {
                    self.number.resize(parent as usize + 1, NONE);
                }
                if self.number[parent as usize] == NONE {
                    self.number[parent as usize] = order.len() as u32;
                    order.push(parent);
                }
                self.number[parent as usize]
            });
            at += 1;
        }
        // `order` holds every name's parents: the texts made here are its texts.
        self.tree.reserve(order.iter().copied(), false);
        let mut total = 0;
        for &name in &order {
            self.tree.render(name);
            total += self.tree.rendered(name).len();
        }
        let mut bytes = String::with_capacity(total);
        let mut ends = Vec::with_capacity(order.len());
        for &name in &order {
            bytes.push_str(self.tree.rendered(name));
            ends.push(bytes.len() as u32);
        }
        Summary {
            module,
            names: crate::code_rule_dsl::calls::summary::SummaryNames::from_parts(family, bytes, ends, given, parents),
            defs: self.defs,
            edges: self.edges,
            references: self.references,
            reference_targets: self.reference_targets,
            reference_aliases: self.reference_aliases,
            reference_decorators: self.reference_decorators,
            targets: self.targets,
            aliases: self.aliases,
            opaque: self.opaque,
            stars: self.stars,
            supers: self.supers,
            open: false,
            open_sites: self.open_sites,
            bytes: 0,
        }
    }

    /// Visits nodes in document order (pre-order), so definitions are made by node start. A
    /// lambda's calls are its enclosing definition's: it runs them when it runs the lambda, or
    /// passes the lambda on.
    /// The context the module's top level is read in.
    fn top(&mut self) -> Context {
        self.module_name = self.module.clone().map(|module| self.tree.path(ROOT, &module));
        Context {
            owner: None,
            reference_owner: None,
            reference_receiver: None,
            reference_class: None,
            prefix: self.module_name.unwrap_or(ROOT),
            class: None,
            receiver: None,
        }
    }

    /// The summary's work over a sweep's events (`Recorder`), in their order, once the table is built: each context
    /// slot the sweep gave a definition's body made the definition's context, or its parent's where it made none.
    fn replay<'r, S: Syntax<'r>>(&mut self, root: &S, mut recorder: Recorder<S>) {
        self.parameter_lists = std::mem::take(&mut recorder.parameter_lists);
        let mut contexts = vec![self.top()];
        let mut slots = vec![0usize; recorder.slots as usize];
        let mut walk = Walk::default();
        let mut chains = std::mem::take(&mut recorder.chains);
        for event in &recorder.events {
            match event {
                Event::Definition { node, slot, inner } => {
                    let context = slots[*slot as usize];
                    let at = self.at(root, node, Kind::Definition, &contexts[context], Place::default(), NO_EXPR, &mut chains, &mut walk);
                    slots[*inner as usize] = match at {
                        Some(made) => {
                            contexts.push(made);
                            contexts.len() - 1
                        }
                        None => context,
                    };
                }
                Event::Node { node, kind, slot, head_of_attribute, call_target, in_loop, expr } => {
                    let context = slots[*slot as usize];
                    #[cfg(debug_assertions)]
                    if *expr != NO_EXPR {
                        // The recorder's expression is the tape's.
                        let target = if *kind == Kind::Call { node.child_by_field_id(fields().function) } else { Some(node.clone()) };
                        let tape = chains.of(&target.expect("a recorded expression's node"));
                        assert!(chains.same(*expr, tape), "R6 chain differs at {:?}", node.range());
                    }
                    let place = Place { head_of_attribute: *head_of_attribute, call_target: *call_target, in_loop: *in_loop };
                    self.at(root, node, *kind, &contexts[context], place, *expr, &mut chains, &mut walk);
                }
            }
        }
        self.locals(walk);
    }

    /// The summary's work at `node`, of `kind`, read in `context`: a definition made (its
    /// body's context returned), a call's callee, a name's reference; `expr`, the node's expression (a call's: its
    /// function's), `place` where it is.
    #[allow(clippy::too_many_arguments)]
    fn at<'r, S: Syntax<'r>>(
        &mut self,
        root: &S,
        node: &S,
        kind: Kind,
        context: &Context,
        place: Place,
        expr: u32,
        chains: &mut Chains<S>,
        walk: &mut Walk,
    ) -> Option<Context> {
        let Place { head_of_attribute, call_target, in_loop } = place;
        let inner = if kind == Kind::Definition { self.definition(root, node, context, chains) } else { None };
        if kind == Kind::Call
            && let Some(table) = self.table
        {
            let owner = context.owner;
            let receiver = context.receiver.as_ref();
            match callee(table, &mut self.tree, chains, self.path, root, expr, receiver) {
                Some(Found::Name(name)) => {
                    let name = self.number(name);
                    self.call(owner, name);
                }
                Some(Found::Local(site, tail)) => walk.local.push((owner, site, tail)),
                Some(Found::Open) => self.open(owner),
                None => {}
            }
        }
        let Some(table) = self.table else { return inner };
        let is_identifier = kind == Kind::Identifier;
        // An identifier's reference, its name and its binding (Python's `resolve`), resolved once for the file.
        let at = if is_identifier { reference_at(table, &node.range(), &mut walk.cursor) } else { None };
        let reference = at.map(|at| &table.references[at]);
        let read = at.map(|at| table.read(at, || identifier(node).into_owned()));
        let found = read.as_ref().and_then(Read::binding);
        let parameter_value = is_identifier
            && reference.is_some()
            && found.map(|(_, binding)| binding).is_some_and(|binding| {
                binding.site.form == Form::Parameter
                    && self.parameter_owner(binding).is_some_and(|start| {
                        context.reference_owner.is_some_and(|owner| self.defs[owner as usize].start == start)
                    })
            });
        let expression = if expr != NO_EXPR
            && (kind == Kind::Call || (kind == Kind::Attribute && !call_target && chains.get(expr).of_identifier()))
        {
            Some(expr)
        } else if is_identifier
            && !head_of_attribute
            && !call_target
            && !parameter_value
            && reference.is_some_and(|reference| matches!(reference.access, crate::code_rule_dsl::scope::Access::Load))
        {
            // A name read on its own: its expression, made here.
            Some(chains.leaf(node, Shape::Identifier, Some(in_loop)))
        } else {
            None
        };
        let Some(expression) = expression else { return inner };
        let owner = context.reference_owner;
        // `expression` is the node itself but at a call, whose function child these tests skip.
        let local_value = is_identifier
            && found.is_some_and(|((scope, _), binding)| {
                (scope != 0 || binding.deferred || binding.outer)
                    && !matches!(binding.site.form, Form::Definition)
                    && !(binding.site.form == Form::Parameter
                        && self.parameter_owner(binding).is_some_and(|start| {
                            owner.is_some_and(|owner| self.defs[owner as usize].start != start)
                        }))
            });
        let builtin_value = is_identifier && read.as_ref().is_some_and(|read| read.builtin);
        let unqualified = if chains.get(expression).is_identifier() && !local_value && !builtin_value {
            // The node's own name where it is the identifier; a call's function's otherwise.
            let (short, id) = match &read {
                Some(read) if is_identifier => (read.name.clone(), read.id),
                _ => {
                    let name = chains.get(expression).name().expect("a name").clone();
                    let id = table
                        .reference_index(&name.range())
                        .map_or(crate::code_rule_dsl::scope::NO_NAME, |at| table.references[at].name);
                    (identifier(&name), id)
                }
            };
            self.unqualified(context.reference_class, &short, id)
        } else {
            None
        };
        if !local_value && !builtin_value {
            match follow_reference(
                table,
                &mut self.tree,
                chains,
                self.path,
                root,
                expression,
                context.reference_receiver.as_ref(),
                context.reference_class,
                owner.map(|owner| self.defs[owner as usize].start),
            ) {
                Some(Found::Name(name)) => {
                    let name = match unqualified {
                        Some(prefix) => self.tree.concat(prefix, name),
                        None => name,
                    };
                    self.reference_named(owner, name);
                }
                Some(Found::Local(site, tail)) => walk.local_references.push((owner, site, tail, unqualified)),
                _ => {
                    if let Some(name) = unqualified {
                        self.reference_named(owner, name);
                    }
                }
            }
        }
        inner
    }

    /// The prefix of a name read unqualified, `short`, in a method of `class` (`C.<unqualified>.x=>`) or the
    /// module's (`m.<bare>.x=>`), or both (`C.<unqualified>.x=>m.<bare>.x=>`); `None` with neither. `id`, `short`'s
    /// among the file's names (`NO_NAME`: none), keys the answer.
    fn unqualified(&mut self, class: Option<u32>, short: &str, id: u32) -> Option<u32> {
        let key = (class.unwrap_or(ROOT), id);
        if id != crate::code_rule_dsl::scope::NO_NAME
            && let Some(&prefix) = self.unqualified.get(&key)
        {
            return prefix;
        }
        let bare = self.module_name.map(|module| {
            let bare = self.tree.child(module, "<bare>");
            let short = self.tree.child(bare, short);
            self.tree.suffix(short, "=>")
        });
        let prefix = match class {
            Some(class) => {
                let unqualified = self.tree.child(class, "<unqualified>");
                let short = self.tree.child(unqualified, short);
                let short = self.tree.suffix(short, "=>");
                Some(match bare {
                    Some(bare) => self.tree.concat(short, bare),
                    None => short,
                })
            }
            None => bare,
        };
        if id != crate::code_rule_dsl::scope::NO_NAME {
            self.unqualified.insert(key, prefix);
        }
        prefix
    }

    /// The start of the function definition a parameter `binding` belongs to (the innermost around its parameter
    /// list), from the lists the sweep met: the innermost list holding the parameter is the last one starting at or
    /// before it that ends after it.
    fn parameter_owner(&self, binding: &Binding) -> Option<u32> {
        let at = binding.site.node?.start;
        let lists = &self.parameter_lists;
        let mut index = lists.partition_point(|&(start, ..)| start <= at);
        while index > 0 {
            index -= 1;
            let (start, end, owner) = lists[index];
            if start <= at && at < end {
                return (owner != NO_OWNER).then_some(owner);
            }
        }
        None
    }

    /// Calls and references of the file's own definitions, named once every definition is.
    fn locals(&mut self, walk: Walk) {
        for (owner, site, tail) in walk.local {
            let Some(def) = self.def_index(site) else {
                // The binding's site is no definition this walk made: no callee is known.
                self.open(owner);
                continue;
            };
            let name = self.def_name(def, &tail);
            let name = self.number(name);
            self.call(owner, name);
        }
        for (owner, site, tail, unqualified) in walk.local_references {
            if let Some(def) = self.def_index(site) {
                let name = self.def_name(def, &tail);
                let name = match unqualified {
                    Some(prefix) => self.tree.concat(prefix, name),
                    None => name,
                };
                self.reference_named(owner, name);
            }
        }
    }

    /// A reference of `name` (`NameTree`) from `owner`.
    fn reference_named(&mut self, owner: Option<u32>, name: u32) {
        let name = self.number(name);
        self.reference_targets.push(name);
        if let Some(owner) = owner {
            self.references.push((owner, name));
        }
    }

    fn call(&mut self, owner: Option<u32>, name: u32) {
        self.targets.push(name);
        if let Some(owner) = owner {
            self.edges.push((owner, name));
        }
    }

    fn open(&mut self, owner: Option<u32>) {
        self.open_sites = true;
        if let Some(owner) = owner {
            self.defs[owner as usize].flags |= OPEN;
        }
    }

    /// Makes the definition `node` is and returns the context of its body.
    fn definition<'r, S: Syntax<'r>>(
        &mut self,
        root: &S,
        node: &S,
        outer: &Context,
        chains: &mut Chains<S>,
    ) -> Option<Context> {
        rerail_prof::code_rule_dsl::w_joins::count(rerail_prof::code_rule_dsl::w_joins::Site::SummaryDefinition, 1, 1);
        let class = node.kind() == "class_definition";
        let qualified = self.tree.child(outer.prefix, &identifier(&node.child_by_field_id(fields().name)?));
        let mut flags = if class {
            CLASS
        } else if is_async(node) {
            ASYNC
        } else {
            0
        };
        if self.replaced(root, node, outer, chains) {
            flags |= DECORATED;
        }
        let def = self.defs.len() as u32;
        let name = self.number(qualified);
        self.defs.push(Def {
            name,
            start: node.range().start as u32,
            end: node.range().end as u32,
            flags,
        });
        if !class
            && outer.class.is_some()
            && let Some(decorated) = node
                .parent()
                .filter(|parent| parent.kind() == "decorated_definition")
        {
            for decorator in decorated
                .children()
                .filter(|child| child.kind() == "decorator")
            {
                let Some(expression) = decorator
                    .named().find(|child| !child.kind().ends_with("comment"))
                else {
                    continue;
                };
                let mut expression = unparenthesized(&expression);
                if expression.kind() == "call" {
                    let Some(function) = expression.child_by_field_id(fields().function) else {
                        continue;
                    };
                    expression = unparenthesized(&function);
                }
                let terminal = if expression.kind() == "attribute" {
                    expression.child_by_field_id(fields().attribute)
                } else {
                    Some(expression)
                };
                if let Some(terminal) = terminal.filter(|node| node.kind() == "identifier") {
                    let name = self.intern(&identifier(&terminal));
                    self.reference_decorators.push((def, name));
                }
            }
        }
        if class {
            self.bases(root, node, name, outer, chains);
        }
        Some(if class {
            Context {
                owner: outer.owner,
                reference_owner: outer.reference_owner,
                reference_receiver: outer.reference_receiver.clone(),
                reference_class: outer.reference_class,
                prefix: qualified,
                class: Some(qualified),
                receiver: None,
            }
        } else {
            Context {
                owner: Some(def),
                reference_owner: outer.reference_owner.or(Some(def)),
                reference_class: if outer.reference_owner.is_some() { outer.reference_class } else { outer.class },
                reference_receiver: if outer.reference_owner.is_some() {
                    outer.reference_receiver.clone()
                } else {
                    outer.class.as_ref().and_then(|class| {
                        receiver_parameter(node).map(|(parameter, class_bound)| Receiver {
                            parameter,
                            class: *class,
                            class_bound,
                        })
                    })
                },
                prefix: self.tree.child(qualified, "<locals>"),
                class: None,
                receiver: outer.class.as_ref().and_then(|class| {
                    receiver_parameter(node).map(|(parameter, class_bound)| Receiver {
                        parameter,
                        class: *class,
                        class_bound,
                    })
                }),
            }
        })
    }

    /// Whether a decorator of `definition` may bind its name to another value than the
    /// definition: any but `staticmethod`, `classmethod`, the `TRANSPARENT` ones,
    /// `functools.wraps(f)`, and a function of this file that returns its argument.
    fn replaced<'r, S: Syntax<'r>>(
        &mut self,
        root: &S,
        definition: &S,
        outer: &Context,
        chains: &mut Chains<S>,
    ) -> bool {
        let Some(decorated) = definition
            .parent()
            .filter(|parent| parent.kind() == "decorated_definition")
        else {
            return false;
        };
        let Some(table) = self.table else {
            return true;
        };
        decorated
            .children()
            .filter(|child| child.kind() == "decorator")
            .any(|decorator| {
                let Some(expression) = decorator
                    .named().find(|child| !child.kind().ends_with("comment"))
                else {
                    return true;
                };
                let expression = unparenthesized(&expression);
                let called = expression.kind() == "call";
                let Some(callee) = (if called {
                    expression.child_by_field_id(fields().function)
                } else {
                    Some(expression)
                }) else {
                    return true;
                };
                let receiver = outer.receiver.as_ref();
                let expr = chains.of(&callee);
                let transparent = match follow(table, &mut self.tree, chains, self.path, root, expr, receiver, Vec::new(), 0) {
                    Some(Found::Name(name)) if called => self.tree.find("functools.wraps") == Some(name),
                    Some(Found::Name(name)) => TRANSPARENT.iter().any(|transparent| self.tree.find(transparent) == Some(name)),
                    None => {
                        !called
                            && callee.kind() == "identifier"
                            && matches!(
                                identifier(&callee).as_ref(),
                                "staticmethod" | "classmethod"
                            )
                    }
                    Some(Found::Local(site, tail)) => {
                        !called && tail.is_empty() && self.identity(root, site)
                    }
                    Some(Found::Open) => false,
                };
                !transparent
            })
    }

    /// Whether this file's function at `site` returns its first argument, as it got it, on every
    /// path.
    fn identity<'r, S: Syntax<'r>>(&self, root: &S, site: u32) -> bool {
        let Some(def) = self.def_index(site).map(|def| self.defs[def]) else {
            return false;
        };
        def.flags & (CLASS | ASYNC | DECORATED) == 0
            && node_at(
                root,
                def.start as usize..def.end as usize,
                "function_definition",
            )
            .is_some_and(|function| returns_its_argument(&function))
    }

    /// `class`'s bases, in order, and its metaclass, as `supers` entries: a base by the name it
    /// denotes (`builtins.X` for a builtin; `object` is every class's), and a splat or a base no
    /// name denotes as `UNKNOWN_BASE`. Other class keywords go to `__init_subclass__`.
    fn bases<'r, S: Syntax<'r>>(&mut self, root: &S, class: &S, key: u32, outer: &Context, chains: &mut Chains<S>) {
        let Some(arguments) = class.child_by_field_id(fields().superclasses) else {
            return;
        };
        for argument in arguments
            .named().filter(|child| !child.kind().ends_with("comment"))
        {
            let (expression, kind) = match argument.kind().as_ref() {
                "keyword_argument" => match (argument.child_by_field_id(fields().name), argument.child_by_field_id(fields().value)) {
                    (Some(name), Some(value)) if identifier(&name) == "metaclass" => {
                        (value, METACLASS)
                    }
                    _ => continue,
                },
                "list_splat" | "dictionary_splat" => {
                    self.supers.push((key, key, UNKNOWN_BASE));
                    continue;
                }
                _ => (argument, BASE),
            };
            let mut head = unparenthesized(&expression);
            // `Generic[T]`, `Base[int]`: the class the alias gives as its MRO entry.
            if head.kind() == "subscript"
                && let Some(value) = head.child_by_field_id(fields().value)
            {
                head = unparenthesized(&value);
            }
            if kind == BASE {
                let short = head.text();
                let short = short
                    .split('[')
                    .next()
                    .unwrap_or(&short)
                    .rsplit('.')
                    .next()
                    .unwrap_or("")
                    .trim();
                let alias = format!(
                    "{}.<base-slot>.{}:{:010}",
                    self.name_text(key),
                    class.range().start,
                    self.reference_aliases.len()
                );
                let target = format!("{}.<base>.{short}", self.module.as_deref().unwrap_or(""));
                let pair = (self.intern(&alias), self.intern(&target));
                self.reference_aliases.push(pair);
            }
            let expr = chains.of(&head);
            let found = match self.table {
                Some(table) => follow(
                    table,
                    &mut self.tree,
                    chains,
                    self.path,
                    root,
                    expr,
                    outer.receiver.as_ref(),
                    Vec::new(),
                    0,
                ),
                None => Some(Found::Open),
            };
            let target = match found {
                Some(Found::Name(name)) => Some(name),
                Some(Found::Local(site, tail)) => {
                    self.def_index(site).map(|def| self.def_name(def, &tail))
                }
                Some(Found::Open) => None,
                None if head.kind() == "identifier" => {
                    let builtin = identifier(&head);
                    if builtin == "object" || (kind == METACLASS && builtin == "type") {
                        continue;
                    }
                    let builtins = self.tree.child(ROOT, "builtins");
                    Some(self.tree.child(builtins, &builtin))
                }
                None => None,
            };
            match target {
                Some(target) => {
                    let target = self.number(target);
                    self.supers.push((key, target, kind));
                }
                None => self.supers.push((key, key, UNKNOWN_BASE)),
            }
        }
    }

    /// The module's and its classes' names other code may call through (`aliases`, `opaque`),
    /// from the bindings that may be their last; and the definitions no longer bound once their
    /// scope's body has run (`SHADOWED`).
    fn members<'r, S: Syntax<'r>>(&mut self, root: &S, table: &ScopeTable) {
        let mut aliases: Vec<(u32, u32)> = Vec::new();
        let mut reference_aliases: Vec<(u32, u32)> = Vec::new();
        let mut opaque: Vec<u32> = Vec::new();
        for (index, scope) in table.scopes.iter().enumerate() {
            rerail_prof::code_rule_dsl::w_joins::count(rerail_prof::code_rule_dsl::w_joins::Site::Members, table.bindings.in_scope(index as u32).count() as u64, 0);
            let prefix = if index == 0 {
                self.module_name
            } else if scope.kind == ScopeKind::Class {
                self.def_index(scope.range.start as u32).map(|def| self.def_name(def, &[]))
            } else {
                None
            };
            for (name, bindings) in table.bindings.in_scope(index as u32) {
                if scope.kind == ScopeKind::Class
                    && let Some(prefix) = prefix
                    && let Some(annotation) = bindings
                        .iter()
                        .rev()
                        .find_map(|binding| {
                            (matches!(binding.site.form, Form::Annotated | Form::Annotation))
                                .then_some(binding.site.annotation)
                                .flatten()
                                .filter(|site| {
                                    site.locate(root).is_some_and(|annotation| {
                                        annotation
                                            .ancestors()
                                            .find(|node| node.kind() == "expression_statement")
                                            .and_then(|statement| statement.parent())
                                            .is_some_and(|block| {
                                                block.kind() == "block"
                                                    && block.parent().is_some_and(|owner| {
                                                        owner.kind() == "class_definition"
                                                    })
                                            })
                                    })
                                })
                        })
                        .and_then(|annotation| annotation.locate(root))
                {
                    let declarations = self.tree.child(prefix, "<field-declaration>");
                    let alias = self.tree.child(declarations, &format!("{}:{name}", scope.range.start));
                    let target = self.tree.path(ROOT, &annotation_reference(&annotation.text()));
                    reference_aliases.push((alias, target));
                }
                let last = last_bindings(root, bindings);
                for (at, binding) in bindings.iter().enumerate() {
                    if matches!(binding.import, Some(Import::Definition))
                        && !last.contains(&at)
                        && let Some(def) = binding
                            .site
                            .node
                            .and_then(|site| self.def_index(site.start))
                    {
                        self.defs[def].flags |= SHADOWED;
                    }
                }
                let Some(prefix) = prefix else {
                    continue;
                };
                for at in last {
                    match self.member(root, &bindings[at]) {
                        Some(Some(target)) => {
                            let alias = self.tree.child(prefix, name);
                            if matches!(
                                bindings[at].import,
                                Some(Import::Qualified(_) | Import::Relative { .. })
                            ) {
                                reference_aliases.push((alias, target));
                            }
                            aliases.push((alias, target));
                        }
                        Some(None) => opaque.push(self.tree.child(prefix, name)),
                        None => {}
                    }
                }
            }
        }
        // The declared inventory ignores assignments and includes top-level class
        // methods in the module's short-name namespace, preferring functions.
        if let Some(module) = self.module_name {
            let mut selected = std::collections::BTreeMap::<&str, (bool, u32)>::new();
            let mut classes = std::collections::BTreeMap::<&str, u32>::new();
            for def in &self.defs {
                let qualified = self.used[def.name as usize];
                if def.flags & CLASS != 0 {
                    classes.entry(self.tree.segment(qualified)).or_insert(qualified);
                }
                // `.<locals>.`: a `<locals>` segment neither first nor last.
                let mut at = self.tree.parent(qualified);
                let mut local = false;
                while at != ROOT && self.tree.parent(at) != ROOT {
                    if self.tree.segment(at) == "<locals>" {
                        local = true;
                        break;
                    }
                    at = self.tree.parent(at);
                }
                if local {
                    continue;
                }
                let function = def.flags & CLASS == 0;
                let entry = selected.entry(self.tree.segment(qualified)).or_insert((function, qualified));
                if function && !entry.0 {
                    *entry = (true, qualified);
                }
            }
            let selected = selected.into_iter().map(|(short, (_, target))| (short.to_owned(), target)).collect::<Vec<_>>();
            let classes = classes.into_iter().map(|(short, target)| (short.to_owned(), target)).collect::<Vec<_>>();
            let declared = self.tree.child(module, "<declared>");
            for (short, target) in selected {
                reference_aliases.push((self.tree.child(declared, &short), target));
            }
            let class = self.tree.child(module, "<class>");
            for (short, target) in classes {
                reference_aliases.push((self.tree.child(class, &short), target));
            }
            let mut imports = std::collections::BTreeMap::<(&str, String), (usize, u32)>::new();
            for scope in 0..table.scopes.len() as u32 {
                for (name, bindings) in table.bindings.in_scope(scope) {
                    for binding in bindings {
                        if !matches!(
                            binding.import,
                            Some(Import::Qualified(_) | Import::Relative { .. })
                        ) {
                            continue;
                        }
                        let Some(node) = binding.site.node.and_then(|site| site.locate(root))
                        else {
                            continue;
                        };
                        let Some(statement) = node.ancestors().find(|node| {
                            matches!(
                                node.kind().as_ref(),
                                "import_statement" | "import_from_statement"
                            )
                        }) else {
                            continue;
                        };
                        let (kind, target) = if statement.kind() == "import_from_statement" {
                            let Some(Some(target)) = self.member(root, binding) else {
                                continue;
                            };
                            ("<imported>", target)
                        } else {
                            let text = node.child_by_field_id(fields().name).unwrap_or(node.clone()).text();
                            ("<module-imported>", self.tree.path(ROOT, &text))
                        };
                        let entry = imports.entry((kind, name.to_string())).or_insert((0, ROOT));
                        if node.range().start >= entry.0 {
                            *entry = (node.range().start, target);
                        }
                    }
                }
            }
            for ((kind, name), (_, target)) in imports {
                let kind = self.tree.child(module, kind);
                reference_aliases.push((self.tree.child(kind, &name), target));
            }
        }
        for (alias, target) in self.constructor_parameters(root, table) {
            let pair = (self.tree.path(ROOT, &alias), self.tree.path(ROOT, &target));
            reference_aliases.push(pair);
        }
        // Numbered in the order of their texts: a summary is the same for the same file.
        self.tree.reserve(
            aliases.iter().chain(&reference_aliases).flat_map(|&(alias, target)| [alias, target]).chain(opaque.iter().copied()),
            true,
        );
        for &(alias, target) in aliases.iter().chain(&reference_aliases) {
            self.tree.render(alias);
            self.tree.render(target);
        }
        for &name in &opaque {
            self.tree.render(name);
        }
        let tree = &self.tree;
        let by_text = |&(a, b): &(u32, u32)| (tree.rendered(a), tree.rendered(b));
        aliases.sort_by(|x, y| by_text(x).cmp(&by_text(y)));
        reference_aliases.sort_by(|x, y| by_text(x).cmp(&by_text(y)));
        opaque.sort_by(|&x, &y| tree.rendered(x).cmp(tree.rendered(y)));
        for (alias, target) in aliases {
            let pair = (self.number(alias), self.number(target));
            self.aliases.push(pair);
        }
        for (alias, target) in reference_aliases {
            let pair = (self.number(alias), self.number(target));
            self.reference_aliases.push(pair);
        }
        for name in opaque {
            let id = self.number(name);
            self.opaque.push(id);
        }
    }

    /// Constructor parameter declarations are metadata. A graph opts into a field
    /// naming convention before using them; no assignment inference is implicit.
    fn constructor_parameters<'r, S: Syntax<'r>>(
        &mut self,
        root: &S,
        table: &ScopeTable,
    ) -> Vec<(String, String)> {
        let latest = self
            .defs
            .iter()
            .enumerate()
            .map(|(index, def)| (def.name, index))
            .collect::<HashMap<_, _>>();
        let mut aliases = Vec::new();
        for (scope_index, scope) in table.scopes.iter().enumerate() {
            if scope.kind != ScopeKind::Function {
                continue;
            }
            let Some(index) = self.def_index(scope.range.start as u32) else {
                continue;
            };
            let def = &self.defs[index];
            if latest.get(&def.name) != Some(&index) {
                continue;
            }
            let qualified = self.name_text(def.name);
                let qualified = qualified.as_str();
            let Some(class) = qualified.strip_suffix(".__init__") else {
                continue;
            };
            let mut parent = scope.parent;
            let mut method = false;
            while let Some(index) = parent {
                let parent_scope = &table.scopes[index as usize];
                if parent_scope.kind == ScopeKind::Class {
                    method = true;
                    break;
                }
                if matches!(
                    parent_scope.kind,
                    ScopeKind::Module | ScopeKind::Function | ScopeKind::Lambda
                ) {
                    break;
                }
                parent = parent_scope.parent;
            }
            if !method {
                continue;
            }
            for (name, bindings) in table.bindings.in_scope(scope_index as u32) {
                let Some(binding) = bindings
                    .iter()
                    .find(|binding| binding.site.form == Form::Parameter)
                else {
                    continue;
                };
                let Some(parameter) = binding.site.node.and_then(|site| site.locate(root))
                else {
                    continue;
                };
                let splat = |node: &S| {
                    matches!(
                        node.kind().as_ref(),
                        "list_splat_pattern" | "dictionary_splat_pattern"
                    ) || node.children().any(|child| {
                        matches!(
                            child.kind().as_ref(),
                            "list_splat_pattern" | "dictionary_splat_pattern"
                        )
                    })
                };
                if splat(&parameter)
                    || parameter.parent().is_some_and(|parameters| {
                        parameters.children().any(|child| {
                            child.kind() == "positional_separator"
                                && child.range().start > parameter.range().end
                        })
                    })
                {
                    continue;
                }
                let keyword = parameter.parent().is_some_and(|parameters| {
                    parameters.children().any(|child| {
                        child.range().end <= parameter.range().start
                            && (child.kind() == "keyword_separator" || splat(&child))
                    })
                });
                if !keyword && matches!(name, "self" | "cls") {
                    continue;
                }
                let target = match binding.site.annotation {
                    None => crate::code_rule_dsl::calls::contracts::UNANNOTATED.to_owned(),
                    Some(annotation) => annotation
                        .locate(root)
                        .map(|annotation| annotation_reference(&annotation.text()))
                        .unwrap_or_else(|| crate::code_rule_dsl::calls::contracts::UNRESOLVED_TYPE.to_owned()),
                };
                aliases.push((crate::code_rule_dsl::calls::contracts::parameter_key(class, name), target));
            }
        }
        aliases
    }

    /// What a module or class member's `binding` makes it: an alias of a name (`Some(Some)`), a
    /// value no name denotes (`Some(None)`), or nothing a call follows (`None`: a definition,
    /// which the graph links by name, a literal, a builtin, a deletion).
    fn member<'r, S: Syntax<'r>>(
        &mut self,
        root: &S,
        binding: &Binding,
    ) -> Option<Option<u32>> {
        match (&binding.import, binding.site.form) {
            (Some(Import::Definition), _) | (None, Form::Deletion) => None,
            (Some(Import::Qualified(qualified)), _) => Some(Some(self.tree.path(ROOT, qualified))),
            (Some(Import::Relative { level, rest }), _) => {
                Some(self.path.and_then(|path| path.relative(*level, rest, &[])).map(|name| self.tree.path(ROOT, &name)))
            }
            (None, Form::Assignment | Form::Annotated | Form::Named) => {
                let Some(value) = binding
                    .site
                    .value
                    .and_then(|value| value.locate(root))
                else {
                    return Some(None);
                };
                let resolver = self.table.expect("members reads a table");
                let mut chains = Chains::default();
                let expr = chains.of(&value);
                match follow(resolver, &mut self.tree, &mut chains, self.path, root, expr, None, Vec::new(), 0)? {
                    Found::Name(target) => Some(Some(target)),
                    Found::Local(site, tail) => {
                        Some(self.def_index(site).map(|def| self.def_name(def, &tail)))
                    }
                    Found::Open => Some(None),
                }
            }
            _ => Some(None),
        }
    }

    /// `from m import *` at module level.
    fn stars<'r, S: Syntax<'r>>(&mut self, root: &S) {
        for statement in root.children() {
            rerail_prof::code_rule_dsl::w_joins::count(rerail_prof::code_rule_dsl::w_joins::Site::Stars, 1, 0);
            if statement.kind() != "import_from_statement"
                || !statement.children().any(|c| c.kind() == "wildcard_import")
            {
                continue;
            }
            let Some(from) = statement.child_by_field_id(fields().module_name) else {
                continue;
            };
            let text = python_name(from.text());
            let target = if from.kind() == "relative_import" {
                let level = text.chars().take_while(|c| *c == '.').count();
                let rest = text[level..].trim();
                // `relative` appends `rest`'s segments; `from . import *` has none.
                self.path
                    .and_then(|m| m.relative(level, rest, &[]))
                    .map(|name| name.trim_end_matches('.').to_owned())
            } else {
                Some(text.into_owned())
            };
            if let Some(target) = target.filter(|target| !target.is_empty()) {
                let id = self.intern(&target);
                self.stars.push(id);
            }
        }
    }
}

/// What the call `call` in `summary`'s file denotes: the same answer extraction recorded for it.
/// `None` where the call can run no workspace definition.
pub fn callee_at<'r, S: Syntax<'r>>(
    table: &ScopeTable,
    path: Option<&ModulePath>,
    summary: &Summary,
    call: &S,
) -> Option<Callee> {
    let mut names = NameTree::default();
    let receiver = enclosing_receiver(summary, call, &mut names);
    let mut chains = Chains::default();
    let expr = call.child_by_field_id(fields().function).map_or(NO_EXPR, |function| chains.of(&function));
    match callee(&Resolver::lazy(table), &mut names, &mut chains, path, &call.document(), expr, receiver.as_ref())? {
        Found::Name(name) => Some(Callee::Name(names.text(name))),
        Found::Open => Some(Callee::Open),
        Found::Local(site, tail) => Some(match summary.def_at(site) {
            Some(def) => Callee::Name(qualify(summary.name(def.name), &tail)),
            None => Callee::Open,
        }),
    }
}

/// The receiver a call inside a method reads: the method's first parameter, and its class. As in
/// extraction's contexts, the nearest function or class whose body holds the node decides (its
/// decorators, defaults and bases are in the context around it); a lambda passes.
fn enclosing_receiver<'r, S: Syntax<'r>>(summary: &Summary, node: &S, names: &mut NameTree) -> Option<Receiver> {
    let function = enclosing_scope(node)?;
    if function.kind() != "function_definition" {
        return None;
    }
    let class = enclosing_scope(&function)?;
    if class.kind() != "class_definition" {
        return None;
    }
    let class = summary.def_at(class.range().start as u32)?;
    let (parameter, class_bound) = receiver_parameter(&function)?;
    Some(Receiver {
        parameter,
        class: names.path(ROOT, summary.name(class.name)),
        class_bound,
    })
}

/// The nearest function or class definition whose body holds `node`.
fn enclosing_scope<'r, S: Syntax<'r>>(node: &S) -> Option<S> {
    let at = node.range().start;
    node.ancestors().find(|scope| {
        matches!(
            scope.kind().as_ref(),
            "function_definition" | "class_definition"
        ) && scope
            .child_by_field_id(fields().body)
            .is_some_and(|body| body.range().contains(&at))
    })
}

/// A call's callee.
/// What a call's function `function` (`NO_EXPR`: the call has none) denotes (`follow`).
#[allow(clippy::too_many_arguments)]
fn callee<'r, 't, S: Syntax<'r>>(
    table: &Resolver<'t>,
    names: &mut NameTree<'t>,
    chains: &mut Chains<S>,
    path: Option<&ModulePath>,
    root: &S,
    function: u32,
    receiver: Option<&Receiver>,
) -> Option<Found> {
    rerail_prof::code_rule_dsl::w_joins::count(rerail_prof::code_rule_dsl::w_joins::Site::Callee, 1, 0);
    if function == NO_EXPR {
        return None;
    }
    follow(table, names, chains, path, root, function, receiver, Vec::new(), 0)
}

/// What a callee expression denotes, with the attribute names `after` read from it: `f`,
/// `mod.f`, `a.b.C.m`, `self.m` in a method, `run` where `run = helper`. `None` where it can be
/// no workspace definition (a builtin, a literal's method, a deleted name).
///
/// A name's binding decides it where it is the one live at the read: the read sees the last
/// bindings of the name's scope (from a function nested in it, as Ruff reads it, or past all of
/// them), and they are one binding or definitions alone; or the read comes before a later binding,
/// outside any loop, and its binding runs unconditionally. Several last bindings of a module's
/// name are what the graph links for the module's member.
#[allow(clippy::too_many_arguments)]
fn follow<'r, 't, S: Syntax<'r>>(
    table: &Resolver<'t>,
    names: &mut NameTree<'t>,
    chains: &mut Chains<S>,
    path: Option<&ModulePath>,
    root: &S,
    expression: u32,
    receiver: Option<&Receiver>,
    after: Vec<String>,
    depth: u8,
) -> Option<Found> {
    rerail_prof::code_rule_dsl::w_joins::count(rerail_prof::code_rule_dsl::w_joins::Site::Follow, 1, 0);
    let expression = chains.get(expression).clone();
    rerail_prof::code_rule_dsl::w_joins::steps(rerail_prof::code_rule_dsl::w_joins::Site::Follow, u64::from(expression.len()), 0);
    let mut tail = chains.tail(&expression);
    let (head, in_loop_known) = match expression.head {
        Head::Identifier { node, in_loop } => (node, in_loop),
        Head::Broken => return Some(Found::Open),
        // A literal's methods are its builtin type's; any other value (a call's result, a
        // subscript, a lambda, `super()`) is known only at run time.
        Head::Literal => return None,
        Head::Call { .. } | Head::Other => return Some(Found::Open),
    };
    tail.extend(after);
    let Some(at) = table.reference_index(&head.range()) else {
        return Some(Found::Open);
    };
    let reference = &table.references[at];
    let read = table.read(at, || identifier(&head).into_owned());
    let name = &*read.name;
    let Some(((scope, index), bindings)) = read.found.filter(|&((_, index), chain)| chain[index].shadows()) else {
        // A builtin is outside every workspace; an unbound name a star import may bind.
        return (!read.builtin).then_some(Found::Open);
    };
    let binding = &bindings[index];
    if binding.is_deletion() {
        return None;
    }
    if binding.site.form == Form::Parameter {
        // A method's receiver is its class's or a subclass's; any other parameter, the caller's.
        return Some(
            match receiver.filter(|receiver| receiver.parameter == name) {
                Some(receiver) => receiver.late(&tail, names),
                None => Found::Open,
            },
        );
    }
    if index + 1 < bindings.len() && !crosses_function(table, reference.scope, scope) {
        return if !matches!(binding.import, Some(Import::Definition))
            && unconditional(root, binding)
            && !in_loop_known.unwrap_or_else(|| in_loop(&head))
        {
            bound(table, names, chains, path, root, binding, tail, receiver, depth)
        } else {
            Some(Found::Open)
        };
    }
    let last = last_bindings(root, bindings);
    let live = last
        .iter()
        .map(|at| &bindings[*at])
        .filter(|binding| !binding.is_deletion())
        .collect::<Vec<_>>();
    match live.as_slice() {
        [] => None,
        [only] => bound(table, names, chains, path, root, only, tail, receiver, depth),
        several
            if several
                .iter()
                .all(|binding| matches!(binding.import, Some(Import::Definition))) =>
        {
            bound(table, names, chains, path, root, binding, tail, receiver, depth)
        }
        _ if scope == 0 => Some(match path.and_then(ModulePath::import_name) {
            Some(module) => {
                let module = names.path(ROOT, &module);
                let name = names.child(module, name);
                Found::Name(names.tail(name, &tail))
            }
            None => Found::Open,
        }),
        _ => Some(Found::Open),
    }
}

/// A declared parameter type can name the receiver of a reference. This does not
/// change the conservative, run-time dispatch used by the ordinary call graph.
#[allow(clippy::too_many_arguments)]
fn follow_reference<'r, 't, S: Syntax<'r>>(
    table: &Resolver<'t>,
    names: &mut NameTree<'t>,
    chains: &mut Chains<S>,
    path: Option<&ModulePath>,
    root: &S,
    expression: u32,
    receiver: Option<&Receiver>,
    class: Option<u32>,
    parameter_owner: Option<u32>,
) -> Option<Found> {
    rerail_prof::code_rule_dsl::w_joins::count(rerail_prof::code_rule_dsl::w_joins::Site::FollowReference, 1, 0);
    let expr = chains.get(expression).clone();
    // An attribute (not parenthesized, not broken): its object is a bare name where one link is plain over a name,
    // `self.f` where two are plain over `self` or `cls`, `super()` where one is plain over a call.
    let attribute = !expr.parenthesized && expr.len() >= 1 && !matches!(expr.head, Head::Broken);
    if attribute {
        let last = chains.link(&expr, expr.len() - 1).to_owned();
        let receiver_name = |expr: &Expr<S>| {
            expr.name().is_some_and(|name| matches!(identifier(name).as_ref(), "self" | "cls"))
        };
        if expr.of_identifier() && receiver_name(&expr) {
            return class.map(|class| {
                let own = names.child(class, "<self>");
                Found::Name(names.child(own, &last))
            });
        }
        if expr.len() == 2 && expr.plain >= 2 && receiver_name(&expr) {
            let field = chains.link(&expr, 0).to_owned();
            return class.map(|class| {
                let fields = names.child(class, "<field>");
                let field = names.child(fields, &field);
                Found::Name(names.child(field, &last))
            });
        }
        if expr.len() == 1
            && expr.plain >= 1
            && let Head::Call { call } = &expr.head
            && let Some(function) = call.child_by_field_id(fields().function)
            && function.kind() == "identifier"
            && identifier(&function) == "super"
        {
            return class.map(|class| {
                let base = names.child(class, "<super>");
                Found::Name(names.child(base, &last))
            });
        }
        if !expr.of_identifier() {
            return None;
        }
        let object = expr.name().expect("a name");
        if let Some(at) = table.reference_index(&object.range())
            && let Some((_, chain)) = table.read(at, || identifier(object).into_owned()).found
            && let Some(binding) = chain.iter().find(|binding| binding.site.form == Form::Parameter)
        {
            return declared_parameter_reference(table, names, chains, path, root, &last, binding, parameter_owner);
        }
    }
    let head = match &expr.head {
        Head::Broken => return None,
        head => head,
    };
    if let Head::Identifier { node: head, .. } = head
        && let Some(at) = table.reference_index(&head.range())
        && let Some((_, binding)) = table.read(at, || identifier(head).into_owned()).binding()
        && binding.import.is_none()
        && matches!(
            binding.site.form,
            Form::Assignment | Form::Annotated | Form::Named
        )
    {
        return None;
    }
    let receiver = receiver.filter(|receiver| {
        !expr.is_identifier() && matches!(receiver.parameter.as_str(), "self" | "cls")
    });
    follow(table, names, chains, path, root, expression, receiver, Vec::new(), 0)
}

/// A reference `x.attribute` of a parameter `binding` of a declared type.
#[allow(clippy::too_many_arguments)]
fn declared_parameter_reference<'r, 't, S: Syntax<'r>>(
    table: &Resolver<'t>,
    names: &mut NameTree<'t>,
    chains: &mut Chains<S>,
    path: Option<&ModulePath>,
    root: &S,
    attribute: &str,
    binding: &Binding,
    parameter_owner: Option<u32>,
) -> Option<Found> {
    let parameter = binding.site.node?.locate(root)?;
    if parameter_owner.is_some_and(|owner| {
        parameter
            .ancestors()
            .find(|node| node.kind() == "function_definition")
            .is_none_or(|node| node.range().start != owner as usize)
    }) {
        return None;
    }
    if parameter.children().any(|child| {
        matches!(
            child.kind().as_ref(),
            "list_splat_pattern" | "dictionary_splat_pattern"
        )
    }) || parameter.parent().is_some_and(|parameters| {
        parameters.children().any(|child| {
            child.kind() == "positional_separator" && child.range().start > parameter.range().end
        })
    }) {
        return None;
    }
    let annotation = binding.site.annotation?.locate(root)?;
    if let Some(module) = path.and_then(ModulePath::import_name) {
        let annotation = annotation_reference(&annotation.text());
        let name = annotation.strip_prefix("<annotation>.")?;
        let module = names.path(ROOT, &module);
        let types = names.child(module, "<type>");
        let name = names.path(types, name);
        return Some(Found::Name(names.child(name, attribute)));
    }
    let ty = declared_type(table, names, chains, path, root, &annotation)?;
    Some(match ty {
        Found::Name(name) => Found::Name(names.child(name, attribute)),
        Found::Local(site, mut tail) => {
            tail.push(attribute.to_owned());
            Found::Local(site, tail)
        }
        Found::Open => Found::Open,
    })
}

fn annotation_reference(text: &str) -> String {
    let name = text.split(['[', '|']).next().unwrap_or("").trim();
    if name.contains('.') {
        return crate::code_rule_dsl::calls::contracts::UNRESOLVED_TYPE.to_owned();
    }
    format!("<annotation>.{name}")
}

fn declared_type<'r, 't, S: Syntax<'r>>(
    table: &Resolver<'t>,
    names: &mut NameTree<'t>,
    chains: &mut Chains<S>,
    path: Option<&ModulePath>,
    root: &S,
    annotation: &S,
) -> Option<Found> {
    let text = annotation.text();
    let name = text.split(['[', '|']).next()?.trim();
    // A forward string or qualified expression does not declare a module binding.
    let chain = table.get().bindings.of(0, name)?;
    let ty = chain.last()?;
    if !matches!(
        ty.import,
        Some(Import::Definition | Import::Qualified(_) | Import::Relative { .. })
    ) {
        return None;
    }
    bound(table, names, chains, path, root, ty, Vec::new(), None, 0)
}

/// What one binding makes a callee with attribute names `tail`.
fn bound<'r, 't, S: Syntax<'r>>(
    table: &Resolver<'t>,
    names: &mut NameTree<'t>,
    chains: &mut Chains<S>,
    path: Option<&ModulePath>,
    root: &S,
    binding: &'t Binding,
    tail: Vec<String>,
    receiver: Option<&Receiver>,
    depth: u8,
) -> Option<Found> {
    Some(match (&binding.import, binding.site.form) {
        (Some(Import::Qualified(qualified)), _) => {
            let qualified = names.import_path(qualified);
            Found::Name(names.tail(qualified, &tail))
        }
        (Some(Import::Relative { level, rest }), _) => {
            match path.and_then(|path| path.relative(*level, rest, &[])) {
                Some(name) => {
                    let name = names.path(ROOT, &name);
                    Found::Name(names.tail(name, &tail))
                }
                None => Found::Open,
            }
        }
        (Some(Import::Definition), _) => match binding.site.node {
            Some(node) => Found::Local(node.start, tail),
            None => Found::Open,
        },
        (None, Form::Assignment | Form::Annotated | Form::Named) if depth < MAX_FOLLOW => {
            match binding
                .site
                .value
                .and_then(|value| value.locate(root))
            {
                Some(value) => {
                    let value = chains.of(&value);
                    return follow(table, names, chains, path, root, value, receiver, tail, depth + 1);
                }
                None => Found::Open,
            }
        }
        _ => Found::Open,
    })
}

/// Whether a read in scope `from` of a binding of scope `to` lies in a function or lambda nested
/// in `to`, which runs after `to`'s body (Ruff's deferred reading).
fn crosses_function(table: &ScopeTable, from: u32, to: u32) -> bool {
    let mut current = Some(from);
    while let Some(index) = current.filter(|index| *index != to) {
        let scope = &table.scopes[index as usize];
        if matches!(scope.kind, ScopeKind::Function | ScopeKind::Lambda) {
            return true;
        }
        current = scope.parent;
    }
    false
}

/// The bindings of a name that may be its last once the scope's body has run: those from the
/// last that runs whenever the body does (`unconditional`). A bare annotation binds nothing; a
/// binding made from a function body (`global`, `nonlocal`) may run at any time.
fn last_bindings<'r, S: Syntax<'r>>(root: &S, bindings: &[Binding]) -> Vec<usize> {
    let mut last = Vec::new();
    if let [only] = bindings {
        if !only.is_annotation() {
            last.push(0);
        }
        return last;
    }
    for (at, binding) in bindings.iter().enumerate() {
        if binding.is_annotation() {
            continue;
        }
        if !binding.deferred && !binding.outer && unconditional(root, binding) {
            last.clear();
        }
        last.push(at);
    }
    last
}

/// Whether `binding`'s statement runs whenever its scope's body runs to its end: no branch, loop,
/// `try`, `with` or `match` lies between it and the scope.
fn unconditional<'r, S: Syntax<'r>>(root: &S, binding: &Binding) -> bool {
    let Some(site) = binding.site.node.and_then(|site| site.locate(root)) else {
        return false;
    };
    for ancestor in site.ancestors() {
        let kind = ancestor.kind();
        if matches!(
            kind.as_ref(),
            "module" | "function_definition" | "class_definition" | "lambda"
        ) {
            return true;
        }
        if CONDITIONAL.contains(&kind.as_ref()) {
            return false;
        }
    }
    true
}

/// Whether `node` lies in a loop of the function, class or module whose body holds it.
fn in_loop<'r, S: Syntax<'r>>(node: &S) -> bool {
    for ancestor in node.ancestors() {
        match ancestor.kind().as_ref() {
            "for_statement" | "while_statement" => return true,
            "function_definition" | "class_definition" | "lambda" | "module" => return false,
            _ => {}
        }
    }
    false
}

/// The node of `kind` spanning exactly `range`.
fn node_at<'r, S: Syntax<'r>>(
    root: &S,
    range: std::ops::Range<usize>,
    kind: &str,
) -> Option<S> {
    let mut node = root.clone();
    loop {
        if node.range() == range && node.kind() == kind {
            return Some(node);
        }
        let inner = node.children().find(|child| {
            let span = child.range();
            span.start <= range.start && range.end <= span.end
        })?;
        node = inner;
    }
}

/// Whether `function` returns its first parameter, unrebound, on every path: its body ends in a
/// `return`, every `return` returns the parameter, and it neither yields nor binds the name.
fn returns_its_argument<'r, S: Syntax<'r>>(function: &S) -> bool {
    let (Some(parameter), Some(body)) = (first_parameter(function), function.child_by_field_id(fields().body)) else {
        return false;
    };
    let named = |node: &S| -> Vec<S> {
        node.named().filter(|child| !child.kind().ends_with("comment"))
            .collect::<Vec<_>>()
    };
    if named(&body)
        .last()
        .is_none_or(|last| last.kind() != "return_statement")
    {
        return false;
    }
    let is_parameter = |node: Option<S>| {
        node.is_some_and(|node| {
            node.kind() == "identifier" && identifier(&node) == parameter.as_str()
        })
    };
    let mut stack = vec![body];
    while let Some(node) = stack.pop() {
        match node.kind().as_ref() {
            "function_definition" | "class_definition" | "lambda" => {}
            "yield" | "global_statement" | "nonlocal_statement" | "delete_statement" => {
                return false;
            }
            "return_statement" => match named(&node).as_slice() {
                [value] if is_parameter(Some(value.clone())) => {}
                _ => return false,
            },
            "assignment" | "augmented_assignment" | "for_statement"
                if is_parameter(node.child_by_field_id(fields().left)) =>
            {
                return false;
            }
            "named_expression" if is_parameter(node.child_by_field_id(fields().name)) => return false,
            _ => stack.extend(node.children()),
        }
    }
    true
}

fn qualify(base: &str, tail: &[String]) -> String {
    let mut name =
        String::with_capacity(base.len() + tail.iter().map(|t| t.len() + 1).sum::<usize>());
    name.push_str(base);
    for part in tail {
        name.push('.');
        name.push_str(part);
    }
    name
}

fn unparenthesized<'r, S: Syntax<'r>>(node: &S) -> S {
    let mut node = node.clone();
    while node.kind() == "parenthesized_expression" {
        let mut inner = node
            .named().filter(|child| !child.kind().ends_with("comment"));
        let (Some(expression), None) = (inner.next(), inner.next()) else {
            break;
        };
        drop(inner);
        node = expression;
    }
    node
}

fn is_async<'r, S: Syntax<'r>>(function: &S) -> bool {
    function
        .children()
        .next()
        .is_some_and(|first| first.kind() == "async")
}

/// A method's receiver parameter, where the method is not a `@staticmethod`, and whether it is
/// the class: a `@classmethod`'s, or `__new__`'s, `__init_subclass__`'s and
/// `__class_getitem__`'s, which Python passes the class.
fn receiver_parameter<'r, S: Syntax<'r>>(function: &S) -> Option<(String, bool)> {
    let decorators = function
        .parent()
        .filter(|parent| parent.kind() == "decorated_definition")
        .map(|parent| {
            parent
                .children()
                .filter(|child| child.kind() == "decorator")
                .map(|child| {
                    python_name(child.text())
                        .trim_start_matches('@')
                        .trim()
                        .to_owned()
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if decorators
        .iter()
        .any(|decorator| decorator == "staticmethod")
    {
        return None;
    }
    let class_bound = decorators
        .iter()
        .any(|decorator| decorator == "classmethod")
        || function.child_by_field_id(fields().name).is_some_and(|name| {
            matches!(
                identifier(&name).as_ref(),
                "__new__" | "__init_subclass__" | "__class_getitem__"
            )
        });
    Some((first_parameter(function)?, class_bound))
}

/// A function's first parameter, where it is a plain or typed name.
fn first_parameter<'r, S: Syntax<'r>>(function: &S) -> Option<String> {
    let parameters = function.child_by_field_id(fields().parameters)?;
    let first = parameters.named().next()?;
    let name = match first.kind().as_ref() {
        "identifier" => first,
        "typed_parameter" => first.children().find(|c| c.kind() == "identifier")?,
        "default_parameter" | "typed_default_parameter" => first.child_by_field_id(fields().name)?,
        _ => return None,
    };
    Some(identifier(&name).into_owned())
}
