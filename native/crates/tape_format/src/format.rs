//! The format a tape is written and stored in (decision 0293, AD-001 to AD-011): one writer writes each
//! (`f16::Writer`, given it by `f16::Document`), every producer through it, so a parser chooses none of its own.

use crate::f16::g17::Holds;

/// A tape's format: format 16, 16 in LZ4 blocks (16z), or format 17 holding what its `Holds` names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    F16,
    F16Z,
    F17(Holds),
}

/// Format 16's and 16z's stored layout: 3 since decision 0336 §6 (a newline index after the side lists, its count
/// in the header; 16z holds it raw after the checkpoints). Layout 2 (0336: region starts in the header; 16z's blocks
/// one piece an array, raw, LZ4 or a repeat) had keys 216 and 1216; layout 1, 16 and 1016. Layout 5 (decision 0434
/// §4, step 6): the tape's presence stored after it, in its home. Layout 6: a MISSING node sets the presence's
/// fault bit (`ERROR_CODE`'s) beside its kind's, so a presence says which blocks hold a syntax error. Layout 8
/// (decision 0656 step 3): the tape's auxiliary index after its presence, in its home (`lay_aux`). Layout 9: its
/// SIBLINGS of named children (version 2) and its NAMED section. Layout 10: its COUNTS' strays (version 2). Layout 11:
/// its COMMENTS section, and every home with its index (a home without one is refused). Its format 16 key (1116) is a
/// 16z home's of layout 1, which holds no index: refused, so read cold. Layout 12 (TS-001): a format 17 home's E list
/// after its index, for node paths' steps. Layout 13: the list also holds a node whose slot holds more than one where
/// its path siblings either side do not show it. Layout 14 (TS-002): the granule list after the E list, its header 24
/// bytes.
const F16_LAYOUT: u32 = 14;

impl Format {
    /// Every format a run may store, as the tests' matrix takes them: 17 with its places (17p) and with everything
    /// (17), so both of its group sizes and both of its line reads are run.
    pub const ALL: [Format; 4] = [Format::F16, Format::F16Z, Format::F17P, Format::F17_ALL];
    /// 17p: format 17 with each node's place (the default since 2026-12-01, AD-010).
    pub const F17P: Format = Format::F17(Holds { places: true, lines: false });
    /// 17l: format 17 with line groups and without inline places (stride 15, places via aux index).
    pub const F17L: Format = Format::F17(Holds { places: false, lines: true });
    /// 17 (17lp): format 17 with both its places and line groups.
    pub const F17_ALL: Format = Format::F17(Holds { places: true, lines: true });

    /// The format named `name` (`RERAIL_TAPE`'s values): `17p` (and the empty name), `17` (`17lp`), `17l`, `17b`, `16`, `16z`.
    pub fn parse(name: &str) -> Result<Format, String> {
        Ok(match name {
            "16" => Format::F16,
            "16z" => Format::F16Z,
            "17" | "17lp" | "17pl" => Format::F17_ALL,
            "" | "17p" => Format::F17P,
            "17l" => Format::F17L,
            "17b" => Format::F17(Holds { places: false, lines: false }),
            other => return Err(format!("RERAIL_TAPE={other}: the formats are 16, 16z, 17 (17lp), 17p, 17l and 17b (format 15 is removed, decision 0631)")),
        })
    }

    /// `RERAIL_TAPE`'s format, read now (17p where it is unset). Another value stops the process, so a measurement
    /// never writes a format it did not ask for. The engine reads it once a run (`rerail_lang`'s `OfRun`).
    pub fn from_env() -> Format {
        Format::parse(std::env::var("RERAIL_TAPE").as_deref().unwrap_or("")).unwrap_or_else(|e| panic!("{e}"))
    }

    /// What format 17 holds; `None` for 16 and 16z.
    pub fn g17(self) -> Option<Holds> {
        match self {
            Format::F17(h) => Some(h),
            _ => None,
        }
    }

    /// Whether its blocks are packed (16z).
    pub fn z(self) -> bool {
        self == Format::F16Z
    }

    /// The tape format version the store keys a tape by, whichever format a run stores (AD-001): a store holds each
    /// document once, in the format its writer chose, and every run reads it, each tape by its magic. It carries the
    /// layout (`F16_LAYOUT`): a store built before a layout changed reads cold, not wrong. The keys before AD-001 were
    /// one per format (16 + 100 × layout, 1016 + 100 × layout, up to 2116); this one is past them all.
    pub fn store_version(self) -> u32 {
        3000 + F16_LAYOUT
    }

    pub fn name(self) -> &'static str {
        match self {
            Format::F16 => "16",
            Format::F16Z => "16z",
            Format::F17(h) => match (h.places, h.lines) {
                (true, true) => "17",
                (true, false) => "17p",
                (false, true) => "17l",
                (false, false) => "17b",
            },
        }
    }
}
