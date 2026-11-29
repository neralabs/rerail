//! A node's definition unit (`def_unit(n, u)`, core.rerail), read once in Rust for every Rust reader: the host's
//! facts (`Projected`) and the views' reads (`view_reads::Doc`: the host executor's and the CPU's join program's).
//! Each gives its tree's few steps (`UnitTree`); the unit is read here, never again in either. The CLIF of the same
//! read (`rerail_clif::view_reads`, `view_unit`) is the JIT's and the kernels', in the same steps.
//!
//! A **unit** is a definition (`UNIT_DEF`: a function, a class, …) with the wrapper that claims it (`UNIT_WRAPPER`: a
//! Python decorator's `decorated_definition`), which is the unit's root. A node's unit is the innermost unit whose root
//! is a strict ancestor of it, a wrapper's own children (its decorators, its definition) left to the unit around it:
//! a node inside a decorator is its definition's, the decorator and the definition themselves are not. A node no unit
//! holds is the document root's; the root has none.
//!
//! Where ids are by definition, a definition starts a granule with its wrapper (`granules::cut`), so a node's unit is
//! its granule's definition, the granules of statements climbed past (`unit_on_granules`): a climb of the granules,
//! not of every ancestor. A document whose granules are all folded into its root (one granule), or numbered in
//! preorder (none), is climbed on the tree (`unit_on_tree`), which gives the same unit
//! (`units_on_granules_are_the_climb`).

use crate::ids::{NONE, Numbering};
use crate::views::{UNIT_DEF as DEF, UNIT_WRAPPER as WRAPPER};

/// The numbered tree a unit is read on: its numbered nodes by number (`l`; the root 0).
pub trait UnitTree {
    /// Numbered node `l`'s parent's number: its tape parent's where that is numbered, else the root's (0, a narrowed
    /// projection's anchor); `NONE` for the root.
    fn parent(&self, l: u32) -> u32;
    /// Numbered node `l`'s granule flags (`UNIT_DEF`, `UNIT_WRAPPER`), by its tape code.
    fn flags(&self, l: u32) -> u8;
    /// The first of numbered node `l`'s numbered children for which `f` holds, in order; `NONE` for none.
    fn first_child(&self, l: u32, f: impl FnMut(u32) -> bool) -> u32;
    /// The numbering whose granule table a unit is climbed on where it has one.
    fn numbering(&self) -> &Numbering;
}

/// A `UnitTree` whose unit's nodes are walked (`each_of_unit`).
pub trait UnitSubtrees: UnitTree {
    /// The numbered nodes of numbered node `l`'s subtree, less `l`.
    fn size(&self, l: u32) -> u32;
    /// Each of numbered node `l`'s numbered children, in order.
    fn each_child(&self, l: u32, f: impl FnMut(u32));
}

/// The definition wrapper `w` claims (its first numbered child that is a definition), if it is a wrapper that claims
/// one.
#[inline]
pub fn claimed(t: &impl UnitTree, w: u32) -> Option<u32> {
    if t.flags(w) & WRAPPER == 0 {
        return None;
    }
    let c = t.first_child(w, |c| t.flags(c) & DEF != 0);
    (c != NONE).then_some(c)
}

/// The definition of the unit rooted at `a`, if a unit's root is there: a definition no wrapper claims, or a
/// wrapper's claimed definition.
#[inline]
pub fn unit_at(t: &impl UnitTree, a: u32) -> Option<u32> {
    if t.flags(a) & DEF != 0 {
        let up = t.parent(a);
        return (up == NONE || claimed(t, up) != Some(a)).then_some(a);
    }
    claimed(t, a)
}

/// Numbered node `l`'s unit (its definition's number), the root (0) where no unit holds it; `None` for the root. On
/// the granules where the numbering has more than one, else climbed on the tree.
#[inline]
pub fn unit_of(t: &impl UnitTree, l: u32) -> Option<u32> {
    if l == 0 {
        return None;
    }
    Some(if t.numbering().granules > 1 { unit_on_granules(t, l) } else { unit_on_tree(t, l) })
}

/// `unit_of` on the granule table: the node's granule, or the one around it where the node is the granule's start
/// or a wrapper start's child; then up the granules to the first whose start roots a unit.
fn unit_on_granules(t: &impl UnitTree, l: u32) -> u32 {
    let n = t.numbering();
    // SAFETY: the tree's numbering, its runs set to its projection's granule table, which `granules` counts.
    let Some((mut g, _)) = (unsafe { n.granule(0, l) }) else { return 0 };
    // SAFETY: as above; `g` one of its granules.
    let (s, up) = unsafe { n.granule_start_up(0, g) };
    if s == l || (t.flags(s) & WRAPPER != 0 && t.parent(l) == s) {
        if up == NONE {
            return 0;
        }
        g = up;
    }
    loop {
        // SAFETY: as above.
        let (s, up) = unsafe { n.granule_start_up(0, g) };
        if let Some(u) = unit_at(t, s) {
            return u;
        }
        if up == NONE {
            return 0;
        }
        g = up;
    }
}

/// `unit_of` climbed on the tree: the first strict ancestor that roots a unit, past a wrapper whose own child the
/// node is.
pub fn unit_on_tree(t: &impl UnitTree, l: u32) -> u32 {
    let p0 = t.parent(l);
    let mut a = p0;
    while a != NONE && a != 0 {
        if let Some(u) = unit_at(t, a) {
            // A wrapper's own children are the unit around it's.
            if !(a == p0 && t.flags(a) & WRAPPER != 0) {
                return u;
            }
        }
        a = t.parent(a);
    }
    0
}

/// The nodes whose unit is `u` (`unit_of`'s inverse), in preorder: `u`'s root's subtree, less the root and a wrapper
/// root's own children, each nested unit's root (and a wrapper's children) kept and the rest of it skipped. Nothing
/// where `u` is no unit.
pub fn each_of_unit(t: &impl UnitSubtrees, u: u32, mut f: impl FnMut(u32)) {
    let root = if u == 0 {
        0
    } else if unit_at(t, u) == Some(u) {
        u
    } else {
        // A claimed definition's root is its wrapper.
        let up = t.parent(u);
        if up == NONE || t.flags(u) & DEF == 0 || claimed(t, up) != Some(u) {
            return;
        }
        up
    };
    // A wrapper root's own children are the unit around it's: its children's subtrees are walked, not they.
    if root != 0 && t.flags(root) & WRAPPER != 0 {
        t.each_child(root, |c| walk_unit(t, c + 1, c + 1 + t.size(c), &mut f));
    } else {
        walk_unit(t, root + 1, root + 1 + t.size(root), &mut f);
    }
}

/// The nodes `lo..end` (a subtree's, in preorder) of the unit around them: each nested unit's root and a wrapper
/// root's children, the rest of the nested unit skipped.
fn walk_unit(t: &impl UnitSubtrees, lo: u32, end: u32, f: &mut impl FnMut(u32)) {
    let mut l = lo;
    while l < end {
        f(l);
        if unit_at(t, l).is_some() {
            if t.flags(l) & WRAPPER != 0 {
                t.each_child(l, &mut *f);
            }
            l += 1 + t.size(l);
        } else {
            l += 1;
        }
    }
}
