//! The planning facts through the run (the Class Executor plan, S4d1): what the planner reads of the run to plan a
//! component (its steps, chain, order plan and layouts), setfix not called. The planner's run implements `PlanAt`;
//! a relation's facts are read off its block as it lies (`lies_on`, `by_value`, `hash_index`), and the
//! functions' catalogue off logic_core's tables (`catalogue`).

use rerail_blocks::relation::Relation;

use crate::orders::Seen;
use crate::rule::DeviceFn;
use crate::spec::Source;

/// The run, as the planner reads it to plan a component.
pub trait PlanAt {
    /// A relation the component reads (an input, a held native relation, a version of one), as its block lies: its
    /// recorded runs and orders, its node indexes and its block hash indexes. `None` where the run holds none by that
    /// source (a view's rows are its source's).
    fn relation(&self, s: &Source) -> Option<&Relation>;
    /// Whether input `s` is a view (its rows a source's, kept or tested by the view): a class reads none.
    fn view(&self, s: &Source) -> bool;
    /// The symbol of text `x`, interned as the walk interns it.
    fn atom(&mut self, x: &str) -> i64;
    /// The text of symbol `c`.
    fn text(&self, c: i64) -> String;
    /// The run's record of its earlier chunks' reads of relation `name` (`k` columns) by key set `cols`, as the
    /// planner's prices read it (`orders::read_form`): `None` where none read it so.
    fn recorded(&self, name: &str, k: usize, cols: &[usize]) -> Option<Seen>;
    /// The device's form of function `name` (the run's device capabilities), as a chain reads it.
    fn device_fn(&self, name: &str) -> Option<DeviceFn>;
    /// Whether the device makes function `name`'s text from a text (a text function of one text or more, or a regex's
    /// replacement): its text is kept by its constants (`catalogue::kept`).
    fn device_text(&self, name: &str) -> bool;
}

/// How a relation's rows lie in a recorded order led by a key set (`lies_on`): the order's columns that are the key's,
/// in the order the order holds them; its column after them, where every run of it has the same one; and the runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lying {
    pub key: Vec<usize>,
    pub next: Option<usize>,
    pub runs: usize,
}

/// How `rel`'s rows lie on key set `cols`: in its recorded ranges (`Relation::known`, back to back over every row),
/// each in an order led by `cols`' columns, in the same order in each. `None` where it has no rows, or some row lies
/// in no such recorded range. A read in place by the key reads `runs` runs (one: `Search<KeyLed>`, more:
/// `Runs<KeyLed>`).
pub fn lies_on(rel: &Relation, cols: &[usize]) -> Option<Lying> {
    let n = rel.rows.len();
    if n == 0 || cols.is_empty() {
        return None;
    }
    let mut known: Vec<(u32, u32, Vec<usize>)> =
        rel.known().iter().filter(|k| k.lo < k.hi).map(|k| (k.lo, k.hi, k.cols[..k.ncols as usize].iter().map(|&c| usize::from(c)).collect())).collect();
    known.sort_unstable_by_key(|k| k.0);
    let covers = known.first().is_some_and(|k| k.0 == 0) && known.last().is_some_and(|k| k.1 == n) && known.windows(2).all(|w| w[0].1 == w[1].0);
    if !covers {
        return None;
    }
    let key: Vec<usize> = known[0].2.get(..cols.len())?.to_vec();
    if !cols.iter().all(|c| key.contains(c)) || known.iter().any(|k| k.2.get(..cols.len()) != Some(&key[..])) {
        return None;
    }
    let next = known[0].2.get(cols.len()).copied().filter(|&c| known.iter().all(|k| k.2.get(cols.len()) == Some(&c)));
    Some(Lying { key, next, runs: known.len() })
}

/// Whether `rel` holds a node-keyed index of its rows on column `col` (`NODE_ROWS`, decision 0694 step 1) over every
/// row: a by-value read of a one-column key.
pub fn by_value(rel: &Relation, col: usize) -> bool {
    u16::try_from(col).is_ok_and(|c| rel.find_node_index(rerail_blocks::relation::NODE_ROWS, c, rel.rows.len()).is_some())
}

/// Whether `rel` holds a block hash index of its rows on `cols` (in that order) over every row: a `Group` read.
pub fn hash_index(rel: &Relation, cols: &[usize]) -> bool {
    let cols: Option<Vec<u16>> = cols.iter().map(|&c| u16::try_from(c).ok()).collect();
    cols.is_some_and(|cols| rel.find_index(&cols, rel.rows.len()).is_some())
}

/// The functions' catalogue, as the compile reads it (`rule::compile::SpecFacts`): logic_core's tables, the same the
/// walk's SQL functions are registered from.
pub mod catalogue {
    use rerail_logic_core::code_rule_dsl::facts::vtab::NODE_READS;
    use rerail_logic_core::code_rule_dsl::logic::strings::{self, functions};

    use crate::rule::{Key, Of};

    /// Function `name`'s argument kinds, where it is one.
    pub fn signature(name: &str) -> Option<Vec<Of>> {
        let (_, kinds, _) = functions::signature(name)?;
        Some(kinds.iter().map(|k| match k {
            functions::Kind::Text => Of::Text,
            functions::Kind::Number => Of::Number,
        }).collect())
    }

    /// Whether `op` is a text test.
    pub fn test_op(op: &str) -> bool {
        strings::TESTS.contains(&op)
    }

    /// Whether function `name` reads a node through the run's long-text nodes.
    pub fn node_read(name: &str) -> bool {
        NODE_READS.contains(&name)
    }

    /// Function `name`'s text kept by its constants (`device_text`: the device makes its text from a text,
    /// `PlanAt::device_text`), where its first argument is a slot of text and the rest constants: the id it is kept by
    /// (`text::automata::text_functions`), given at its first ask.
    pub fn kept(name: &str, device_text: bool, args: &[Key]) -> Option<u32> {
        let (name, kinds, _) = functions::signature(name)?;
        if !device_text || !matches!(kinds.first(), Some(functions::Kind::Text)) || !matches!(args.first(), Some(Key::Slot(_))) {
            return None;
        }
        let consts: rerail_blocks::vector::Vector<i64> = args[1..].iter().map(|a| match *a {
            Key::Const(c) => Some(c),
            Key::Slot(_) => None,
        }).collect::<Option<_>>()?;
        rerail_logic_core::code_rule_dsl::text::automata::text_functions(&format!("/{name}{consts:?}"))
    }
}

#[cfg(test)]
mod tests;
