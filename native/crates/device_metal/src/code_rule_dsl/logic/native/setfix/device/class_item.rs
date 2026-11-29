//! A class job: a run of the join program run by its shape's generated class (`rerail_join_classes`) inside the
//! program, on the CPU device, in place of its stages. Its host side, which the program calls, is
//! `rerail_join_classes::item` (the join lab runs the same from a capture): each call makes the class from the stage
//! records the job's parameters hold. This is what the engine holds for it: the environment its functions read (the
//! atoms' directory its text reads use, the rolling cache) and the relations its records read, past the program.
//!
//! Two forms, chosen by `RERAIL_CLASS_ITEM` (`count`, the default, or `grow`):
//! - count then scatter: the job's count runs the class counting its rows, the level's scan places the rule's last
//!   table from that count, and the job's scatter runs the class again, its rows written there;
//! - grow: the job runs the class straight into the last table's room (the rows guessed), and the round's gate holds
//!   its count to that room, as it holds a stage's (past it, the component runs again at its exact size).

use super::mj;
use rerail_join_classes::item::Env;
use std::rc::Rc;

/// Whether a class item grows into its table's room (`RERAIL_CLASS_ITEM=grow`), else counts then copies.
pub(super) fn grows() -> bool {
    crate::code_rule_dsl::logic::profile::var("RERAIL_CLASS_ITEM").is_ok_and(|v| v == "grow")
}

/// Whether class items are off (`RERAIL_CLASS_ITEM=off`): a round's rules run by their stages.
pub(super) fn off() -> bool {
    crate::code_rule_dsl::logic::profile::var("RERAIL_CLASS_ITEM").is_ok_and(|v| v == "off")
}

/// A run's class job's environment, with what its records read held. Fields drop in order: the environment before
/// what it reads.
pub(super) struct ClassItem {
    env: Box<Env>,
    /// The atoms' directory its text reads use (boxed: the environment holds its root's address).
    _dir: Box<rerail_blocks::atoms::AtomsDir>,
    /// What its records read: its stages' relations (the delta's, the probes'), held past them.
    _held: Vec<Rc<mj::DevRel>>,
}

impl ClassItem {
    /// The environment of a run's class job, its atoms' runs `atoms` and rolling cache `cache`; `held` the relations
    /// its records read.
    ///
    /// # Safety
    /// What its records point at (the run's views' records, its automata, the relations in `held`) lives as long as
    /// the item; the program that calls it is done before the item is dropped.
    pub(super) unsafe fn new(atoms: &[rerail_blocks::atoms::Run], cache: *const u8, held: Vec<Rc<mj::DevRel>>) -> ClassItem {
        let dir = Box::new(rerail_blocks::atoms::AtomsDir::host(atoms));
        // SAFETY: the caller's; the directory is boxed, held as long as the environment.
        let env = Box::new(unsafe { Env::new(dir.root(), cache) });
        ClassItem { env, _dir: dir, _held: held }
    }

    /// Its job's `ClassP` (`Env::params`).
    pub(super) fn params(&self) -> Vec<u8> {
        self.env.params().to_vec()
    }

    /// Why a run of its class failed, for the host to read when the program is done (`Run::failed`).
    pub(super) fn failed(&self) -> Option<String> {
        self.env.failed()
    }

    /// The names of the parts its class was made of, once its program ran (`Env::parts`).
    pub(super) fn parts(&self) -> Vec<&'static str> {
        self.env.parts()
    }
}
