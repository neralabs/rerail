//! One sweep of a file's tree in node order (design "Reference Graph in One Sweep", §5): the loop, generic over the
//! language, which it never names. A language implements [`Sweep`]: what a node opens (its frame, made from its
//! parent's), and what it does once its subtree has been read (`close`). The frames of the open nodes are a stack
//! popped down to each node's parent: a node's subtree ends where a node opens whose parent is above it.
//!
//! The loop reads each node once, through `Syntax::preorder_up` (a tape's nodes in order, each whole with its parent
//! from its group's line: no child list is made, and no stack beside the frames'). A language's handlers may look into a node's subtree when it opens (a field, a target's shape), but
//! every node is opened once, in order, whatever the language makes of it: handlers of different jobs (Python's scope
//! table and its summary) run on the same pass.

use rerail_lang::code_rule_dsl::tape::direct::Syntax;

/// A language's handlers on the sweep.
pub trait Sweep<'r, S: Syntax<'r>> {
    /// What an open node keeps for its children and its close.
    type Frame;
    type Error;
    /// `node` opens, its parent and the parent's frame given (`None` at the root). Which of its parent's fields the
    /// node fills is `node.fills(parent, field)` (design "Reference Graph in One Sweep", T3): a handler that waits
    /// for a child of a field asks each child as it opens rather than looking ahead.
    fn open(&mut self, node: &S, parent: Option<(&S, &mut Self::Frame)>) -> Result<Self::Frame, Self::Error>;
    /// `node`'s subtree has been read.
    fn close(&mut self, node: &S, frame: Self::Frame, parent: Option<&mut Self::Frame>) -> Result<(), Self::Error>;
    /// Whether the handlers do anything with a leaf that is not named (a keyword, a bracket, a comma): where not, the
    /// sweep does not open them (`Syntax::preorder_up`, design "Reference Graph in One Sweep", V1).
    fn unnamed_leaves(&self) -> bool {
        true
    }
}

/// Sweeps `root`'s subtree in node order: each node read with its parent's number (`Syntax::preorder_up`, V5), the
/// open nodes closed down to that parent before it opens.
pub fn sweep<'r, S: Syntax<'r>, W: Sweep<'r, S>>(root: &S, handlers: &mut W) -> Result<(), W::Error> {
    let mut open: Vec<(S, W::Frame)> = Vec::new();
    for (node, up) in root.preorder_up(handlers.unnamed_leaves()) {
        while open.last().is_some_and(|(top, _)| Some(top.node_id()) != up) {
            close_top(&mut open, handlers)?;
        }
        let frame = handlers.open(&node, open.last_mut().map(|(up, frame)| (&*up, frame)))?;
        open.push((node, frame));
    }
    while !open.is_empty() {
        close_top(&mut open, handlers)?;
    }
    Ok(())
}

#[inline(always)]
fn close_top<'r, S: Syntax<'r>, W: Sweep<'r, S>>(open: &mut Vec<(S, W::Frame)>, handlers: &mut W) -> Result<(), W::Error> {
    let (node, frame) = open.pop().expect("an open node");
    handlers.close(&node, frame, open.last_mut().map(|(_, frame)| frame))
}

/// Two jobs' handlers on one sweep (Python's scope table and its summary): each node opened by `A` then `B`, closed
/// by `B` then `A`.
pub struct Pair<'h, A, B>(pub &'h mut A, pub &'h mut B);

impl<'r, S: Syntax<'r>, A: Sweep<'r, S>, B: Sweep<'r, S, Error = A::Error>> Sweep<'r, S> for Pair<'_, A, B> {
    type Frame = (A::Frame, B::Frame);
    type Error = A::Error;

    #[inline(always)]
    fn open(&mut self, node: &S, parent: Option<(&S, &mut Self::Frame)>) -> Result<Self::Frame, A::Error> {
        let (a, b) = match parent {
            Some((up, (a, b))) => (Some((up, a)), Some((up, b))),
            None => (None, None),
        };
        let a = self.0.open(node, a)?;
        Ok((a, self.1.open(node, b)?))
    }

    #[inline(always)]
    fn close(&mut self, node: &S, (a, b): Self::Frame, parent: Option<&mut Self::Frame>) -> Result<(), A::Error> {
        let (pa, pb) = match parent {
            Some((pa, pb)) => (Some(pa), Some(pb)),
            None => (None, None),
        };
        self.1.close(node, b, pb)?;
        self.0.close(node, a, pa)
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
    type Frame = ();
    type Error = E;

    fn open(&mut self, _: &S, _: Option<(&S, &mut ())>) -> Result<(), E> {
        Ok(())
    }

    fn close(&mut self, _: &S, _: (), _: Option<&mut ()>) -> Result<(), E> {
        Ok(())
    }

    fn unnamed_leaves(&self) -> bool {
        false
    }
}
