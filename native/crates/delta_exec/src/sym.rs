//! The symbols (decision 0736, B5): every string a program names (a relation, a variable, a kind, a string constant)
//! as an id, in one atoms block (decision 0401), the one program global every level shares: K-form rows and facts
//! hold ids, and an id names the same string at every level and in every run.
//!
//! The atoms block is a directory block, written by one operation only, `intern` (read-write), which adds a changed
//! document's identifiers and strings. Everything else reads it where it lies: `find` and `name` here, the views
//! through a document's symbols block, never interning.

use crate::dir::{BlockId, Directory};
use rerail_blocks::atoms::{Ranged, atoms_bytes, find_in, lay_out_in};
use rerail_blocks::region::RangePin;
use rerail_blocks::block::kind;
use rerail_blocks::maps::hash_bytes;
use rerail_rr_syntax::tape::{FIELD_NAMES, KIND_NAMES};

/// How many atoms, and string bytes, the block has room for (address space only: nothing is resident until written).
const CAP: u32 = 1 << 20;
const BYTES_CAP: u64 = 64 << 20;

/// The atoms block, by its directory id. Ids start at 1, so 0 is never a symbol.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Atoms(pub BlockId);

/// A read of `len` bytes at `at` of a block, pinned while its reader holds it.
trait ReadRange: FnMut(usize, usize) -> Result<RangePin, String> {}
impl<F: FnMut(usize, usize) -> Result<RangePin, String>> ReadRange for F {}

impl Atoms {
    /// An empty atoms block.
    pub fn new(dir: &mut Directory) -> Atoms {
        let reserve = atoms_bytes(CAP, BYTES_CAP) + (1 << 20);
        let id = dir.make_capped(kind::ATOMS, 8, reserve, reserve);
        lay_out_in(&dir.block(id).expect("just made"), 1, CAP, BYTES_CAP);
        Atoms(id)
    }

    /// The store's atoms block, in the file at `path` (decision 0401: the store's atoms, which never give an id out
    /// again): the file's block as it lies when there is one, else a new one, laid out empty. The same text keeps its
    /// id in every later process.
    pub fn open(dir: &mut Directory, path: &std::path::Path) -> Result<Atoms, String> {
        let reserve = atoms_bytes(CAP, BYTES_CAP) + (1 << 20);
        let (id, new) = dir.file_block(path, kind::ATOMS, 8, reserve)?;
        if new {
            lay_out_in(&dir.block(id).expect("just made"), 1, CAP, BYTES_CAP);
        }
        Ok(Atoms(id))
    }


    /// The atoms read by ranges where they lie: a lookup brings the bytes it reads, and no more of the block.
    fn ranged(self, dir: &Directory) -> Result<Ranged<impl ReadRange + '_>, String> {
        Ranged::of(move |at, len| dir.read_range("atoms", self.0, at, len))
    }

    /// The id of `s`, when it has one, read where the atoms lie.
    pub fn find(self, dir: &Directory, s: &str) -> Option<i64> {
        self.ranged(dir).ok()?.find(s, hash_bytes(s.as_bytes())).ok()?.map(i64::from)
    }

    /// The string of `id`, for messages and tests.
    pub fn name(self, dir: &Directory, id: i64) -> String {
        let name = u32::try_from(id).ok().and_then(|i| self.ranged(dir).ok()?.name(i).ok()?);
        name.unwrap_or_else(|| format!("#{id}"))
    }

    /// How many atoms it holds: its count word.
    pub fn count(self, dir: &Directory) -> u32 {
        self.ranged(dir).map_or(0, |r| r.count())
    }
}

/// The id of `s` in the atoms block `atoms` (its bytes, where they lie), when it has one.
pub fn find(atoms: &[u8], s: &str) -> Option<i64> {
    find_in(atoms, s, hash_bytes(s.as_bytes())).map(i64::from)
}

/// The kinds' and fields' names as symbols, found once in the atoms (`intern` adds them), so a view compares ids.
pub struct Names {
    kind: [i64; KIND_NAMES.len()],
    field: [i64; FIELD_NAMES.len()],
}

impl Names {
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn new(atoms: &[u8]) -> Names {
        let id = |n: &str| find(atoms, n).unwrap_or(0);
        Names { kind: std::array::from_fn(|k| id(KIND_NAMES[k])), field: std::array::from_fn(|f| id(FIELD_NAMES[f])) }
    }

    pub fn kind(&self, k: u16) -> i64 {
        self.kind.get(k as usize).copied().unwrap_or(0)
    }

    pub fn field(&self, f: u16) -> i64 {
        self.field.get(f as usize).copied().unwrap_or(0)
    }
}
