//! The symbols (decision 0736, B5): every string a program names (a relation, a variable, a kind, a string constant)
//! as an id, in one atoms block (decision 0401), the one program global every level shares: K-form rows and facts
//! hold ids, and an id names the same string at every level and in every run.
//!
//! The atoms block is a directory block, written by one operation only, `intern` (read-write), which adds a changed
//! document's identifiers and strings. Everything else reads it where it lies: `find` and `name` here, the views
//! through a document's symbols block, never interning.

use crate::dir::{BlockId, Directory};
use crate::op::Runner;
use rerail_blocks::atoms::{atoms_bytes, count_in, find_in, lay_out_in, name_in};
use rerail_blocks::block::kind;
use rerail_blocks::maps::hash_bytes;
use rerail_rr_syntax::tape::{FIELD_NAMES, KIND_NAMES};

/// How many atoms, and string bytes, the block has room for (address space only: nothing is resident until written).
const CAP: u32 = 1 << 20;
const BYTES_CAP: u64 = 64 << 20;

/// The host's record of the names answers it read (AD-003 B9: a name the host has is turned into its symbol by the
/// `names` operation; its answer gives the atoms' count too): a symbol found, and the count as the last answer gave
/// it, for one atoms block. An atom keeps its id while its block lasts, so a symbol read once holds; a name found
/// missing stays missing while the count is the one it was missing at (an operation that adds atoms answers a new
/// count: `intern`'s, `note`).
#[derive(Default, Debug)]
pub struct Answered {
    atoms: Option<Atoms>,
    count: Option<u32>,
    syms: std::collections::HashMap<String, Option<i64>>, // copy: derived (the names answers read)
}

impl Answered {
    /// The record, for `atoms`: emptied when it was of another block.
    fn of(&mut self, atoms: Atoms) -> &mut Answered {
        if self.atoms != Some(atoms) {
            *self = Answered { atoms: Some(atoms), ..Answered::default() };
        }
        self
    }

    /// The symbols of `names` in `atoms` (none made), each `None` when it has none: launched (`names`) only for a name
    /// the record lacks, every name then asked at once, its answer recorded.
    pub fn symbols(&mut self, ops: &Runner, dir: &mut Directory, atoms: Atoms, names: &[&str]) -> Result<Vec<Option<i64>>, String> {
        let r = self.of(atoms);
        if names.iter().any(|s| !r.syms.contains_key(*s)) {
            return r.launch(ops, dir, atoms, names);
        }
        Ok(names.iter().map(|s| r.syms.get(*s).copied().flatten()).collect())
    }

    /// The symbols of `names` when every one has one: `None`, with no launch, when the record has one of them missing.
    pub fn all(&mut self, ops: &Runner, dir: &mut Directory, atoms: Atoms, names: &[&str]) -> Result<Option<Vec<i64>>, String> {
        if names.iter().any(|s| self.of(atoms).syms.get(*s) == Some(&None)) {
            return Ok(None);
        }
        Ok(self.symbols(ops, dir, atoms, names)?.into_iter().collect())
    }

    /// The symbol of `name`, `symbols`' of one.
    pub fn symbol(&mut self, ops: &Runner, dir: &mut Directory, atoms: Atoms, name: &str) -> Result<Option<i64>, String> {
        Ok(self.symbols(ops, dir, atoms, &[name])?[0])
    }

    /// One launch of `names` over `names`, its symbols and the atoms' count recorded.
    pub fn launch(&mut self, ops: &Runner, dir: &mut Directory, atoms: Atoms, names: &[&str]) -> Result<Vec<Option<i64>>, String> {
        let (syms, count) = crate::intern::symbols(ops, dir, atoms, names, false)?;
        let r = self.of(atoms);
        r.counted(count);
        for (s, y) in names.iter().zip(&syms) {
            r.syms.insert((*s).to_string(), *y);
        }
        Ok(syms)
    }

    /// How many atoms `atoms` holds: the last answer's word, else a launch of `names` over no name.
    pub fn count(&mut self, ops: &Runner, dir: &mut Directory, atoms: Atoms) -> Result<u32, String> {
        match self.of(atoms).count {
            Some(c) => Ok(c),
            None => {
                self.launch(ops, dir, atoms, &[])?;
                Ok(self.count.expect("just answered"))
            }
        }
    }

    /// `intern`'s answer recorded: its path's and module's symbols, and the atoms' count after it.
    pub fn note(&mut self, atoms: Atoms, path: &str, module: &str, i: crate::intern::Interned) {
        let r = self.of(atoms);
        r.counted(i.count);
        r.syms.insert(path.to_string(), Some(i.path));
        r.syms.insert(module.to_string(), Some(i.module));
    }

    /// The atoms' count as an answer gave it: a name missing at another count may be there now.
    fn counted(&mut self, count: u32) {
        if self.count != Some(count) {
            self.syms.retain(|_, y| y.is_some());
        }
        self.count = Some(count);
    }
}

/// The atoms block, by its directory id. Ids start at 1, so 0 is never a symbol.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Atoms(pub BlockId);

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


    #[cfg(any(test, feature = "test-hooks"))]
    /// The id of `s`, when it has one (a test's reading, on the host).
    pub fn find(self, dir: &Directory, s: &str) -> Option<i64> {
        let l = dir.read("atoms", &[self.0]).ok()?;
        find(l.block(0), s)
    }

    /// The string of `id`, for messages and tests.
    pub fn name(self, dir: &Directory, id: i64) -> String {
        // host point: a message
        let Ok(l) = dir.read("atoms", &[self.0]) else { return format!("#{id}") };
        // copy: not block data (a message's text)
        u32::try_from(id).ok().and_then(|i| name_in(l.block(0), i)).map_or_else(|| format!("#{id}"), str::to_owned)
    }

    #[cfg(any(test, feature = "test-hooks"))]
    /// How many atoms it holds (a test's reading, on the host).
    pub fn count(self, dir: &Directory) -> u32 {
        dir.read("atoms", &[self.0]).map_or(0, |l| count_in(l.block(0)))
    }
}

#[cfg(any(test, feature = "test-hooks"))]
/// The id of `s` in the atoms block `atoms` (its bytes, where they lie), when it has one (tests').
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
