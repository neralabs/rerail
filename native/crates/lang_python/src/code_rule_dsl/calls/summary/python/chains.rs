//! Expressions as the summary's resolution reads them (design "Reference Graph in One Sweep", R6): an expression's
//! head (the name, literal or call its attributes are read from) and its attribute names, innermost first. The sweep's
//! recorder makes one for each node it records, as the node's parts are swept (`Chains::attribute`, `wrap`, `leaf`);
//! `Chains::of` makes the same from the tape for a node no event holds (a binding's value, a decorator, a base). `follow`
//! and `follow_reference` read only these.

use super::{identifier, unparenthesized};
use crate::code_rule_dsl::language::GrammarDialect;
use crate::code_rule_dsl::scope::Grammar;
use rerail_lang::code_rule_dsl::tape::direct::Syntax;
use std::sync::OnceLock;

/// No expression.
pub(super) const NO_EXPR: u32 = u32::MAX;

/// What a node's kind is to an expression's reading.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Shape {
    Identifier,
    Attribute,
    Call,
    Parenthesized,
    /// A literal, whose methods are its builtin type's.
    Literal,
    /// `for` and `while` statements.
    Loop,
    /// Functions, classes, lambdas and the module: a loop around them is not around what they hold.
    Function,
    Class,
    Lambda,
    Module,
    Comment,
    #[default]
    Other,
}

fn shape(kind: &str) -> Shape {
    match kind {
        "identifier" => Shape::Identifier,
        "attribute" => Shape::Attribute,
        "call" => Shape::Call,
        "parenthesized_expression" => Shape::Parenthesized,
        "string" | "concatenated_string" | "integer" | "float" | "true" | "false" | "none" | "ellipsis" | "list"
        | "dictionary" | "set" | "tuple" | "list_comprehension" | "dictionary_comprehension" | "set_comprehension"
        | "generator_expression" => Shape::Literal,
        "for_statement" | "while_statement" => Shape::Loop,
        "function_definition" => Shape::Function,
        "class_definition" => Shape::Class,
        "lambda" => Shape::Lambda,
        "module" => Shape::Module,
        kind if kind.ends_with("comment") => Shape::Comment,
        _ => Shape::Other,
    }
}

/// The kinds' shapes, by kind id.
pub(super) fn shapes() -> &'static Grammar<Shape> {
    static SHAPES: OnceLock<Grammar<Shape>> = OnceLock::new();
    SHAPES.get_or_init(|| Grammar::new(GrammarDialect::Python, shape))
}

pub(super) fn shape_of<'r, S: Syntax<'r>>(node: &S) -> Shape {
    shapes().tag_of(node.kind_id())
}

impl Shape {
    /// A loop around a node of this shape holds what it holds; a scope's parts are outside it.
    pub(super) fn loops(self, outer: bool) -> bool {
        match self {
            Shape::Loop => true,
            Shape::Function | Shape::Class | Shape::Lambda | Shape::Module => false,
            _ => outer,
        }
    }
}

/// Where an expression's attributes are read from, past any parentheses.
#[derive(Clone)]
pub(super) enum Head<S> {
    /// A name; `in_loop`, whether a loop holds it in its scope (`None`: not yet known, `in_loop` reads the tape).
    Identifier { node: S, in_loop: Option<bool> },
    Literal,
    /// A call (its function decides `super()`).
    Call { call: S },
    /// Any other value (a subscript, a lambda, a parenthesized group of several).
    Other,
    /// An attribute missing its object or its name (a tree with errors).
    Broken,
}

#[derive(Clone)]
pub(super) struct Expr<S> {
    pub(super) head: Head<S>,
    /// The attribute names, innermost first: a span of `Chains::links`.
    tail: (u32, u32),
    /// How many of the attributes, from the outermost, read an object that is not parenthesized.
    pub(super) plain: u32,
    /// The expression is itself parenthesized.
    pub(super) parenthesized: bool,
}

impl<S> Expr<S> {
    pub(super) fn len(&self) -> u32 {
        self.tail.1 - self.tail.0
    }

    /// The expression is a bare name (`x`, not `(x)` nor `x.y`).
    pub(super) fn is_identifier(&self) -> bool {
        !self.parenthesized && self.len() == 0 && matches!(self.head, Head::Identifier { .. })
    }

    /// The expression is an attribute of a bare name (`x.y`).
    pub(super) fn of_identifier(&self) -> bool {
        !self.parenthesized && self.len() == 1 && self.plain >= 1 && matches!(self.head, Head::Identifier { .. })
    }

    /// The head's name node, where it is one.
    pub(super) fn name(&self) -> Option<&S> {
        match &self.head {
            Head::Identifier { node, .. } => Some(node),
            _ => None,
        }
    }
}

/// The expressions of one file (or one query), and their attribute names.
pub(super) struct Chains<S> {
    exprs: Vec<Expr<S>>,
    /// Attribute names' spans in `text`; an expression's tail is a run of them.
    links: Vec<(u32, u32)>,
    text: String,
}

impl<S> Default for Chains<S> {
    fn default() -> Self {
        Chains { exprs: Vec::new(), links: Vec::new(), text: String::new() }
    }
}

impl<'r, S: Syntax<'r>> Chains<S> {
    /// Room for `exprs` expressions.
    pub(super) fn reserve(&mut self, exprs: usize) {
        self.exprs.reserve(exprs);
    }

    pub(super) fn get(&self, expr: u32) -> &Expr<S> {
        &self.exprs[expr as usize]
    }

    /// The expression's `at`-th attribute name, innermost first.
    pub(super) fn link(&self, expr: &Expr<S>, at: u32) -> &str {
        let (start, end) = self.links[(expr.tail.0 + at) as usize];
        &self.text[start as usize..end as usize]
    }

    /// The attribute names, innermost first.
    pub(super) fn tail(&self, expr: &Expr<S>) -> Vec<String> {
        (0..expr.len()).map(|at| self.link(expr, at).to_owned()).collect()
    }

    fn push(&mut self, expr: Expr<S>) -> u32 {
        self.exprs.push(expr);
        (self.exprs.len() - 1) as u32
    }

    /// An attribute name's text, kept.
    pub(super) fn name(&mut self, node: &S) -> (u32, u32) {
        let start = self.text.len() as u32;
        self.text.push_str(&identifier(node));
        (start, self.text.len() as u32)
    }

    /// An expression that is no attribute and no parenthesized one: by its shape.
    pub(super) fn leaf(&mut self, node: &S, shape: Shape, in_loop: Option<bool>) -> u32 {
        let head = match shape {
            Shape::Identifier => Head::Identifier { node: node.clone(), in_loop },
            Shape::Literal => Head::Literal,
            Shape::Call => Head::Call { call: node.clone() },
            _ => Head::Other,
        };
        let at = self.links.len() as u32;
        self.push(Expr { head, tail: (at, at), plain: 0, parenthesized: false })
    }

    /// The attribute `name` of `object` (`NO_EXPR`, or no name: a broken one).
    pub(super) fn attribute(&mut self, object: u32, name: Option<(u32, u32)>) -> u32 {
        let at = self.links.len() as u32;
        let (Some(name), true) = (name, object != NO_EXPR) else {
            return self.push(Expr { head: Head::Broken, tail: (at, at), plain: 0, parenthesized: false });
        };
        let inner = self.exprs[object as usize].clone();
        if matches!(inner.head, Head::Broken) {
            return self.push(Expr { head: Head::Broken, tail: (at, at), plain: 0, parenthesized: false });
        }
        self.links.extend_from_within(inner.tail.0 as usize..inner.tail.1 as usize);
        self.links.push(name);
        let plain = if inner.parenthesized { 0 } else { inner.plain + 1 };
        self.push(Expr { head: inner.head, tail: (at, self.links.len() as u32), plain, parenthesized: false })
    }

    /// A parenthesized expression of `children` named parts, the last `inner`: that part, parenthesized, when it is
    /// the only one; itself, a value, otherwise.
    pub(super) fn wrap(&mut self, children: u32, inner: u32) -> u32 {
        if children == 1 && inner != NO_EXPR {
            let mut expr = self.exprs[inner as usize].clone();
            expr.parenthesized = true;
            return self.push(expr);
        }
        let at = self.links.len() as u32;
        self.push(Expr { head: Head::Other, tail: (at, at), plain: 0, parenthesized: true })
    }

    /// `node`'s expression, read from the tape: what the recorder makes of it as the sweep passes its parts.
    pub(super) fn of(&mut self, node: &S) -> u32 {
        let parenthesized = shape_of(node) == Shape::Parenthesized;
        let mut head = unparenthesized(node);
        let mut names = Vec::new();
        // Whether each attribute's object, outermost first, is parenthesized.
        let mut wrapped = Vec::new();
        while shape_of(&head) == Shape::Attribute {
            let (Some(attribute), Some(object)) = (
                head.child_by_field_id(super::fields().attribute),
                head.child_by_field_id(super::fields().object),
            ) else {
                let at = self.links.len() as u32;
                return self.push(Expr { head: Head::Broken, tail: (at, at), plain: 0, parenthesized });
            };
            names.push(attribute);
            wrapped.push(shape_of(&object) == Shape::Parenthesized);
            head = unparenthesized(&object);
        }
        let shape = shape_of(&head);
        let at = self.links.len() as u32;
        for name in names.iter().rev() {
            let name = self.name(name);
            self.links.push(name);
        }
        let plain = wrapped.iter().take_while(|wrapped| !**wrapped).count() as u32;
        let head = match shape {
            Shape::Identifier => Head::Identifier { node: head, in_loop: None },
            Shape::Literal => Head::Literal,
            Shape::Call => Head::Call { call: head },
            _ => Head::Other,
        };
        self.push(Expr { head, tail: (at, self.links.len() as u32), plain, parenthesized })
    }

    /// Whether two expressions read the same (the recorder's against `of`'s).
    pub(super) fn same(&self, a: u32, b: u32) -> bool {
        let (x, y) = (self.get(a), self.get(b));
        let heads = match (&x.head, &y.head) {
            (Head::Identifier { node: m, in_loop: i }, Head::Identifier { node: n, in_loop: j }) => {
                m.node_id() == n.node_id()
                    && i.unwrap_or_else(|| super::in_loop(m)) == j.unwrap_or_else(|| super::in_loop(n))
            }
            (Head::Call { call: f }, Head::Call { call: g }) => f.node_id() == g.node_id(),
            (Head::Literal, Head::Literal) | (Head::Other, Head::Other) | (Head::Broken, Head::Broken) => true,
            _ => false,
        };
        heads
            && x.plain == y.plain
            && x.parenthesized == y.parenthesized
            && x.len() == y.len()
            && (0..x.len()).all(|at| self.link(x, at) == self.link(y, at))
    }
}
