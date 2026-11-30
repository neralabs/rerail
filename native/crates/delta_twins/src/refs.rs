//! `refs`: a block's reference table written by an operation (AD-003 A4), for a block no other operation fills (a
//! holder of references, a run's pins). Its only phase is its header, which the runner runs for every operation that
//! declares references (`REFERS`): its twin has no phase of its own.

use crate::{Params, Twin, TwinPhase};
use rerail_blocks::gens::MAX_REFS;
use rerail_blocks::layer::NONE;

crate::params! {
    /// `refs`' params: up to `MAX_REFS` references, each a block id then the offset in it; a `NONE` id refers to
    /// nothing.
    pub struct RefsP {
        pub id0: u32,
        pub at0: u32,
        pub id1: u32,
        pub at1: u32,
        pub id2: u32,
        pub at2: u32,
        pub id3: u32,
        pub at3: u32,
        pub id4: u32,
        pub at4: u32,
        pub id5: u32,
        pub at5: u32,
        pub id6: u32,
        pub at6: u32,
        pub id7: u32,
        pub at7: u32,
        pub id8: u32,
        pub at8: u32,
        pub id9: u32,
        pub at9: u32,
        pub id10: u32,
        pub at10: u32,
        pub id11: u32,
        pub at11: u32,
        pub id12: u32,
        pub at12: u32,
        pub id13: u32,
        pub at13: u32,
        pub id14: u32,
        pub at14: u32,
        pub id15: u32,
        pub at15: u32,
        pub id16: u32,
        pub at16: u32,
        pub id17: u32,
        pub at17: u32,
        pub id18: u32,
        pub at18: u32,
        pub id19: u32,
        pub at19: u32,
        pub id20: u32,
        pub at20: u32,
        pub id21: u32,
        pub at21: u32,
        pub id22: u32,
        pub at22: u32,
        pub id23: u32,
        pub at23: u32,
        pub id24: u32,
        pub at24: u32,
        pub id25: u32,
        pub at25: u32,
        pub id26: u32,
        pub at26: u32,
        pub id27: u32,
        pub at27: u32,
        pub id28: u32,
        pub at28: u32,
        pub id29: u32,
        pub at29: u32,
    }
}

const _: () = assert!(MAX_REFS == 30, "RefsP holds MAX_REFS pairs");

impl RefsP {
    /// The params of references `refs` (each a block id and an offset in it), the rest `NONE`. `None` past `MAX_REFS`.
    pub fn of(refs: impl IntoIterator<Item = (u32, u32)>) -> Option<[u8; <RefsP as Params>::SIZE]> {
        let mut b = [0u8; <RefsP as Params>::SIZE];
        for k in 0..MAX_REFS {
            b[8 * k..8 * k + 4].copy_from_slice(&NONE.to_ne_bytes()); // copy: not block data (a launch's params)
        }
        for (k, (id, at)) in refs.into_iter().enumerate() {
            if k >= MAX_REFS {
                return None;
            }
            b[8 * k..8 * k + 4].copy_from_slice(&id.to_ne_bytes()); // copy: not block data (a launch's params)
            b[8 * k + 4..8 * k + 8].copy_from_slice(&at.to_ne_bytes()); // copy: not block data (a launch's params)
        }
        Some(b)
    }
}

/// Its twin: no phase but the header the runner runs.
pub const REFS: Twin = &[] as &[TwinPhase];
