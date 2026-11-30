//! A node as it is named outside a chunk's numbering, and a document's key: their encodings, defined once (plan
//! "Chunk node numbers").
//!
//! - [`Located`]: a node, token or span by its document's key (high 32 bits) and its low bits (low 32 bits). It is
//!   how a node leaves a chunk's per-file part (a finding's location, a document's key through `docof`, a guest's
//!   host place) and how kept facts and the stores name one.
//! - [`DocKey`]: a document's key.
//! - A location value ([`document_of`]): a row's column that names its document, a node's located id or a document's
//!   key, told apart by value: a located id of a document keyed 1 or more is at least `1 << 32`; a document keyed 0
//!   has located ids below it, each taken as its own "document".
//!
//! Every split of a located id into its key and low bits, every join of them, and every test of a location value is
//! here: `scripts/check/check_node_ids.py` refuses a shift by 32 elsewhere in the crates that handle ids, unless it
//! is marked as bits that are no id (`// bits:`).

/// A document's key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct DocKey(pub u32);

/// A node, token or span named by its document's key and its low bits: `key << 32 | low`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Located(pub i64);

/// The low bits' width: a located id is its document's key above them.
pub const LOW_BITS: u32 = 32;

impl Located {
    /// The id of `low` in the document of key `key`.
    #[inline]
    pub const fn new(key: u32, low: u32) -> Located {
        Located((key as i64) << LOW_BITS | low as i64)
    }
    /// `new` of a key held as an `i64` (a relation's cell): its low 32 bits.
    #[inline]
    pub const fn of(key: i64, low: u32) -> Located {
        Located(key << LOW_BITS | low as i64)
    }
    /// Its document's key.
    #[inline]
    pub const fn key(self) -> u32 {
        (self.0 >> LOW_BITS) as u32
    }
    /// Its document's key as a relation's cell holds a key: `None` for a negative value (no id).
    #[inline]
    pub const fn key_of(value: i64) -> Option<u32> {
        if value < 0 { None } else { Some((value >> LOW_BITS) as u32) }
    }
    /// Its document's key, widened: `value >> 32` of any cell (a negative one's is negative).
    #[inline]
    pub const fn key_wide(value: i64) -> i64 {
        value >> LOW_BITS
    }
    /// Its low bits.
    #[inline]
    pub const fn low(self) -> u32 {
        self.0 as u32
    }
    /// The least and greatest located ids of the documents keyed `lo` to `hi`.
    #[inline]
    pub const fn range(lo: i64, hi: i64) -> [i64; 2] {
        [lo << LOW_BITS, (hi << LOW_BITS) | u32::MAX as i64]
    }
}

/// A located id's key times this is its document's first (the SQL route's `doc(n)` is `n / SCALE`).
pub const SCALE: i64 = 1 << LOW_BITS;

/// A place (`.rerail`'s `@place(path, line)`): `-2 - (path << 32 | line)`, the path's symbol atom and the line,
/// below `unset` (-1) and every located id; `None` for a line outside `0 .. 2^32` (`unset`).
#[inline]
pub const fn place(path: i64, line: i64) -> Option<i64> {
    if line < 0 || line >= SCALE {
        return None;
    }
    match path.checked_mul(SCALE) {
        Some(x) => match x.checked_add(line) {
            Some(x) => (-2i64).checked_sub(x),
            None => None,
        },
        None => None,
    }
}

/// A place's path and line (`place`'s parts), `None` where it is no place's encoding.
#[inline]
pub const fn place_parts(value: i64) -> Option<(i64, i64)> {
    match (-2i64).checked_sub(value) {
        Some(n) => Some((n / SCALE, n - n / SCALE * SCALE)),
        None => None,
    }
}

/// A node path (decision 0722, `col::PATH`): its base's string atom above its steps, `atom << 32 | steps`. A path
/// names a node by text, the same in every document's batch: it holds no node id and no document.
#[inline]
pub const fn path(atom: i64, steps: u32) -> i64 {
    atom << LOW_BITS | steps as i64
}

/// A node path's base's string atom (`path`'s high bits).
#[inline]
pub const fn path_atom(value: i64) -> u32 {
    (value as u64 >> LOW_BITS) as u32
}

/// A node path's steps (`path`'s low bits).
#[inline]
pub const fn path_steps(value: i64) -> u32 {
    value as u32
}

/// The first low value of the slots an id's low bits keep for spans (`reads::ids`: the extra spans' slots, then the
/// tape's spans', the top 32 of 2^14 slots of 2^18 each): a document's line, comment or match has its low bits there,
/// above its key. No cell reaches it.
pub const SPAN_LOWS: i64 = ((1 << 14) - 32) << 18;

/// Whether a value is a node cell of its document's base and its tape position (decision 0724 §9): 32 bits, not
/// negative, below the spans' slots; a located id (its document's key above its low bits) is `1 << 32` or more, and a
/// span of the document of key 0 (`Located::of(0, low)`, a line's `LINE_SLOT` low) is in the spans' slots.
#[inline]
pub const fn is_based_cell(value: i64) -> bool {
    value >= 0 && value < SPAN_LOWS
}

/// Whether a location value is a node's located id (`>= 1 << 32`), not a document's key.
#[inline]
pub const fn is_located(value: i64) -> bool {
    value >= 1 << LOW_BITS
}

/// The document a location value names: a node's located id's key, or the value itself, a document's key.
#[inline]
pub const fn document_of(value: i64) -> i64 {
    if is_located(value) { value >> LOW_BITS } else { value }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_located_id_is_its_key_and_low_bits() {
        for (key, low) in [(0u32, 0u32), (1, 0), (7, 9), (u32::MAX >> 1, u32::MAX), (1 << 30, 5)] {
            let id = Located::new(key, low);
            assert_eq!((id.key(), id.low()), (key, low));
            assert_eq!(Located::of(i64::from(key), low), id);
            let [lo, hi] = Located::range(i64::from(key), i64::from(key));
            assert!((lo..=hi).contains(&id.0));
            assert_eq!(Located::key_of(id.0), Some(key));
            assert_eq!(document_of(id.0), if key == 0 { id.0 } else { i64::from(key) }, "{key} {low}");
        }
        assert_eq!(Located::key_of(-3), None);
        assert_eq!(Located::range(2, 3), [2 << 32, (3 << 32) | 0xffff_ffff]);
        assert_eq!(document_of(41), 41, "a document's key names itself");
    }

    #[test]
    fn a_node_path_is_its_atom_and_steps() {
        for (atom, steps) in [(0u32, 0u32), (1, 1), (7, u32::MAX), (u32::MAX >> 1, 9)] {
            let p = path(i64::from(atom), steps);
            assert_eq!((path_atom(p), path_steps(p)), (atom, steps));
        }
    }
}
