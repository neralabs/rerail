//! A document's tape read directly (design "Reference Graph in One Sweep", §1): a node is its number and its code,
//! read through the tape's own format (`with_tape!`: one dispatch a document), not through ast-grep's `Node` over
//! `TapeNode` (a format dispatch, an entry decoded and a wrapper a question).
//!
//! [`Syntax`] is what a reader of a tree asks of a node, answered by both: ast-grep's `Node` (any document) and
//! [`TNode`] (a tape's, directly). A reader written over `Syntax` (Python's scope table, its summary) runs on either,
//! the same code; a tape's document takes the direct one.

use super::{CODE_ERROR, ERROR_SYMBOL, Grammar, NONE, TapeDoc};
use ast_grep_core::{Doc, Node};
use rerail_tape_format::tape::EntryRef;
/// The tape's API, which `OnDirect::on` is generic over.
pub use rerail_tape_format::tape::Tape;
use std::borrow::Cow;
use std::ops::Range;

/// What a reader of a syntax tree asks of a node: its kind, span, text, parent and children.
pub trait Syntax<'r>: Clone {
    /// The node's kind's symbol in its grammar (an error node's `ERROR_SYMBOL`).
    fn kind_id(&self) -> u16;
    /// The node's kind's name (its alias's, where it has one).
    fn kind(&self) -> Cow<'_, str>;
    fn is_named(&self) -> bool;
    fn range(&self) -> Range<usize>;
    fn text(&self) -> Cow<'r, str>;
    /// The node's number in its document: equal for the same node.
    fn node_id(&self) -> usize;
    fn parent(&self) -> Option<Self>;
    fn children(&self) -> impl Iterator<Item = Self> + '_;
    /// The named children (`tree::Tree::named`).
    fn named(&self) -> impl Iterator<Item = Self> + '_ {
        self.children().filter(Self::is_named)
    }
    /// The first child filling field `id` (0: none).
    fn child_by_field_id(&self, id: u16) -> Option<Self>;
    /// The first child filling the field named `name`.
    fn field(&self, name: &str) -> Option<Self>;
    /// The children filling the field named `name`.
    fn field_children(&self, name: &str) -> impl Iterator<Item = Self> + '_;
    /// The next sibling as Tree-sitter steps: past zero-width ones at this node's end.
    fn next(&self) -> Option<Self>;
    /// The root of the node's document.
    fn document(&self) -> Self;
    /// The subtree in preorder, this node first, each node with its depth below this one (0 for this node): every
    /// child, named or not, in order, as `children` gives them.
    fn preorder(&self) -> impl Iterator<Item = (Self, u32)> + '_ {
        let mut stack = vec![(self.clone(), 0u32)];
        std::iter::from_fn(move || {
            let (node, depth) = stack.pop()?;
            let before = stack.len();
            stack.extend(node.children().map(|child| (child, depth + 1)));
            stack[before..].reverse();
            Some((node, depth))
        })
    }
    /// The parent, its parent, and so on.
    fn ancestors(&self) -> impl Iterator<Item = Self> + '_ {
        std::iter::successors(self.parent(), Self::parent)
    }
    /// The node of span `start..end` and kind `kind` in this subtree (`value::NodeRef::find`): a descent through
    /// the children that cover the span, back where one leads nowhere.
    fn locate(&self, start: usize, end: usize, kind: u16) -> Option<Self> {
        let covers = |child: &Self| {
            let range = child.range();
            range.start <= start && end <= range.end && range.start < range.end
        };
        let covering = |node: &Self, from: usize| node.children().enumerate().skip(from).find(|(_, child)| covers(child));
        let mut pending: Vec<(Self, usize)> = Vec::new();
        let mut node = self.clone();
        loop {
            let range = node.range();
            if range.start == start && range.end == end && node.kind_id() == kind {
                return Some(node);
            }
            let mut next = covering(&node, 0);
            let mut parent = node;
            node = loop {
                match next {
                    Some((at, child)) => {
                        pending.push((parent, at + 1));
                        break child;
                    }
                    None => {
                        let (up, from) = pending.pop()?;
                        next = covering(&up, from);
                        parent = up;
                    }
                }
            };
        }
    }
}

impl<'r, D: Doc> Syntax<'r> for Node<'r, D> {
    fn kind_id(&self) -> u16 {
        Node::kind_id(self)
    }
    fn kind(&self) -> Cow<'_, str> {
        Node::kind(self)
    }
    fn is_named(&self) -> bool {
        Node::is_named(self)
    }
    fn range(&self) -> Range<usize> {
        Node::range(self)
    }
    fn text(&self) -> Cow<'r, str> {
        Node::text(self)
    }
    fn node_id(&self) -> usize {
        Node::node_id(self)
    }
    fn parent(&self) -> Option<Self> {
        Node::parent(self)
    }
    fn children(&self) -> impl Iterator<Item = Self> + '_ {
        Node::children(self)
    }
    fn child_by_field_id(&self, id: u16) -> Option<Self> {
        if id == 0 { None } else { Node::child_by_field_id(self, id) }
    }
    fn field(&self, name: &str) -> Option<Self> {
        Node::field(self, name)
    }
    fn field_children(&self, name: &str) -> impl Iterator<Item = Self> + '_ {
        Node::field_children(self, name)
    }
    fn next(&self) -> Option<Self> {
        Node::next(self)
    }
    fn document(&self) -> Self {
        Node::root(self).root()
    }
}

/// A document's tape as its own format's type, with what its nodes' answers read: its grammar and source.
pub struct Direct<'a, T: Tape> {
    pub tape: &'a T,
    grammar: &'a Grammar,
    source: &'a str,
}

/// What runs on a document's tape read directly (`TapeDoc::direct`): compiled for each format.
pub trait OnDirect {
    type Out;
    fn on<T: Tape>(self, root: TNode<'_, T>) -> Self::Out;
}

impl TapeDoc {
    /// `f` over this document's root, read directly: one dispatch on the tape's format for the document.
    pub fn direct<F: OnDirect>(&self, f: F) -> F::Out {
        let (grammar, source) = (&*self.grammar, &self.source[..]);
        rerail_tape_format::with_tape!(self.held.reader(), |t| {
            let d = Direct { tape: t, grammar, source };
            f.on(TNode::root(&d))
        })
    }
}

/// A node of a tape read directly: its number, its code (read once) and its parent where the step that reached it
/// knew it (`NONE` at the root, `UNKNOWN` where not known: the tape is asked).
pub struct TNode<'a, T: Tape> {
    d: &'a Direct<'a, T>,
    index: u32,
    up: u32,
    code: u32,
}

impl<T: Tape> Clone for TNode<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: Tape> Copy for TNode<'_, T> {}

const UNKNOWN: u32 = u32::MAX - 1;

impl<'a, T: Tape> TNode<'a, T> {
    fn root(d: &'a Direct<'a, T>) -> Self {
        Self { d, index: 0, up: NONE, code: d.tape.code(0) }
    }
    #[inline]
    fn at(&self, index: u32, up: u32) -> Self {
        Self { d: self.d, index, up, code: self.d.tape.code(index as usize) }
    }
    #[inline]
    fn entry(&self) -> EntryRef<'a> {
        self.d.tape.table().entry(self.code)
    }
    /// The field this node fills in its parent (0: none).
    #[inline]
    pub fn field_id(&self) -> u16 {
        self.entry().field
    }
    /// The node numbered `index` in this node's document.
    pub fn node(&self, index: u32) -> Self {
        self.at(index, if index == 0 { NONE } else { UNKNOWN })
    }
    fn up(&self) -> u32 {
        if self.up != UNKNOWN {
            return self.up;
        }
        self.d.tape.parent(self.index as usize).map_or(NONE, |p| p as u32)
    }
    fn end(&self) -> u64 {
        self.d.tape.end(self.index as usize)
    }
    fn next_sibling(&self) -> Option<Self> {
        let parent = self.up();
        if parent == NONE {
            return None;
        }
        let end = self.d.tape.subtree_end(parent as usize);
        self.d.tape.next_sibling(self.index as usize, end).map(|n| self.at(n as u32, parent))
    }
}

impl<'a, T: Tape> Syntax<'a> for TNode<'a, T> {
    #[inline]
    fn kind_id(&self) -> u16 {
        let e = self.entry();
        if e.flags & CODE_ERROR != 0 { ERROR_SYMBOL } else { e.kind }
    }
    fn kind(&self) -> Cow<'_, str> {
        let e = self.entry();
        Cow::Borrowed(e.alias.map_or_else(|| self.d.grammar.kind_name(self.kind_id()).expect("validated grammar symbol"), |alias| alias.0))
    }
    #[inline]
    fn is_named(&self) -> bool {
        let e = self.entry();
        e.alias.map_or_else(|| self.d.grammar.kind_is_named(self.kind_id()), |alias| alias.1)
    }
    #[inline]
    fn range(&self) -> Range<usize> {
        let t = self.d.tape;
        let start = t.start(self.index as usize);
        start as usize..t.end_with_start(self.index as usize, start) as usize
    }
    fn text(&self) -> Cow<'a, str> {
        Cow::Borrowed(&self.d.source[self.range()])
    }
    fn node_id(&self) -> usize {
        self.index as usize
    }
    fn document(&self) -> Self {
        self.node(0)
    }
    /// A tape's subtree is the ids from this node to its subtree's end: read in order, the open ancestors on a stack
    /// (each with where its subtree ends) give each node its parent and depth, no child list made.
    fn preorder(&self) -> impl Iterator<Item = (Self, u32)> + '_ {
        let t = self.d.tape;
        let first = self.index as usize;
        let end = t.subtree_end(first);
        // Open ancestors: (index, subtree end).
        let mut open: Vec<(u32, usize)> = Vec::new();
        let me = *self;
        (first..end).map(move |i| {
            while open.last().is_some_and(|&(_, end)| i >= end) {
                open.pop();
            }
            let node = if i == first { me } else { me.at(i as u32, open.last().map_or(NONE, |&(p, _)| p)) };
            let depth = open.len() as u32;
            open.push((i as u32, t.subtree_end(i)));
            (node, depth)
        })
    }
    fn parent(&self) -> Option<Self> {
        let parent = self.up();
        (parent != NONE).then(|| self.at(parent, UNKNOWN))
    }
    fn children(&self) -> impl Iterator<Item = Self> + '_ {
        let (t, index) = (self.d.tape, self.index as usize);
        let end = t.subtree_end(index);
        let me = *self;
        std::iter::successors(t.first_child(index), move |&c| t.next_sibling(c, end)).map(move |c| me.at(c as u32, me.index))
    }
    fn child_by_field_id(&self, id: u16) -> Option<Self> {
        if id == 0 {
            return None;
        }
        self.children().find(|child| child.field_id() == id)
    }
    fn field(&self, name: &str) -> Option<Self> {
        self.child_by_field_id(self.d.grammar.field_code(name)?)
    }
    fn field_children(&self, name: &str) -> impl Iterator<Item = Self> + '_ {
        let id = self.d.grammar.field_code(name).unwrap_or(0);
        self.children().filter(move |child| id != 0 && child.field_id() == id)
    }
    /// In a tape, nodes are in order of start, outer first: the first node at `start` is found by bisection.
    fn locate(&self, start: usize, end: usize, kind: u16) -> Option<Self> {
        let t = self.d.tape;
        let first = self.index as usize;
        let subtree_end = t.subtree_end(first);
        let (mut low, mut high) = (first, subtree_end);
        while low < high {
            let middle = low + (high - low) / 2;
            if (t.start(middle) as usize) < start {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        (low..subtree_end)
            .take_while(|&i| t.start(i) as usize == start)
            .map(|i| self.node(i as u32))
            .find(|node| node.range().end == end && node.kind_id() == kind)
    }
    fn next(&self) -> Option<Self> {
        let end = self.end();
        let mut next = self.next_sibling();
        while let Some(node) = next {
            if node.end() > end {
                return Some(node);
            }
            next = node.next_sibling();
        }
        None
    }
}
