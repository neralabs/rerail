//! A class item: a rule of a program of rounds run by its shape's generated class (`rerail_join_classes`) inside the
//! program, on the CPU device. Its host side, which the program calls, is `rerail_join_classes::item` (the join lab
//! runs the same from a capture); this is what the engine holds for it: the atoms' directory its text reads use and
//! the relations its parts read, past the program.
//!
//! Two forms, chosen by `RERAIL_CLASS_ITEM` (`count`, the default, or `grow`):
//! - count then copy: the item's count runs the class into rows of its own, the level's scan places the rule's last
//!   table from that count, and the item's scatter copies the rows there;
//! - grow: the item runs the class straight into the last table's room (the rows guessed), and the round's gate holds
//!   its count to that room, as it holds a stage's (past it, the component runs again at its exact size).

use super::mj;
use rerail_join_classes::class::Desc;
use rerail_join_classes::item::Item;
use std::rc::Rc;

/// Whether a class item grows into its table's room (`RERAIL_CLASS_ITEM=grow`), else counts then copies.
pub(super) fn grows() -> bool {
    crate::code_rule_dsl::logic::profile::var("RERAIL_CLASS_ITEM").is_ok_and(|v| v == "grow")
}

/// Whether class items are off (`RERAIL_CLASS_ITEM=off`): a round's rules run by their stages.
pub(super) fn off() -> bool {
    crate::code_rule_dsl::logic::profile::var("RERAIL_CLASS_ITEM").is_ok_and(|v| v == "off")
}

/// A rule's class item, with what it reads held. Fields drop in order: the item before what it reads.
pub(super) struct ClassItem {
    item: Box<Item>,
    /// The atoms' directory its text reads use, which holds the blocks its runs lie in while it reads them
    /// (`Interner::runs`: a pending block is dropped once its atoms are stored).
    _dir: rerail_blocks::atoms::AtomsDir,
    /// The directory's arguments on the host (`AtomsDir::host_args`, decision 0686 flat 10), in a block of their own:
    /// the item holds their root's address.
    _args: rerail_blocks::atoms::AtomsBound,
    /// What its parts read: its stages' relations (the delta's, the probes'), held past them.
    _held: Vec<Rc<mj::DevRel>>,
}

impl ClassItem {
    /// The item of a run whose stages `descs` describe (`Run::descs`), its rows' slots `slots`, guessed `guess` rows;
    /// `held` the relations they read.
    ///
    /// # Safety
    /// What `descs` point at (the run's views' records, its automata, the relations in `held`) lives as long as the
    /// item; the program that calls it is done before the item is dropped.
    #[allow(clippy::too_many_arguments)]
    pub(super) unsafe fn new(descs: Vec<Desc<'_>>, atoms: Vec<(rerail_blocks::atoms::Run, std::sync::Arc<rerail_blocks::block::Block>)>, cache: *const u8, slots: &[usize], io: &[(usize, usize)], counter: &[Option<usize>], guess: usize, held: Vec<Rc<mj::DevRel>>) -> Result<ClassItem, String> {
        let dir = rerail_blocks::atoms::AtomsDir::new(&atoms);
        let args = dir.host_args()?;
        // SAFETY: the caller's; the directory and its arguments are held as long as the item.
        let item = Box::new(unsafe { Item::new(descs, args.root(), cache, slots, io, counter, guess) });
        Ok(ClassItem { item, _dir: dir, _args: args, _held: held })
    }

    /// Its program item's parameters (`Item::params`).
    pub(super) fn params(&self) -> Vec<u8> {
        self.item.params().to_vec()
    }

    /// Why a round's class failed, for the host to read when the program is done (`Run::failed`).
    pub(super) fn failed(&self) -> Option<String> {
        self.item.failed()
    }
}
