//! A join class's parts set up (`Part`): what a run's chain of parts is, matched by the generated classes (`jc_*`
//! crates) to the class of those parts; and the slots a class's chunks hold.

use rerail_join_site::{Bindings, ByValue, Group, KeyLed, Listed, Merge, Mixed, OneRun, ProbeForm, Ranged, ScanForm, Search, ViewForm};
use rerail_jp_agg::AggSetup;
use rerail_jp_keyed::ProbeSetup;
use rerail_jp_scan::{FilterSetup, MapSetup, ScanSetup};
use rerail_jp_nodes::{NodeTextSetup, WitnessSetup};
use rerail_jp_text::{FuncSetup, MadeTextSetup, SubTextSetup, TextCmpSetup, TextIsSetup, TextLenSetup, TextOpSetup};

/// The slots a class's chunks hold (`Chunk`'s columns): a run whose stages reach a slot past them has no class. A
/// chunk's columns are written and read only where a part binds or carries them, so the slots unused cost nothing.
pub const SLOTS: usize = 24;
/// The slots a device's class record holds (`cp_*`'s `CP_SLOTS`, a queue item's `ITEM`): a device class reaches no
/// slot past them. The kernels' own count: the host sizes the queues' pool by it, so a count short of theirs puts
/// their items past the pool's end (`rerail_join_classes`'s `the_device_slots_are_the_kernels`).
pub const DEVICE_SLOTS: usize = 16;

/// Every part's kind, as a chain line names it before its form (`Probe` of `Probe<Search<KeyLed>>`).
pub const PART_NAMES: &[&str] = &["Scan", "TextLen", "Probe", "Anti", "Semi", "Filter", "Map", "Pass", "Agg", "SubText", "TextIs", "MadeText", "TextCmp", "TextOp", "Witness", "NodeText", "Func"];

/// A scan's setup in its form: the form is the type its class is built for (`Scan<OneRun>`).
pub enum Scans<'a> {
    OneRun(ScanSetup<'a, OneRun>),
    Listed(ScanSetup<'a, Listed>),
    Ranged(ScanSetup<'a, Ranged>),
    Bindings(ScanSetup<'a, Bindings>),
}

impl Scans<'_> {
    pub fn form(&self) -> &'static str {
        match self {
            Scans::OneRun(_) => <OneRun as ScanForm>::NAME,
            Scans::Listed(_) => <Listed as ScanForm>::NAME,
            Scans::Ranged(_) => <Ranged as ScanForm>::NAME,
            Scans::Bindings(_) => <Bindings as ScanForm>::NAME,
        }
    }
    /// Its rows (the first), and each passed count (`RowProg::filter`).
    pub fn passed(&self) -> Vec<u64> {
        match self {
            Scans::OneRun(s) => s.passed.borrow().clone(),
            Scans::Listed(s) => s.passed.borrow().clone(),
            Scans::Ranged(s) => s.passed.borrow().clone(),
            Scans::Bindings(s) => s.passed.borrow().clone(),
        }
    }
    /// Its rows those at places `lo..hi` of its run or list (a window).
    pub fn window(&self, lo: u32, hi: u32) {
        match self {
            Scans::OneRun(s) => s.rel.window(lo, hi),
            Scans::Listed(s) => s.rel.window(lo, hi),
            Scans::Ranged(s) => s.rel.window(lo, hi),
            Scans::Bindings(s) => s.rel.window(lo, hi),
        }
    }
}

/// A keyed part's setup in its form: the form is the type its class is built for (`Probe<Search<KeyLed>>`).
pub enum Keyed<'a, const S: usize> {
    Search(ProbeSetup<'a, S, Search<KeyLed>>),
    Merge(ProbeSetup<'a, S, Merge<KeyLed>>),
    Ranged(ProbeSetup<'a, S, Ranged>),
    Group(ProbeSetup<'a, S, Group>),
    ByValue(ProbeSetup<'a, S, ByValue>),
}

impl<const S: usize> Keyed<'_, S> {
    pub fn form(&self) -> &'static str {
        match self {
            Keyed::Search(_) => <Search<KeyLed> as ProbeForm>::NAME,
            Keyed::Merge(_) => <Merge<KeyLed> as ProbeForm>::NAME,
            Keyed::Ranged(_) => <Ranged as ProbeForm>::NAME,
            Keyed::Group(_) => <Group as ProbeForm>::NAME,
            Keyed::ByValue(_) => <ByValue as ProbeForm>::NAME,
        }
    }
    pub fn lookups(&self) -> &rerail_join_site::Lookups {
        match self {
            Keyed::Search(s) => &s.lookups,
            Keyed::Merge(s) => &s.lookups,
            Keyed::Ranged(s) => &s.lookups,
            Keyed::Group(s) => &s.lookups,
            Keyed::ByValue(s) => &s.lookups,
        }
    }
}

/// An aggregate's setup in its probe's form.
pub enum AggKeyed<'a, const S: usize> {
    Search(AggSetup<'a, S, Search<KeyLed>>),
    Merge(AggSetup<'a, S, Merge<KeyLed>>),
    Ranged(AggSetup<'a, S, Ranged>),
    Group(AggSetup<'a, S, Group>),
    ByValue(AggSetup<'a, S, ByValue>),
}

impl<const S: usize> AggKeyed<'_, S> {
    pub fn form(&self) -> &'static str {
        match self {
            AggKeyed::Search(_) => <Search<KeyLed> as ProbeForm>::NAME,
            AggKeyed::Merge(_) => <Merge<KeyLed> as ProbeForm>::NAME,
            AggKeyed::Ranged(_) => <Ranged as ProbeForm>::NAME,
            AggKeyed::Group(_) => <Group as ProbeForm>::NAME,
            AggKeyed::ByValue(_) => <ByValue as ProbeForm>::NAME,
        }
    }
    pub fn lookups(&self) -> &rerail_join_site::Lookups {
        match self {
            AggKeyed::Search(s) => &s.probe.lookups,
            AggKeyed::Merge(s) => &s.probe.lookups,
            AggKeyed::Ranged(s) => &s.probe.lookups,
            AggKeyed::Group(s) => &s.probe.lookups,
            AggKeyed::ByValue(s) => &s.probe.lookups,
        }
    }
}

/// A witness's setup in its readers' form.
pub enum Witnessed<'a> {
    Search(WitnessSetup<'a, Search<KeyLed>>),
    Group(WitnessSetup<'a, Group>),
    Mixed(WitnessSetup<'a, Mixed>),
}

impl Witnessed<'_> {
    pub fn form(&self) -> &'static str {
        match self {
            Witnessed::Search(_) => <Search<KeyLed> as ProbeForm>::NAME,
            Witnessed::Group(_) => <Group as ProbeForm>::NAME,
            Witnessed::Mixed(_) => <Mixed as ViewForm>::NAME,
        }
    }
    pub fn lookups(&self) -> &[rerail_join_site::Lookups] {
        match self {
            Witnessed::Search(s) => &s.lookups,
            Witnessed::Group(s) => &s.lookups,
            Witnessed::Mixed(s) => &s.lookups,
        }
    }
    /// Its first atom's matches tried, then each probe's that held (`WitnessSetup::passed`).
    pub fn passed(&self) -> Vec<u64> {
        match self {
            Witnessed::Search(s) => s.passed.borrow().clone(),
            Witnessed::Group(s) => s.passed.borrow().clone(),
            Witnessed::Mixed(s) => s.passed.borrow().clone(),
        }
    }
}

/// A part set up, in its form.
pub enum Part<'a> {
    Scan(Scans<'a>),
    TextLen(TextLenSetup),
    Probe(Keyed<'a, SLOTS>),
    Anti(Keyed<'a, SLOTS>),
    Semi(Keyed<'a, SLOTS>),
    Filter(FilterSetup),
    Map(MapSetup),
    Pass,
    Agg(AggKeyed<'a, SLOTS>),
    SubText(SubTextSetup),
    TextIs(TextIsSetup),
    MadeText(MadeTextSetup),
    TextCmp(TextCmpSetup),
    TextOp(TextOpSetup),
    /// A witness of its first atom and probes, in their form.
    Witness(Witnessed<'a>),
    /// A node's text read in place from its batch's views' directory.
    NodeText(NodeTextSetup),
    /// A text test or pure text/numeric function (`TextPart::Test` / `TextPart::Func`).
    Func(FuncSetup),
}

impl Part<'_> {
    /// Its kind (`PART_NAMES`).
    pub fn kind(&self) -> &'static str {
        match self {
            Part::Scan(_) => "Scan",
            Part::TextLen(_) => "TextLen",
            Part::Probe(_) => "Probe",
            Part::Anti(_) => "Anti",
            Part::Semi(_) => "Semi",
            Part::Filter(_) => "Filter",
            Part::Map(_) => "Map",
            Part::Pass => "Pass",
            Part::Agg(_) => "Agg",
            Part::SubText(_) => "SubText",
            Part::TextIs(_) => "TextIs",
            Part::MadeText(_) => "MadeText",
            Part::TextCmp(_) => "TextCmp",
            Part::TextOp(_) => "TextOp",
            Part::Witness(_) => "Witness",
            Part::NodeText(_) => "NodeText",
            Part::Func(_) => "Func",
        }
    }

    /// Its name in a chain line: its kind, and its form where it has one (`Probe<Search<KeyLed>>`, `Scan<OneRun>`).
    pub fn name(&self) -> String {
        match self {
            Part::Scan(s) => format!("Scan<{}>", s.form()),
            Part::Probe(k) | Part::Anti(k) | Part::Semi(k) => format!("{}<{}>", self.kind(), k.form()),
            Part::Agg(a) => format!("Agg<{}>", a.form()),
            Part::Witness(w) => format!("Witness<{}>", w.form()),
            _ => self.kind().to_owned(),
        }
    }

    /// Its lookups (a profile's): a probe's, an aggregate's. None for a part that looks nothing up.
    pub fn lookups(&self) -> Vec<&rerail_join_site::Lookups> {
        match self {
            Part::Probe(k) | Part::Anti(k) | Part::Semi(k) => vec![k.lookups()],
            Part::Agg(a) => vec![a.lookups()],
            Part::Witness(w) => w.lookups().iter().collect(),
            _ => Vec::new(),
        }
    }
}
