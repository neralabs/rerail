//! `house` (AD-003 B4): one operation over a run's new blobs, an item a blob. Each item names its bytes by their
//! SHA-256 where they lie (a place in a frozen block, reached through the descriptor table), then probes the blobs'
//! rows for the name: a new name gets an add pair in the rows' runs, a known one nothing. Two items of the same bytes
//! in one launch: the first adds the row. Each item's name goes into the names block, the run's answer of the names.

use crate::{Ctx, Tile, TwinPhase};
use rerail_blocks::bistate::{ColumnIndex, Read};
use rerail_blocks::gens::{BODY_AT, Table, set_word, word};
use rerail_blocks::layer::{NONE, Runs, runs_claim_in, runs_set_in};
use rerail_blocks::relation::View;

crate::params! {
    /// `house`'s params: the places' section in the plan block (a runs region's block start), and the blobs' rows' head
    /// (`NONE`: none yet).
    pub struct HouseP {
        pub places_at: u64,
        pub head: u32,
        pub pad: u32,
        /// The blocks the blobs lie in (`MAX_BLOCKS` at most, the rest `NONE`), each at its furthest place: the names
        /// block refers to them, so the launch reaches them (its header phase writes them, a `REFERS` row).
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
    }
}

/// The blocks one launch's blobs may lie in.
pub const MAX_BLOCKS: usize = 16;

impl HouseP {
    /// The params of places at `places_at` over the blobs' rows at `head`, the blobs in `blocks` (each `(id, at)`).
    /// `None` past `MAX_BLOCKS` blocks.
    pub fn of(places_at: u64, head: u32, blocks: &[(u32, u32)]) -> Option<[u8; <HouseP as crate::Params>::SIZE]> {
        if blocks.len() > MAX_BLOCKS {
            return None;
        }
        let mut b = [0u8; <HouseP as crate::Params>::SIZE];
        b[..8].copy_from_slice(&places_at.to_ne_bytes()); // copy: not block data (a launch's params)
        b[8..12].copy_from_slice(&head.to_ne_bytes()); // copy: not block data (a launch's params)
        for k in 0..MAX_BLOCKS {
            let (id, at) = blocks.get(k).copied().unwrap_or((NONE, 0));
            b[16 + 8 * k..20 + 8 * k].copy_from_slice(&id.to_ne_bytes()); // copy: not block data (a launch's params)
            b[20 + 8 * k..24 + 8 * k].copy_from_slice(&at.to_ne_bytes()); // copy: not block data (a launch's params)
        }
        Some(b)
    }
}

/// Slots: the plan block (read: its places, `(block, at, len)` rows), the blobs' rows' head (read; a placeholder when
/// there are none), the rows' open runs (read: what the run housed before; written: the add pairs), and the names (written: 32 bytes an item, at `BODY_AT`).
pub const PLAN: usize = 0;
pub const HEAD: usize = 1;
pub const RUNS: usize = 2;
pub const NAMES: usize = 3;

/// The blobs' rows' arity: the name's four words, block, at, len.
pub const ARITY: usize = 7;

/// The names block's bytes for `n` blobs.
pub fn names_bytes(n: usize) -> usize {
    STRIDE * n.max(1)
}

/// Item `i`'s name, in the names block.
pub fn name(names: &[u8], i: usize) -> [u8; 32] {
    let mut out = [0u8; 32];
    out.copy_from_slice(&names[BODY_AT + STRIDE * i..BODY_AT + STRIDE * i + 32]); // copy: memory hierarchy (a name's 32 bytes into registers)
    out
}

// ---- SHA-256 (FIPS 180-4) ------------------------------------------------------------------------------------------

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

const H0: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];

/// One 64-byte block into the state.
fn compress(h: &mut [u32; 8], block: &[u8; 64]) {
    let mut w = [0u32; 64];
    for (t, c) in block.as_chunks::<4>().0.iter().enumerate() {
        w[t] = u32::from_be_bytes(*c);
    }
    for t in 16..64 {
        let s0 = w[t - 15].rotate_right(7) ^ w[t - 15].rotate_right(18) ^ (w[t - 15] >> 3);
        let s1 = w[t - 2].rotate_right(17) ^ w[t - 2].rotate_right(19) ^ (w[t - 2] >> 10);
        w[t] = w[t - 16].wrapping_add(s0).wrapping_add(w[t - 7]).wrapping_add(s1);
    }
    let mut v = *h;
    for t in 0..64 {
        let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
        let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
        let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[t]).wrapping_add(w[t]);
        let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
        let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
        let t2 = s0.wrapping_add(maj);
        v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
    }
    for (a, b) in h.iter_mut().zip(v) {
        *a = a.wrapping_add(b);
    }
}

/// The SHA-256 of `bytes`.
pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    let mut h = H0;
    let full = bytes.len() / 64;
    for k in 0..full {
        let mut b = [0u8; 64];
        b.copy_from_slice(&bytes[64 * k..64 * k + 64]); // copy: memory hierarchy (a SHA-256 block's bytes into registers)
        compress(&mut h, &b);
    }
    // The tail, its 0x80, zeros, and the length in bits: one block or two.
    let rest = &bytes[64 * full..];
    let mut tail = [0u8; 128];
    tail[..rest.len()].copy_from_slice(rest); // copy: derived (the message's padding block)
    tail[rest.len()] = 0x80;
    let blocks = if rest.len() + 9 <= 64 { 1 } else { 2 };
    tail[64 * blocks - 8..64 * blocks].copy_from_slice(&((bytes.len() as u64) * 8).to_be_bytes()); // copy: derived (the message's padding: its length in bits)
    for k in 0..blocks {
        let mut b = [0u8; 64];
        b.copy_from_slice(&tail[64 * k..64 * k + 64]); // copy: memory hierarchy (a SHA-256 block's bytes into registers)
        compress(&mut h, &b);
    }
    let mut out = [0u8; 32];
    for (c, v) in out.as_chunks_mut::<4>().0.iter_mut().zip(h) {
        c.copy_from_slice(&v.to_be_bytes()); // copy: derived (the digest's bytes)
    }
    out
}

/// An item's place in the names block: its name's 32 bytes, then whether it added its row (a word), then a word unused.
pub const STRIDE: usize = 40;
/// Where in an item's place its added word lies.
pub const ADDED_AT: usize = 32;

/// Whether item `i` added its row (its place is the one the rows now name for its bytes).
pub fn added(names: &[u8], i: usize) -> bool {
    word::<u32>(names, BODY_AT + STRIDE * i + ADDED_AT) != 0
}

/// A name's four words, as the blobs' rows hold it (`BlobId::words`: little-endian).
pub fn words(name: &[u8; 32]) -> [i64; 4] {
    core::array::from_fn(|k| i64::from_le_bytes(name[8 * k..8 * k + 8].try_into().expect("8 bytes")))
}

// ---- the phases ----------------------------------------------------------------------------------------------------

fn n_items(c: &Ctx<'_, '_, '_>) -> u32 {
    let p = <HouseP as crate::Params>::read(c.params);
    Runs::new(&c.read(PLAN)[p.places_at as usize..]).len() as u32
}

/// `hash`: each item's name, from its bytes where they lie.
fn hash(c: &mut Ctx<'_, '_, '_>, t: Tile) {
    let table = c.table;
    let base = <HouseP as crate::Params>::read(c.params).places_at as usize;
    let n = n_items(c) as usize;
    for i in t.items().filter(|&i| i < n) {
        let (block, at, len) = {
            let r = Runs::new(&c.read(PLAN)[base..]);
            (r.get(i, 0) as u32, r.get(i, 1) as usize, r.get(i, 2) as usize)
        };
        let name = sha256(&table.block(block).expect("a blob's block, reached through the table")[at..at + len]);
        let ([], [names]) = c.views([], [NAMES]);
        names[BODY_AT + STRIDE * i..BODY_AT + STRIDE * i + 32].copy_from_slice(&name); // copy: derived (a blob's name, written where it is computed)
    }
}

/// Whether name `w` has a row in the blobs' rows at `head`.
fn known(table: &Table<'_>, head: u32, w: &[i64; 4]) -> bool {
    if head == NONE {
        return false;
    }
    let s = View::chain(table, Some(head), ARITY).expect("the blobs' rows, their layers reached by reference");
    let cols: [ColumnIndex; 4] = core::array::from_fn(|k| ColumnIndex::new(k as u16));
    Read::matching(&s, &cols, w).next().is_some()
}

/// Whether the rows' open runs, as the launch found them (their first `len0` pairs), add name `w`: a blob housed
/// earlier in the run, not yet committed.
fn open_adds(runs: &[u8], len0: usize, w: &[i64; 4]) -> bool {
    let r = Runs::new(runs);
    (0..len0).any(|i| r.diff(i) > 0 && (0..4).all(|k| r.get(i, k) == w[k]))
}

/// `probe` (one item): each blob new to the rows (their state and their open runs), and first of its bytes in the
/// launch, adds its row, in order.
fn probe(c: &mut Ctx<'_, '_, '_>, _: Tile) {
    let table = c.table;
    let p = <HouseP as crate::Params>::read(c.params);
    let n = n_items(c) as usize;
    let len0 = Runs::new(c.read(RUNS)).len();
    for i in 0..n {
        let (row, add) = {
            let names = c.read(NAMES);
            let me = name(names, i);
            let earlier = (0..i).any(|j| name(names, j) == me);
            let w = words(&me);
            let r = Runs::new(&c.read(PLAN)[p.places_at as usize..]);
            let add = !earlier && !known(table, p.head, &w) && !open_adds(c.read(RUNS), len0, &w);
            ([w[0], w[1], w[2], w[3], r.get(i, 0), r.get(i, 1), r.get(i, 2)], add)
        };
        let placed = add && {
            let ([], [runs]) = c.views([], [RUNS]);
            match runs_claim_in(runs, 1) {
                Some(at) => {
                    runs_set_in(runs, at, &row, 1);
                    true
                }
                None => false,
            }
        };
        let ([], [names]) = c.views([], [NAMES]);
        set_word::<u32>(names, BODY_AT + STRIDE * i + ADDED_AT, u32::from(placed));
    }
}

/// `house`: the names, then the probes, an item a blob.
pub const HOUSE: &[TwinPhase] = &[
    TwinPhase { name: "hash", items: n_items, run: hash, again: None },
    TwinPhase { name: "probe", items: |_| 1, run: probe, again: None },
];

#[cfg(test)]
mod tests {
    use super::sha256;

    fn hex(b: &[u8]) -> alloc::string::String {
        use core::fmt::Write as _;
        let mut s = alloc::string::String::new();
        for x in b {
            write!(s, "{x:02x}").expect("a string");
        }
        s
    }

    /// The NIST vectors (FIPS 180-4's examples): one block, two blocks of padding, a long message.
    #[test]
    fn sha256_is_the_nist_digests() {
        assert_eq!(hex(&sha256(b"")), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(hex(&sha256(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(hex(&sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq")), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
        assert_eq!(
            hex(&sha256(b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu")),
            "cf5b16a778af8380036ce59e7b0492370b249b11e8f07a51afac45037afee9d1"
        );
        assert_eq!(hex(&sha256(&alloc::vec![b'a'; 1_000_000])), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
    }
}
