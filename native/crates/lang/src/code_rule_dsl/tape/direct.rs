//! A document's tape read directly (design "Reference Graph in One Sweep", §1): a node is its number and its code,
//! read through the tape's own format (`with_tape!`: one dispatch a document), not through ast-grep's `Node` over
//! `TapeNode` (a format dispatch, an entry decoded and a wrapper a question).
//!
//! [`Syntax`] is what a reader of a tree asks of a node, answered by both: ast-grep's `Node` (any document) and
//! [`TNode`] (a tape's, directly). A reader written over `Syntax` (Python's scope table, its summary) runs on either,
//! the same code; a tape's document takes the direct one.

use super::{CODE_ERROR, ERROR_SYMBOL, Grammar, NONE, TapeDoc};
use ast_grep_core::{Doc, Node};
use rerail_tape_format::tape::{EntryRef, FACT_ALIAS, FACT_ALIAS_NAMED};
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
    /// The nodes of this node's subtree, where a reader knows them without reading it (a tape's: its subtree's ids);
    /// `None` where not. What a handler sizes its records by (design "Reference Graph in One Sweep", V6).
    fn subtree_len(&self) -> Option<usize> {
        None
    }
    /// Whether the document's source is all ASCII, so any text of it is (design "Reference Graph in One Sweep", V3):
    /// where a reader knows it; `false` where not.
    fn ascii(&self) -> bool {
        false
    }
    fn parent(&self) -> Option<Self>;
    fn children(&self) -> impl Iterator<Item = Self> + '_;
    /// The named children (`tree::Tree::named`).
    fn named(&self) -> impl Iterator<Item = Self> + '_ {
        self.children().filter(Self::is_named)
    }
    /// The first child filling field `id` (0: none).
    fn child_by_field_id(&self, id: u16) -> Option<Self>;
    /// Whether this node, a child of `parent`, fills field `id` (design "Reference Graph in One Sweep", T3): asked as
    /// the children are read in order, its first `true` is `child_by_field_id`'s child. A tape's node answers from its
    /// own code; another asks its parent.
    fn fills(&self, parent: &Self, id: u16) -> bool {
        id != 0 && parent.child_by_field_id(id).is_some_and(|child| child.node_id() == self.node_id())
    }
    /// The node numbered `id` in this node's subtree, where its document's numbers address nodes (a tape's: T4);
    /// `None` where they do not, or the number is outside the subtree.
    fn node_at(&self, _id: usize) -> Option<Self> {
        None
    }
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
    /// The subtree in preorder, this node first, each node with its parent's number (`None` for this node), and
    /// without the leaves that are not named unless `unnamed_leaves` (design "Reference Graph in One Sweep", V1, V5):
    /// what a sweep reads, closing the open nodes down to a node's parent. Here from `preorder`, the parents by depth.
    fn preorder_up(&self, unnamed_leaves: bool) -> impl Iterator<Item = (Self, Option<usize>)> + '_ {
        let mut by_depth: Vec<usize> = Vec::new();
        self.preorder().filter_map(move |(node, depth)| {
            by_depth.truncate(depth as usize);
            let up = by_depth.last().copied();
            by_depth.push(node.node_id());
            (depth == 0 || unnamed_leaves || node.is_named() || node.children().next().is_some()).then_some((node, up))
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
    /// Whether `source` is all ASCII, checked in vectors the first time a node asks (`Syntax::ascii`).
    ascii: std::cell::OnceCell<bool>,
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
            let d = Direct { tape: t, grammar, source, ascii: std::cell::OnceCell::new() };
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
    /// Its start where the read that reached it had it (a preorder's, T1), else `NO_START`: the tape is asked.
    start: u32,
    /// Its end where that read had it too (`preorder_up`'s, V5), else `NO_START`.
    stop: u32,
}

const NO_START: u32 = u32::MAX;

impl<T: Tape> Clone for TNode<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: Tape> Copy for TNode<'_, T> {}

const UNKNOWN: u32 = u32::MAX - 1;

impl<'a, T: Tape> TNode<'a, T> {
    fn root(d: &'a Direct<'a, T>) -> Self {
        Self { d, index: 0, up: NONE, code: d.tape.code(0), start: NO_START, stop: NO_START }
    }
    #[inline]
    fn at(&self, index: u32, up: u32) -> Self {
        Self { d: self.d, index, up, code: self.d.tape.code(index as usize), start: NO_START, stop: NO_START }
    }
    /// The code's fact word (`CodeTable::facts`, T2).
    #[inline(always)]
    fn facts(&self) -> u64 {
        self.d.tape.table().facts(self.code)
    }
    #[inline]
    fn entry(&self) -> EntryRef<'a> {
        self.d.tape.table().entry(self.code)
    }
    /// The field this node fills in its parent (0: none).
    #[inline]
    pub fn field_id(&self) -> u16 {
        (self.facts() >> 16) as u16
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
        let end = self.d.tape.subtree_end(parent as usize).min(self.d.tape.len());
        self.d.tape.next_sibling(self.index as usize, end).map(|n| self.at(n as u32, parent))
    }
}

impl<'a, T: Tape> Syntax<'a> for TNode<'a, T> {
    #[inline]
    fn kind_id(&self) -> u16 {
        let f = self.facts();
        if (f >> 32) as u8 & CODE_ERROR != 0 { ERROR_SYMBOL } else { f as u16 }
    }
    fn kind(&self) -> Cow<'_, str> {
        if self.facts() & FACT_ALIAS != 0 && let Some(alias) = self.entry().alias {
            return Cow::Borrowed(alias.0);
        }
        Cow::Borrowed(self.d.grammar.kind_name(self.kind_id()).expect("validated grammar symbol"))
    }
    #[inline]
    fn is_named(&self) -> bool {
        let f = self.facts();
        if f & FACT_ALIAS != 0 { f & FACT_ALIAS_NAMED != 0 } else { self.d.grammar.kind_is_named(self.kind_id()) }
    }
    #[inline]
    fn range(&self) -> Range<usize> {
        if self.stop != NO_START {
            return self.start as usize..self.stop as usize;
        }
        let t = self.d.tape;
        let start = if self.start != NO_START { u64::from(self.start) } else { t.start(self.index as usize) };
        start as usize..t.end_with_start(self.index as usize, start) as usize
    }
    fn text(&self) -> Cow<'a, str> {
        Cow::Borrowed(&self.d.source[self.range()])
    }
    #[inline]
    fn subtree_len(&self) -> Option<usize> {
        Some(self.d.tape.subtree_end(self.index as usize) - self.index as usize)
    }
    #[inline]
    fn ascii(&self) -> bool {
        *self.d.ascii.get_or_init(|| rerail_tape_format::reads_bytes::ascii(self.d.source.as_bytes()))
    }
    fn node_id(&self) -> usize {
        self.index as usize
    }
    fn document(&self) -> Self {
        self.node(0)
    }
    #[inline]
    fn fills(&self, _parent: &Self, id: u16) -> bool {
        id != 0 && self.field_id() == id
    }
    #[inline]
    fn node_at(&self, id: usize) -> Option<Self> {
        let first = self.index as usize;
        let end = self.d.tape.subtree_end(first).min(self.d.tape.len());
        (first <= id && id < end).then(|| self.node(id as u32))
    }
    /// A tape's subtree is the ids from this node to its subtree's end: read in order (`Tape::preorder_reads`: each
    /// node's code, subtree end and start, T1), the open ancestors on a stack (each with where its subtree ends) give
    /// each node its parent and depth, no child list made.
    fn preorder(&self) -> impl Iterator<Item = (Self, u32)> + '_ {
        let t = self.d.tape;
        let first = self.index as usize;
        // Open ancestors: (index, subtree end).
        let mut open: Vec<(u32, usize)> = Vec::new();
        let me = *self;
        t.preorder_reads(first).enumerate().map(move |(at, (code, end, start))| {
            let i = first + at;
            while open.last().is_some_and(|&(_, end)| i >= end) {
                open.pop();
            }
            let up = if i == first { me.up } else { open.last().map_or(NONE, |&(p, _)| p) };
            let node = Self { d: me.d, index: i as u32, up, code, start: start as u32, stop: NO_START };
            let depth = open.len() as u32;
            open.push((i as u32, end));
            (node, depth)
        })
    }
    /// The tape's reader gives each node whole, a group at a time (`Tape::preorder_kept`, in vectors on format 17):
    /// its code, span and parent from its line, so no stack of open nodes is kept and `range` reads nothing more.
    /// The unnamed leaves are passed over by the codes that are not named: the language's, made once on its code
    /// table.
    fn preorder_up(&self, unnamed_leaves: bool) -> impl Iterator<Item = (Self, Option<usize>)> + '_ {
        static NOTHING: std::sync::OnceLock<rerail_tape_format::tape::CodeBits> = std::sync::OnceLock::new();
        let (t, d) = (self.d.tape, self.d);
        let pass = if unnamed_leaves {
            NOTHING.get_or_init(|| rerail_tape_format::tape::CodeBits::new(0, |_| false))
        } else {
            t.table().unnamed(|code| {
                let f = t.table().facts(code);
                if f & FACT_ALIAS != 0 {
                    return f & FACT_ALIAS_NAMED == 0;
                }
                let kind = if (f >> 32) as u8 & CODE_ERROR != 0 { ERROR_SYMBOL } else { f as u16 };
                !d.grammar.kind_is_named(kind)
            })
        };
        let first = self.index;
        let me = *self;
        t.preorder_kept(first as usize, pass).map(move |r| {
            let up = if r.id == first { me.up } else { r.parent };
            let node = Self { d: me.d, index: r.id, up, code: r.code, start: r.start, stop: r.stop };
            (node, (r.id != first).then_some(r.parent as usize))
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
