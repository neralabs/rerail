//! One sweep of a file's tree in node order (design "Reference Graph in One Sweep", §5): the loop, generic over the
//! language, which it never names. A language implements [`Sweep`]: what a node opens (its frame, made from its
//! parent's), and what it does once its subtree has been read (`close`). Each handler keeps its own frames, a stack
//! it pushes on `open` and fills where they lie (design "Reference Graph in One Sweep", V6: a frame is never moved);
//! the loop keeps the open nodes, closed down to each node's parent: a node's subtree ends where a node opens whose
//! parent is above it.
//!
//! The loop reads each node once, through `Syntax::preorder_up` (a tape's nodes in order, each whole with its parent
//! from its group's line: no child list is made, and no stack beside the frames'). A language's handlers may look into a node's subtree when it opens (a field, a target's shape), but
//! every node is opened once, in order, whatever the language makes of it: handlers of different jobs (Python's scope
//! table and its summary) run on the same pass.

use rerail_lang::code_rule_dsl::tape::direct::Syntax;

/// A language's handlers on the sweep.
pub trait Sweep<'r, S: Syntax<'r>> {
    type Error;
    /// `node` opens, its parent given (`None` at the root): the handler pushes its frame, its parent's the one below.
    /// Which of its parent's fields the node fills is `node.fills(parent, field)` (design "Reference Graph in One
    /// Sweep", T3): a handler that waits for a child of a field asks each child as it opens rather than looking ahead.
    fn open(&mut self, node: &S, parent: Option<&S>) -> Result<(), Self::Error>;
    /// `node`'s subtree has been read: the handler's top frame is its, and goes.
    fn close(&mut self, node: &S) -> Result<(), Self::Error>;
    /// Whether the handlers do anything with a leaf that is not named (a keyword, a bracket, a comma): where not, the
    /// sweep does not open them (`Syntax::preorder_up`, design "Reference Graph in One Sweep", V1).
    fn unnamed_leaves(&self) -> bool {
        true
    }
}

/// Sweeps `root`'s subtree in node order: each node read with its parent's number (`Syntax::preorder_up`, V5), the
/// open nodes closed down to that parent before it opens.
pub fn sweep<'r, S: Syntax<'r>, W: Sweep<'r, S>>(root: &S, handlers: &mut W) -> Result<(), W::Error> {
    let mut open: Vec<S> = Vec::new();
    for (node, up) in root.preorder_up(handlers.unnamed_leaves()) {
        while open.last().is_some_and(|top| Some(top.node_id()) != up) {
            close_top(&mut open, handlers)?;
        }
        handlers.open(&node, open.last())?;
        open.push(node);
    }
    while !open.is_empty() {
        close_top(&mut open, handlers)?;
    }
    Ok(())
}

#[inline(always)]
fn close_top<'r, S: Syntax<'r>, W: Sweep<'r, S>>(open: &mut Vec<S>, handlers: &mut W) -> Result<(), W::Error> {
    let node = open.pop().expect("an open node");
    handlers.close(&node)
}

/// Two jobs' handlers on one sweep (Python's scope table and its summary): each node opened by `A` then `B`, closed
/// by `B` then `A`.
pub struct Pair<'h, A, B>(pub &'h mut A, pub &'h mut B);

impl<'r, S: Syntax<'r>, A: Sweep<'r, S>, B: Sweep<'r, S, Error = A::Error>> Sweep<'r, S> for Pair<'_, A, B> {
    type Error = A::Error;

    #[inline(always)]
    fn open(&mut self, node: &S, parent: Option<&S>) -> Result<(), A::Error> {
        self.0.open(node, parent)?;
        self.1.open(node, parent)
    }

    #[inline(always)]
    fn close(&mut self, node: &S) -> Result<(), A::Error> {
        self.1.close(node)?;
        self.0.close(node)
    }

    fn unnamed_leaves(&self) -> bool {
        self.0.unnamed_leaves() || self.1.unnamed_leaves()
    }
}

/// No handler: a job swept alone.
pub struct Nothing<E>(std::marker::PhantomData<E>);

impl<E> Default for Nothing<E> {
    fn default() -> Self {
        Nothing(std::marker::PhantomData)
    }
}

impl<'r, S: Syntax<'r>, E> Sweep<'r, S> for Nothing<E> {
    type Error = E;

    fn open(&mut self, _: &S, _: Option<&S>) -> Result<(), E> {
        Ok(())
    }

    fn close(&mut self, _: &S) -> Result<(), E> {
        Ok(())
    }

    fn unnamed_leaves(&self) -> bool {
        false
    }
}
