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
    /// A relation the component reads (an input, a held native relation, a version of one), as its rows lie: its
    /// parts in row order, each rows of a relation in a block, with its recorded runs and orders, its node indexes and
    /// its block hash indexes. `None` where the run holds none by that source (a view's rows are its source's); no
    /// parts where it holds it with no rows.
    fn relation(&self, s: &Source) -> Option<Vec<Part<'_>>>;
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

/// Rows of a relation the run holds (`PlanAt::relation`): `rel`'s rows `skip..skip + len`, read where they lie. A
/// held relation's rows may be several (its frozen segments and its tail, or ranges of them), each its own relation.
#[derive(Clone, Copy)]
pub struct Part<'r> {
    pub rel: &'r Relation,
    pub skip: u32,
    pub len: u32,
}

impl<'r> Part<'r> {
    /// All of `rel`'s rows.
    pub fn whole(rel: &'r Relation) -> Part<'r> {
        Part { rel, skip: 0, len: rel.rows.len() }
    }

    /// Its rows' end in its relation.
    fn end(&self) -> u32 {
        self.skip + self.len
    }
}

/// How a relation's rows lie in a recorded order led by a key set (`lies_on`): the order's columns that are the key's,
/// in the order the order holds them; its column after them, where every run of it has the same one; and the runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lying {
    pub key: Vec<usize>,
    pub next: Option<usize>,
    pub runs: usize,
}

/// How a relation's rows (`parts`) lie on key set `cols`: in each part's recorded ranges (`Relation::known`, those
/// within its rows, back to back over every row of it), each in an order led by `cols`' columns, in the same order in
/// each. `None` where it has no rows, or some row lies in no such recorded range. A read in place by the key reads
/// `runs` runs, every part's (one: `Search<KeyLed>`, more: `Runs<KeyLed>`).
pub fn lies_on(parts: &[Part], cols: &[usize]) -> Option<Lying> {
    if cols.is_empty() || parts.iter().all(|p| p.len == 0) {
        return None;
    }
    let mut known: Vec<(u32, u32, Vec<usize>)> = Vec::new();
    for p in parts.iter().filter(|p| p.len > 0) {
        // A recorded range of the relation holds every rows of it in its order: those within the part's.
        let mut its: Vec<(u32, u32, Vec<usize>)> = p.rel.known().iter().map(|k| (k.lo.max(p.skip), k.hi.min(p.end()), k)).filter(|(lo, hi, _)| lo < hi)
            .map(|(lo, hi, k)| (lo, hi, k.cols[..k.ncols as usize].iter().map(|&c| usize::from(c)).collect())).collect();
        its.sort_unstable_by_key(|k| k.0);
        let covers = its.first().is_some_and(|k| k.0 == p.skip) && its.last().is_some_and(|k| k.1 == p.end()) && its.windows(2).all(|w| w[0].1 == w[1].0);
        if !covers {
            return None;
        }
        known.extend(its);
    }
    let key: Vec<usize> = known[0].2.get(..cols.len())?.to_vec();
    if !cols.iter().all(|c| key.contains(c)) || known.iter().any(|k| k.2.get(..cols.len()) != Some(&key[..])) {
        return None;
    }
    let next = known[0].2.get(cols.len()).copied().filter(|&c| known.iter().all(|k| k.2.get(cols.len()) == Some(&c)));
    Some(Lying { key, next, runs: known.len() })
}

/// Whether every part (`parts`, with rows) holds a node-keyed index of its relation's rows on column `col`
/// (`NODE_ROWS`, decision 0694 step 1) over its rows (one over the relation's rows to the part's end): a by-value read
/// of a one-column key.
pub fn by_value(parts: &[Part], col: usize) -> bool {
    u16::try_from(col).is_ok_and(|c| {
        let mut held = parts.iter().filter(|p| p.len > 0).peekable();
        held.peek().is_some() && held.all(|p| p.rel.find_node_index(rerail_blocks::relation::NODE_ROWS, c, p.end()).is_some())
    })
}

/// Whether every part (`parts`, with rows) holds a block hash index of its relation's rows on `cols` (in that order)
/// over exactly its rows (`Relation::find_index_from`): a `Group` read.
pub fn hash_index(parts: &[Part], cols: &[usize]) -> bool {
    let cols: Option<Vec<u16>> = cols.iter().map(|&c| u16::try_from(c).ok()).collect();
    cols.is_some_and(|cols| {
        let mut held = parts.iter().filter(|p| p.len > 0).peekable();
        held.peek().is_some() && held.all(|p| p.rel.find_index_from(&cols, p.skip, p.len).is_some())
    })
}

/// A spec's source, owned (as `PlanAt` names a relation).
pub fn owned_source(s: &crate::spec::ArchivedSource) -> Source {
    use crate::spec::{ArchivedSource as A, ArchivedVer, Ver};
    match s {
        A::Delta(r) => Source::Delta(*r as usize),
        A::Full(r) => Source::Full(*r as usize),
        A::Native(t) => Source::Native(t.as_str().to_owned()),
        A::Input(key) => Source::Input(key.owned()),
        A::Version(t, v) => Source::Version(t.as_str().to_owned(), match v {
            ArchivedVer::Old => Ver::Old,
            ArchivedVer::New => Ver::New,
            ArchivedVer::Minus => Ver::Minus,
            ArchivedVer::Plus => Ver::Plus,
        }),
    }
}

/// A spec's compile over the run (`rule::compile::SpecFacts` over `PlanAt`, the Class Executor plan S4d2): its
/// symbols the run's, a negated native relation held empty where the run holds it with no rows, the functions the
/// catalogue's, and each input bound as its relation (a view's as a view), read where its item is. Its keys go in
/// item order: an index's column order is no fact of the run (setfix's is its first asker's), and a class reads a
/// key as a set.
pub struct Compiling<'p, P: ?Sized> {
    pub at: &'p mut P,
}

impl<P: PlanAt + ?Sized> crate::rule::compile::SpecFacts for Compiling<'_, P> {
    /// An input the run holds no relation of, and that is no view.
    type Error = String;
    fn id(&mut self, x: &str) -> i64 {
        self.at.atom(x)
    }
    fn name(&self, c: i64) -> String {
        self.at.text(c)
    }
    fn set_id(&mut self, patterns: &[String]) -> i64 {
        let sep = rerail_logic_core::code_rule_dsl::logic::strings::SET_SEP.to_string();
        self.at.atom(&patterns.join(&sep))
    }
    fn held_empty(&self, table: &str) -> bool {
        self.at.relation(&Source::Native(table.to_owned())).is_some_and(|parts| parts.iter().all(|p| p.len == 0))
    }
    fn signature(&self, name: &str) -> Option<Vec<crate::rule::Of>> {
        catalogue::signature(name)
    }
    fn test_op(&self, op: &str) -> bool {
        catalogue::test_op(op)
    }
    fn node_read(&self, name: &str) -> bool {
        catalogue::node_read(name)
    }
    fn kept(&self, name: &str, args: &[crate::rule::Key]) -> Option<u32> {
        catalogue::kept(name, self.at.device_text(name), args)
    }
    fn input(&mut self, _at: usize, src: &crate::spec::ArchivedSource, cols: &[usize]) -> Result<Vec<usize>, String> {
        let src = owned_source(src);
        if self.at.view(&src) || self.at.relation(&src).is_some() {
            Ok(cols.to_vec())
        } else {
            Err(format!("no relation of {src:?} in the run"))
        }
    }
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
