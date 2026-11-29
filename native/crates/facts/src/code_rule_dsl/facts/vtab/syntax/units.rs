//! A node's definition unit (`def_unit(n, u)`, core.rerail) on a projection: the read written once in Rust
//! (`rerail_clif::units`, which the views' reads share), over the projection's tree and its dialect's granule flags
//! (`OnTree`). No row is made: the view's rows are the nodes', and a unit's nodes are walked on the tape.

use super::{Dialect, Projected};
use rerail_clif::units::{self, UnitSubtrees, UnitTree};

/// A projection's tree as `def_unit` reads it: its local ids, its tape's parents and children, each node's granule
/// flags by its dialect (`Dialect::granule_kind` of its code), its numbering's granules.
struct OnTree<'a> {
    p: &'a Projected,
    d: &'a Dialect,
}

impl UnitTree for OnTree<'_> {
    fn parent(&self, l: u32) -> u32 {
        self.p.parent(l as usize)
    }
    fn flags(&self, l: u32) -> u8 {
        self.d.granule_kind(self.d.code(self.p.f(), self.p.node(l)))
    }
    fn first_child(&self, l: u32, mut f: impl FnMut(u32) -> bool) -> u32 {
        self.p.children(l).find(|&c| f(c)).unwrap_or(super::NONE)
    }
    fn numbering(&self) -> &rerail_clif::ids::Numbering {
        self.p.ranks().numbering()
    }
}

impl UnitSubtrees for OnTree<'_> {
    fn size(&self, l: u32) -> u32 {
        self.p.size(l as usize)
    }
    fn each_child(&self, l: u32, f: impl FnMut(u32)) {
        self.p.each_child(l, f);
    }
}

impl Projected {
    /// Node `local`'s unit (its definition's local id), the root (0) where no unit holds it; `None` for the root
    /// (`units::unit_of`).
    pub fn unit_of(&self, d: &Dialect, local: u32) -> Option<u32> {
        units::unit_of(&OnTree { p: self, d }, local)
    }
    /// `unit_of` climbed on the tree, whatever the granules (`units::unit_on_tree`): the answer the granules' climb
    /// is held to.
    pub fn unit_on_tree(&self, d: &Dialect, local: u32) -> u32 {
        units::unit_on_tree(&OnTree { p: self, d }, local)
    }
    /// The nodes whose unit is `u` (`unit_of`'s inverse), in preorder (`units::each_of_unit`).
    pub fn each_of_unit(&self, d: &Dialect, u: u32, f: impl FnMut(u32)) {
        units::each_of_unit(&OnTree { p: self, d }, u, f);
    }
}
