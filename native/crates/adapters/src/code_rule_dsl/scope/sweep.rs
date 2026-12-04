//! One sweep of a file's tree in node order (design "Reference Graph in One Sweep", §5): the loop, generic over the
//! language, which it never names. A language implements [`Sweep`]: what a node opens (its frame, made from its
//! parent's), and what it does once its subtree has been read (`close`). The frames of the open nodes are a stack
//! popped by depth: a node's subtree ends where the next node is no deeper than it.
//!
//! The loop reads each node once, through `Syntax::preorder` (a tape's ids in order, its parents on a stack: no child
//! list is made). A language's handlers may look into a node's subtree when it opens (a field, a target's shape), but
//! every node is opened once, in order, whatever the language makes of it: handlers of different jobs (Python's scope
//! table and its summary) run on the same pass.

use rerail_lang::code_rule_dsl::tape::direct::Syntax;

/// A language's handlers on the sweep.
pub trait Sweep<'r, S: Syntax<'r>> {
    /// What an open node keeps for its children and its close.
    type Frame;
    type Error;
    /// `node` opens, its parent's frame given (`None` at the root, which `top` frames).
    fn open(&mut self, node: &S, parent: Option<&mut Self::Frame>) -> Result<Self::Frame, Self::Error>;
    /// `node`'s subtree has been read.
    fn close(&mut self, node: &S, frame: Self::Frame, parent: Option<&mut Self::Frame>) -> Result<(), Self::Error>;
}

/// Sweeps `root`'s subtree in node order.
pub fn sweep<'r, S: Syntax<'r>, W: Sweep<'r, S>>(root: &S, handlers: &mut W) -> Result<(), W::Error> {
    let mut open: Vec<(S, u32, W::Frame)> = Vec::new();
    for (node, depth) in root.preorder() {
        while open.last().is_some_and(|&(_, at, _)| at >= depth) {
            close_top(&mut open, handlers)?;
        }
        let frame = handlers.open(&node, open.last_mut().map(|(_, _, frame)| frame))?;
        open.push((node, depth, frame));
    }
    while !open.is_empty() {
        close_top(&mut open, handlers)?;
    }
    Ok(())
}

fn close_top<'r, S: Syntax<'r>, W: Sweep<'r, S>>(open: &mut Vec<(S, u32, W::Frame)>, handlers: &mut W) -> Result<(), W::Error> {
    let (node, _, frame) = open.pop().expect("an open node");
    handlers.close(&node, frame, open.last_mut().map(|(_, _, frame)| frame))
}
