//! A join class's parts set up (`Part`): what a run's chain of parts is, matched by the generated classes (`jc_*`
//! crates) to the class of those parts; and the slots a class's chunks hold.

use rerail_join_site::{Program, Site};
use rerail_jp_agg::AggSetup;
use rerail_jp_keyed::ProbeSetup;
use rerail_jp_nodes::{NodeTextSetup, ViewSetup, WitnessSetup};
use rerail_jp_scan::{FilterSetup, MapSetup, ScanSetup};
use rerail_jp_text::{MadeTextSetup, SubTextSetup, TextCmpSetup, TextIsSetup, TextLenSetup, TextOpSetup, TextTestSetup};

/// The slots a class's chunks hold (`Chunk`'s columns): a run whose stages reach a slot past them has no class. A
/// chunk's columns are written and read only where a part binds or carries them, so the slots unused cost nothing.
pub const SLOTS: usize = 24;
/// The slots a device's class record holds (`cp_*`'s `CP_SLOTS`, a queue item's `ITEM`): a device class reaches no
/// slot past them.
pub const DEVICE_SLOTS: usize = 12;

/// Every part's name (`Part::name`): the names a chain of parts is written in.
pub const PART_NAMES: &[&str] = &[
    "Scan", "TextLen", "Probe", "Anti", "Semi", "Filter", "Map", "Pass", "Agg", "SubText", "TextIs", "ViewScan", "ViewJoin", "ViewSemi", "ViewAnti",
    "NodeText", "MadeText", "TextCmp", "TextTest", "TextOp", "Witness", "Func", "Split",
];

/// A part set up.
pub enum Part<'a, D: Site = Program> {
    Scan(ScanSetup<'a, D>),
    TextLen(TextLenSetup),
    Probe(ProbeSetup<'a, SLOTS, D>),
    Anti(ProbeSetup<'a, SLOTS, D>),
    Semi(ProbeSetup<'a, SLOTS, D>),
    Filter(FilterSetup),
    Map(MapSetup),
    Pass,
    Agg(AggSetup<'a, SLOTS, D>),
    SubText(SubTextSetup),
    TextIs(TextIsSetup),
    ViewScan(ViewSetup<'a, SLOTS, D>),
    ViewJoin(ViewSetup<'a, SLOTS, D>),
    ViewSemi(ViewSetup<'a, SLOTS, D>),
    ViewAnti(ViewSetup<'a, SLOTS, D>),
    NodeText(NodeTextSetup<'a>),
    MadeText(MadeTextSetup),
    TextCmp(TextCmpSetup),
    TextTest(TextTestSetup),
    TextOp(TextOpSetup),
    Witness(WitnessSetup<'a, D>),
    Func(rerail_jp_text::FuncSetup<'a>),
    /// A row's text split into its parts (setfix's alone: no device kernel has one, `DEVICE_PARTS`).
    Split(rerail_jp_text::SplitSetup<'a, SLOTS>),
}

impl<D: Site> Part<'_, D> {
    pub fn name(&self) -> &'static str {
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
            Part::ViewScan(_) => "ViewScan",
            Part::ViewJoin(_) => "ViewJoin",
            Part::ViewSemi(_) => "ViewSemi",
            Part::ViewAnti(_) => "ViewAnti",
            Part::NodeText(_) => "NodeText",
            Part::MadeText(_) => "MadeText",
            Part::TextCmp(_) => "TextCmp",
            Part::TextTest(_) => "TextTest",
            Part::TextOp(_) => "TextOp",
            Part::Witness(_) => "Witness",
            Part::Func(_) => "Func",
            Part::Split(_) => "Split",
        }
    }

    /// Its lookups (a profile's), by its steps from its first: a probe's, an aggregate's, a view's; a witness's first
    /// atom's, then each probe's. None for a part that looks nothing up.
    pub fn lookups(&self) -> Vec<&rerail_join_site::Lookups> {
        match self {
            Part::Probe(s) | Part::Anti(s) | Part::Semi(s) => vec![&s.lookups],
            Part::Agg(s) => vec![&s.probe.lookups],
            Part::ViewScan(s) | Part::ViewJoin(s) | Part::ViewSemi(s) | Part::ViewAnti(s) => vec![&s.lookups],
            Part::Witness(s) => s.lookups.iter().collect(),
            _ => Vec::new(),
        }
    }

}
