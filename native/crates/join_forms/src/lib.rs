//! A join class's signature (`ClassSig`, the design "Join Class Crates" §2, step c): its chain of parts, each part's
//! form (`Form`: the layout it reads, as it lies) and the head's write (`Emit`). A pure function of the plan's step and
//! the layouts it reads computes it (setfix's `class_site::signature`); the site reads by it, a profile counts by it
//! (`class chain:` lines), and the generator builds a class of its parts.
//!
//! Plain data: no class crate depends on it to run, and it depends on nothing.

use core::fmt;

/// How a part reads its rows, as they lie.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Form {
    // A scan's.
    /// Every row of one recorded run.
    OneRun,
    /// Every row of several recorded runs, a run at a time (a view's: a run a document).
    RunWindows,
    /// A delta's rows, the wave's.
    Wave,
    /// Rows listed by id: those a cut left, or those a screen let through.
    Ids,
    /// The bindings as rows (a batch's, or a run's one).
    Bindings,
    /// A level's pairs, in place of the first two steps.
    Pairs,
    /// The rows a later comparison's range holds, a binding's at a time.
    RangedScan,
    /// A first atom probed by a key: each binding's rows by the probe after it (its form).
    Keyed,
    // A probe's.
    /// A key-led order of one run: a key's rows searched in it.
    SearchKeyLed,
    /// A key-led order of one run walked forward once as the bindings' keys ascend (they arrive led by the key, in the
    /// order's column order): a key's rows merged, not searched.
    MergeKeyLed,
    /// A key-led order of several runs, or rows past it not yet in it: each run searched.
    RunsKeyLed,
    /// A hash-led order (the sorted hash, by its hashes' top bits): a key's rows by its hash.
    SearchHashLed,
    /// A hashed index in the rows' block: a key's bucket.
    Group,
    /// A witness whose steps mix forms (`Search<KeyLed>`, `Group`).
    Mixed,
    /// One row a key (a keyed column).
    Exact,
    /// An input's rows of one column's value, by its value-keyed index.
    ByValue,
    /// No key: the rows a later comparison's range holds.
    Ranged,
    /// No key, no range: every row.
    All,
    /// No key: the rows of a view that keeps some of its source's.
    Listed,
    /// A view's own index in a block: a key's bucket, its places the view's.
    Places,
    /// A node's own read, a chunk's nodes at once (the tape's node relations).
    NodeOwn,
    /// A view's rows of a key by its source, a key at a time.
    ViewSource,
    /// A view's membership test of a key by its source.
    ViewTested,
    /// A view's membership test of a composite key by its source.
    ViewHolds,
    /// A view's rows of a key read by its source as found, with their values.
    ViewRead,
    /// No index and no rows.
    Nothing,
}

impl Form {
    /// Its name in a signature (`Search<KeyLed>`, `NodeOwn`).
    pub fn name(self) -> &'static str {
        match self {
            Form::OneRun => "OneRun",
            Form::RunWindows => "RunWindows",
            Form::Wave => "Wave",
            Form::Ids => "Listed",
            Form::Bindings => "Bindings",
            Form::Pairs => "Pairs",
            Form::RangedScan => "Ranged",
            Form::Keyed => "Keyed",
            Form::SearchKeyLed => "Search<KeyLed>",
            Form::MergeKeyLed => "Merge<KeyLed>",
            Form::RunsKeyLed => "Runs<KeyLed>",
            Form::SearchHashLed => "Search<HashLed>",
            Form::Group => "Group",
            Form::Mixed => "Mixed",
            Form::Exact => "Exact",
            Form::ByValue => "ByValue",
            Form::Ranged => "Ranged",
            Form::All => "All",
            Form::Listed => "Listed",
            Form::Places => "Places",
            Form::NodeOwn => "NodeOwn",
            Form::ViewSource => "ViewSource",
            Form::ViewTested => "ViewTested",
            Form::ViewHolds => "ViewHolds",
            Form::ViewRead => "ViewRead",
            Form::Nothing => "Nothing",
        }
    }
}

/// How the head's rows are written: as the run the writer opens for them (`Fresh`), or kept aside.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Emit {
    /// They arrive in the head's first order: a planned run (`plan_run`).
    Planned,
    /// They arrive led by the first order's first `n` columns: a run whose ties the settle puts in order
    /// (`plan_run_led`, AD-013).
    Led(u8),
    /// They lead with none of the first order, or its plan derives none: a run the writer writes sorted
    /// (`write_sorted`, `plan_open`). AD-015: every row is in an order; there is no unplanned write.
    WriterSorted,
    /// Into a lattice's relation.
    Lattice,
    /// Collected: for the caller (a run for each value's), or aside (the check's).
    Collect,
}

impl fmt::Display for Emit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Emit::Planned => f.write_str("Planned"),
            Emit::Led(n) => write!(f, "Led<{n}>"),
            Emit::WriterSorted => f.write_str("WriterSorted"),
            Emit::Lattice => f.write_str("Lattice"),
            Emit::Collect => f.write_str("Collect"),
        }
    }
}

/// A part of a chain and its forms: none for a part that reads no rows (a filter, a text part); one for a scan or a
/// probe; a keyed scan's `Keyed` and its probe's; a witness's first read's, then each of its probes'.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PartSig {
    pub part: &'static str,
    pub forms: Vec<Form>,
}

/// A class's signature: its parts in the chain's order, and the head's write.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ClassSig {
    pub parts: Vec<PartSig>,
    pub emit: Emit,
}

impl ClassSig {
    /// The chain's parts' names: what the generator builds a class of (`BUILT`'s line).
    pub fn names(&self) -> Vec<&'static str> {
        self.parts.iter().map(|p| p.part).collect()
    }
}

impl fmt::Display for PartSig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.part)?;
        if !self.forms.is_empty() {
            let forms: Vec<&str> = self.forms.iter().map(|x| x.name()).collect();
            write!(f, "<{}>", forms.join(", "))?;
        }
        Ok(())
    }
}

/// Why a run's chain has no signature (the plan's law 5): its step `step` (the plan's) meets a layout no form of its
/// part reads. A class runs none; the run is counted unfit, and its answer is a new form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unfit {
    pub step: usize,
    pub part: &'static str,
    pub why: &'static str,
}

impl fmt::Display for Unfit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "step {} ({}): {}", self.step, self.part, self.why)
    }
}

/// `Scan<OneRun> · Probe<Search<KeyLed>> · Semi<Search<HashLed>> · Emit<Planned>`.
impl fmt::Display for ClassSig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for p in &self.parts {
            write!(f, "{p} · ")?;
        }
        write!(f, "Emit<{}>", self.emit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A signature names each part with its forms, a part of none bare, and the head's write last.
    #[test]
    fn a_signature_names_each_parts_forms() {
        let sig = ClassSig {
            parts: vec![
                PartSig { part: "Scan", forms: vec![Form::OneRun] },
                PartSig { part: "Probe", forms: vec![Form::SearchKeyLed] },
                PartSig { part: "Filter", forms: vec![] },
                PartSig { part: "Witness", forms: vec![Form::NodeOwn, Form::SearchHashLed] },
            ],
            emit: Emit::Led(1),
        };
        assert_eq!(sig.to_string(), "Scan<OneRun> · Probe<Search<KeyLed>> · Filter · Witness<NodeOwn, Search<HashLed>> · Emit<Led<1>>");
        assert_eq!(sig.names(), ["Scan", "Probe", "Filter", "Witness"]);
    }

    /// A chain with no signature names its step, its part and why.
    #[test]
    fn an_unfit_chain_names_its_step() {
        let u = Unfit { step: 3, part: "Probe", why: "a layout no form of its part reads" };
        assert_eq!(u.to_string(), "step 3 (Probe): a layout no form of its part reads");
    }
}
