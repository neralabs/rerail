//! A set head's dedup chosen from its facts (decision 0747, steps 5 and 6; page "Set Dedup Traits", "Choosing the
//! combination"): one definition for every engine that makes a head's rows distinct. The device's join program reads
//! it, the classes' distinct phase on the device (`parts.uglykl`'s `cp_distinct`, through the emit's record) and the
//! CPU's (`Fresh::offer`) take the same choice.
//!
//! A head held as bits sorts its keys; one row a round, its first probed; rows made once, each probed; else one table
//! every row claims. Its codec its key's: a place of its map holds its packed key where it packs into 31 or 63 bits,
//! else a row and its hash's high half. Its held rows read behind a filter where its map is far past a core's cache
//! and its statistics keep one.

/// A set head's map's codecs (the kernels' `SET_*`): a row id and its hash's high half a place; a row packed into 31
/// bits; into 63.
pub const SET_IDFP: u32 = 0;
pub const SET_P32: u32 = 1;
pub const SET_P64: u32 = 2;

/// Words a place of a set's map of codec `codec`.
pub fn set_slot(codec: u32) -> usize {
    if codec == SET_P32 { 1 } else { 2 }
}

/// A set head's map's codec for its packed key's bits `bits` (its bounds' packing, `HeadKey`): packed where they fit 31
/// or 63, else (none) a row id and its fingerprint.
pub fn set_codec(bits: Option<u32>) -> u32 {
    match bits {
        Some(b) if b <= 31 => SET_P32,
        Some(b) if b <= 63 => SET_P64,
        _ => SET_IDFP,
    }
}

/// What the engine knows of a set head's dedup as its rules are set up (decision 0747, step 5). `choose` reads it
/// whole (no `..`), so a fact no choice reads does not compile; the profile names each choice with its facts (`set
/// dedup`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DedupFacts {
    /// Every rule into the head makes the same row of constants: a round's rows one row.
    pub at_most_one: bool,
    /// One rule into the head, which makes each of its rows once.
    pub proven: bool,
    /// Its rows held as bits of their packed key (its bounds' key within the held bitmap's bits).
    pub bitmap: bool,
    /// Its rows' packed key's bits, none where they do not pack in 63: its map's codec.
    pub key_bits: Option<u32>,
    /// Its map's bytes (its places, its codec's words each).
    pub map_bytes: usize,
    /// Its statistics keep a held filter and its hash pass's estimates: its rows its filter may hold, a round's,
    /// before its map is probed.
    pub held_filter: bool,
}

/// The dedups a set head's may be (the join program's `Dedup<C, S, W, H>`, page "Set Dedup Traits").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DedupMethod {
    /// `Dedup<Bitmap, Whole, Sort, Bits>`: its rows' packed keys sorted, held in its bitmap.
    BitmapSort,
    /// `Dedup<C, Whole, One, Map>`: its first candidate alone, probed.
    One,
    /// `Dedup<C, Whole, Proven, Map>`: every candidate probed, none claimed.
    Proven,
    /// `Dedup<C, Whole, Claim, Map>`: one table every thread claims.
    #[default]
    Whole,
}

impl DedupMethod {
    /// Its number in an emit's record (`ClassPart::dedup`, `parts.uglykl`'s `CPD_*`).
    pub fn code(self) -> u32 {
        match self {
            DedupMethod::Whole => 0,
            DedupMethod::Proven => 1,
            DedupMethod::One => 2,
            DedupMethod::BitmapSort => 3,
        }
    }
}

/// A set head's dedup as `choose` chose it: its method, its map's codec (`SET_*`), and whether its held rows are read
/// behind its held filter (`Filtered`, on in a round its hash pass estimates few of them held).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DedupChoice {
    pub method: DedupMethod,
    pub codec: u32,
    pub filtered: bool,
}

impl DedupChoice {
    /// Its type, as the join program names it.
    pub fn name(&self) -> String {
        let c = match self.codec {
            SET_P32 => "Packed32",
            SET_P64 => "Packed64",
            _ => "IdFp",
        };
        let h = if self.filtered { "Filtered<Map>" } else { "Map" };
        match self.method {
            DedupMethod::BitmapSort => "Dedup<Bitmap, Whole, Sort, Bits>".to_owned(),
            DedupMethod::One => format!("Dedup<{c}, Whole, One, {h}>"),
            DedupMethod::Proven => format!("Dedup<{c}, Whole, Proven, {h}>"),
            DedupMethod::Whole => format!("Dedup<{c}, Whole, Claim, {h}>"),
        }
    }
}

/// The largest bitmap a head's dedup keeps (`BitmapSort`; the join program's held bitmap, the classes' bitmap of
/// claims and held rows): a key of 2^24 values, 2 MB a bitmap.
pub const BITMAP_BITS_MAX: u32 = 24;

/// The held map past which a set head's dedup reads its held filter first (`Filtered`): far past a core's cache, where
/// a probe of a row it does not hold misses it. A test thread's `set_filter_map_bytes` its own.
pub const FILTER_MAP_BYTES: usize = 4 << 20;

#[cfg(feature = "test-hooks")]
thread_local! {
    /// A test thread's `FILTER_MAP_BYTES` (`set_filter_map_bytes`).
    static FILTER_BYTES: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// A test thread's map size past which a held filter is read first (`filter_map_bytes`).
#[cfg(feature = "test-hooks")]
pub fn set_filter_map_bytes(bytes: Option<usize>) {
    FILTER_BYTES.set(bytes);
}

/// The held map past which a held filter is read first: `FILTER_MAP_BYTES`, or a test thread's.
pub fn filter_map_bytes() -> usize {
    #[cfg(feature = "test-hooks")]
    if let Some(b) = FILTER_BYTES.get() {
        return b;
    }
    FILTER_MAP_BYTES
}

/// A set head's dedup chosen from its facts: a head held as bits sorts its keys; one row a round, its first probed;
/// rows made once, each probed; else one table. Its codec its key's (`set_codec`); its held filter read before its map
/// where its map is far past a core's cache (`filter_map_bytes`) and its statistics keep one.
pub fn choose(f: &DedupFacts) -> DedupChoice {
    let DedupFacts { at_most_one, proven, bitmap, key_bits, map_bytes, held_filter } = *f;
    let method = if bitmap {
        DedupMethod::BitmapSort
    } else if at_most_one {
        DedupMethod::One
    } else if proven {
        DedupMethod::Proven
    } else {
        DedupMethod::Whole
    };
    let filtered = method != DedupMethod::BitmapSort && held_filter && map_bytes >= filter_map_bytes();
    DedupChoice { method, codec: set_codec(key_bits), filtered }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A set dedup's facts with none that chooses: one table, a row id and fingerprint a place.
    fn no_facts() -> DedupFacts {
        DedupFacts { at_most_one: false, proven: false, bitmap: false, key_bits: None, map_bytes: 0, held_filter: false }
    }

    /// Each fact of a set dedup's changes its choice, the others unchanged (decision 0747, step 5: a test per fact).
    #[test]
    fn a_set_dedups_held_bitmap_chooses_its_sort() {
        assert_eq!(choose(&no_facts()).method, DedupMethod::Whole);
        assert_eq!(choose(&DedupFacts { bitmap: true, ..no_facts() }).method, DedupMethod::BitmapSort);
    }

    #[test]
    fn a_set_dedups_one_row_a_round_chooses_one() {
        assert_eq!(choose(&DedupFacts { at_most_one: true, ..no_facts() }).method, DedupMethod::One);
    }

    #[test]
    fn a_set_dedups_rows_made_once_choose_proven() {
        assert_eq!(choose(&DedupFacts { proven: true, ..no_facts() }).method, DedupMethod::Proven);
    }

    #[test]
    fn a_set_dedups_key_bits_choose_its_codec() {
        assert_eq!(choose(&no_facts()).codec, SET_IDFP);
        assert_eq!(choose(&DedupFacts { key_bits: Some(20), ..no_facts() }).codec, SET_P32);
        assert_eq!(choose(&DedupFacts { key_bits: Some(40), ..no_facts() }).codec, SET_P64);
    }

    /// A map far past a core's cache, its statistics keeping a held filter: read behind it (`Filtered`). Neither alone.
    #[test]
    fn a_set_dedups_large_map_with_a_held_filter_is_filtered() {
        let big = FILTER_MAP_BYTES.max(filter_map_bytes());
        assert!(!choose(&no_facts()).filtered);
        assert!(!choose(&DedupFacts { map_bytes: big, ..no_facts() }).filtered);
        assert!(!choose(&DedupFacts { held_filter: true, ..no_facts() }).filtered);
        assert!(choose(&DedupFacts { map_bytes: big, held_filter: true, ..no_facts() }).filtered);
        // A bitmap's rows are its bits: no map to read behind a filter.
        assert!(!choose(&DedupFacts { map_bytes: big, held_filter: true, bitmap: true, ..no_facts() }).filtered);
    }
}
