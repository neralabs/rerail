//! A space's kept facts (decisions 0401, 0456): the relations its last runs derived, each with what a run checks
//! before it binds one (its rows' digest, the relations it was derived from and their digests, its columns' value
//! types), in a chain of frozen files beside the store, mapped by every process that reads the space.
//!
//! Each file is a block whose root holds a directory of entries sorted by key (`rel`, `ident`, `part`): an entry is
//! found by a binary search in place, and a relation's entries (its documents' and its granules') are adjacent. An
//! entry's rows are a `packed::Packed` (0456 K1): its live rows in its put's order (`packed::Order`: a relation's
//! sorted on column 0, a store table's on every column, or as given), each column an `IntCol` in the
//! bits its values need, and its rows' levels. A packed relation is one contiguous range of its file with relative
//! references only, so a roll-up moves it by `memcpy`.
//!
//! A space's chain is appended to (0456 K4): a commit writes one file of what it puts, never rewriting an older one.
//! An entry is the relation's rows, or a gone entry (no longer kept), or a reads-only entry (new reads, the rows the
//! newest older entry's). `KeptChain` reads the files as one, newest first.

use crate::block::{Block, FROZEN, Flush, kind};
use crate::packed::{Packed, PackedRows, Prepared};
use rerail_delta_core::flat::{Rel, RelSpan};
use crate::structure;
use std::borrow::Borrow;
use std::collections::BTreeMap;
use std::io;
use std::path::Path;

/// A kept trace's folder (P§12: `Placement::KeptFile`, "the traces' directory"): its layers' blocks, a file each,
/// named by block id. The engine's executor keeps a trace's blocks here, through these alone.
pub mod trace_folder {
    use std::io;
    use std::path::{Path, PathBuf};

    /// Block `id`'s file in `folder`.
    pub fn block_path(folder: &Path, id: u32) -> PathBuf {
        folder.join(format!("{id:08}.blk"))
    }

    /// The blocks kept in `folder`: each one's id and file, ascending by id.
    pub fn blocks(folder: &Path) -> io::Result<Vec<(u32, PathBuf)>> {
        crate::mapped::check_folder(folder)?;
        let mut found = Vec::new();
        for e in std::fs::read_dir(folder)? {
            let p = e?.path();
            if let Some(id) = p.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".blk")).and_then(|n| n.parse::<u32>().ok()) {
                found.push((id, p));
            }
        }
        found.sort();
        Ok(found)
    }

    /// A kept block's file, once its block is gone.
    pub fn remove_block(path: &Path) -> io::Result<()> {
        #[cfg(windows)]
        if let Ok(meta) = std::fs::metadata(path) {
            let mut perms = meta.permissions();
            if perms.readonly() {
                perms.set_readonly(false);
                let _ = std::fs::set_permissions(path, perms);
            }
        }
        std::fs::remove_file(path)
    }

    /// The folder and every block kept in it.
    pub fn remove(folder: &Path) -> io::Result<()> {
        for (_, p) in blocks(folder)? {
            remove_block(&p)?;
        }
        std::fs::remove_dir(folder)
    }
}

structure! {
    /// A kept file's root.
    pub struct KeptRoot {
        /// Its maker's tag, which the store's row of it records too: a file not the row's is refused.
        pub tag: u64,
        pub entries: RelSpan<KeptEntry>,
        pub reads: RelSpan<ReadDigest>,
        /// The names of relations, and the entries' value types.
        pub strings: RelSpan<u8>,
    }
}

/// An entry's rows are its own.
pub const ROWS: u32 = 0;
/// The relation is no longer kept.
pub const GONE: u32 = 1;
/// The rows are the newest older entry's of the same key; the reads are this entry's.
pub const SAME: u32 = 2;

/// The most files a space's chain holds: each is a block a launch reading the chain binds, and a launch binds at most
/// 30 (`delta_twins::MAX_SLOTS`: Metal's argument table less the params'). A quarter of them, so that two chains and
/// an operation's own blocks fit one launch. A chain's rows stay in the file they were written in until a write would
/// pass this; that write merges the newest files to free their slots (the user, 2026-11-28).
pub const MAX_FILES: usize = 8;

/// `KeptEntry::atoms_max` of rows with no atom.
pub const NO_ATOMS: i64 = i64::MIN;

/// A put of fewer rows is held until its file is finished, then packed with the file's other small puts of its
/// arity, order and levels as one packed relation, each entry a range of its rows (`KeptEntry::first`, `count`): a
/// small put's own descriptors, plan and placing cost a few hundred nanoseconds a row (kept_lab_replay, m3: 275-350
/// for puts of under 16 rows, 30-35 for 16-255, 7 past that).
pub const BATCH_ROWS: usize = 256;

structure! {
    /// One kept relation.
    pub struct KeptEntry {
        pub ident: [u8; 32],
        pub part: i64,
        pub digest: u64,
        /// `ROWS`: the greatest value its atom columns (type `s`) hold, `NO_ATOMS` when they hold none. Recorded as
        /// its rows are packed, so a reader checks the store's numbering holds its atoms (decision 0170) without
        /// reading them.
        pub atoms_max: i64,
        pub rel_at: u32,
        pub rel_len: u32,
        pub reads_at: u32,
        pub nreads: u32,
        pub types_at: u32,
        pub ntypes: u32,
        /// `ROWS`, `GONE` or `SAME`.
        pub what: u32,
        /// `ROWS` packed with other small puts' (`KeptW`, `BATCH_ROWS`): its rows' first in `rows`, and their count;
        /// 0 rows, all of `rows` (a file written before puts were packed together reads so too).
        pub first: u32,
        pub rows: Rel<Packed>,
        pub count: u32,
        /// Its rows' range of the file (`ROWS`): what a roll-up copies.
        pub rows_at: u64,
        pub rows_len: u64,
    }
}

structure! {
    /// A relation an entry was derived from, and that read's digest.
    pub struct ReadDigest {
        pub rel_at: u32,
        pub rel_len: u32,
        pub digest: u64,
    }
}

/// A kept relation's key: its relation's name, its identity, its partition (`0` whole, then its documents' and its
/// granules').
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FactKey<'a> {
    pub rel: &'a str,
    pub ident: &'a [u8; 32],
    pub part: i64,
}

/// A kept relation, where it lies: its key, what a run checks of it, and its rows.
#[derive(Clone, Copy)]
pub struct Kept<'b> {
    pub key: FactKey<'b>,
    pub digest: u64,
    /// Each column's value type.
    pub types: &'b [u8],
    /// Its rows: a range of the packed relation they lie in (`BATCH_ROWS`), or all of it.
    pub rows: PackedRows<'b>,
    /// The greatest atom its rows hold (`KeptEntry::atoms_max`), `None` when they hold none.
    pub atoms_max: Option<i64>,
    reads: &'b [ReadDigest],
    strings: &'b [u8],
    /// The file its rows lie in, and their range there.
    file: &'b Block,
    range: (usize, usize),
}

impl<'b> Kept<'b> {
    /// The relations it was derived from, each with that read's digest.
    pub fn reads(&self) -> impl Iterator<Item = (&'b str, u64)> + 'b {
        let strings = self.strings;
        self.reads.iter().map(move |r| (str_at(strings, r.rel_at, r.rel_len), r.digest))
    }

    /// Its rows' bytes in their file: its share of a packed relation it lies in with others' (`BATCH_ROWS`), by
    /// rows.
    pub fn bytes(&self) -> usize {
        if self.rows.is_whole() { self.range.1 } else { (self.range.1 as u128 * self.rows.len() as u128 / u128::from(self.rows.packed.n.max(1))) as usize }
    }

    /// Row `i` (in its put's order).
    pub fn row(&self, i: usize) -> Vec<i64> {
        (0..self.rows.arity as usize).map(|c| self.rows.get(i, c)).collect()
    }

    /// Every row in its put's order, handed to `f` one at a time: each column resolved for reads once (`Col::dec`),
    /// not per cell as `row` resolves it, and decoded a chunk of rows at a time as it goes (`ColDec::fill`, a run's
    /// value once per run), the row read into one buffer the rows share.
    pub fn each_row(&self, mut f: impl FnMut(&[i64])) {
        use crate::packed::FILL;
        let cols: Vec<crate::packed::ColDec<'_>> = (0..self.rows.arity as usize).map(|c| self.rows.col(c).dec()).collect();
        let (k, n) = (cols.len(), self.rows.len());
        let mut chunk = vec![0i64; k * FILL];
        let mut row = vec![0i64; k];
        for at in (0..n).step_by(FILL) {
            let m = (n - at).min(FILL);
            for (c, col) in cols.iter().enumerate() {
                col.fill(at, &mut chunk[c * FILL..c * FILL + m]);
            }
            for i in 0..m {
                for (c, v) in row.iter_mut().enumerate() {
                    *v = chunk[c * FILL + i];
                }
                f(&row);
            }
        }
    }
}

/// What reads a space's kept facts.
pub trait KeptRead {
    fn get(&self, key: &FactKey) -> Option<Kept<'_>>;
    /// Every entry for `rel`, in key order (its parts).
    fn of<'s>(&'s self, rel: &str) -> Box<dyn Iterator<Item = Kept<'s>> + 's>;
    /// Every entry, in key order.
    fn all(&self) -> Box<dyn Iterator<Item = Kept<'_>> + '_>;
}

fn str_at(strings: &[u8], at: u32, len: u32) -> &str {
    if !crate::TRUST_MAPPED {
        let start = at as usize;
        let Some(end) = start.checked_add(len as usize) else {
            return "";
        };
        let Some(slice) = strings.get(start..end) else {
            return "";
        };
        return std::str::from_utf8(slice).unwrap_or("");
    }
    // Written from `&str`s by the file's maker; a file is checked by its tag before it is read.
    std::str::from_utf8(&strings[at as usize..(at + len) as usize]).unwrap_or("")
}

/// A frozen kept file, mapped read-only.
///
/// It holds its block as `B`: its own mapping (`Block`, the default), or a holder that owns the mapping for another
/// reader too.
pub struct KeptFacts<B: Borrow<Block> = Block> {
    block: B,
}

// SAFETY: a frozen block's mapping, read only.
unsafe impl<B: Borrow<Block>> Send for KeptFacts<B> {}
unsafe impl<B: Borrow<Block>> Sync for KeptFacts<B> {}

/// An entry as one file holds it.
#[derive(Clone, Copy)]
enum Found<'b> {
    Kept(Kept<'b>),
    Gone,
    /// A reads-only entry: what it records, its rows an older file's.
    Same { digest: u64, types: &'b [u8], reads: &'b [ReadDigest], strings: &'b [u8] },
}

impl KeptFacts {
    /// The kept file at `path`, which the store's row records under `tag`: its kind, its state (frozen) and its tag
    /// checked.
    pub fn open(path: &Path, tag: u64) -> io::Result<KeptFacts> {
        let block = Block::map_file(path, kind::KEPT, false)?;
        KeptFacts::over(block, tag).map_err(|what| io::Error::new(io::ErrorKind::InvalidData, format!("{}: {what}", path.display())))
    }
}

impl<B: Borrow<Block>> KeptFacts<B> {
    /// A kept file held as `block` (mapped by `Block::map_file`, kind `KEPT`), checked: frozen, and tagged `tag`.
    pub fn over(block: B, tag: u64) -> Result<KeptFacts<B>, String> {
        let b = block.borrow();
        if b.header().kind != kind::KEPT {
            return Err(format!("a block of kind {}, not kept facts", b.header().kind));
        }
        if b.header().state != FROZEN {
            return Err("not frozen".into());
        }
        let got = b.root::<KeptRoot>().tag;
        if got != tag {
            return Err(format!("its tag is {got:016x}, the store's row says {tag:016x}"));
        }
        Ok(KeptFacts { block })
    }

    /// Its holder of the block, given back.
    pub fn into_inner(self) -> B {
        self.block
    }

    /// Its block.
    pub fn block(&self) -> &Block {
        self.block.borrow()
    }

    fn root(&self) -> &KeptRoot {
        self.block.borrow().root()
    }

    pub fn tag(&self) -> u64 {
        self.root().tag
    }

    /// The bytes of its file.
    pub fn bytes(&self) -> usize {
        self.block.borrow().header().length as usize
    }

    /// Its entries' count, of every kind.
    pub fn len(&self) -> usize {
        self.entries().len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries().is_empty()
    }

    /// Whether `rows` lie in this file's mapping.
    pub fn holds(&self, rows: PackedRows<'_>) -> bool {
        let p = std::ptr::from_ref(rows.packed) as usize;
        let base = self.block.borrow().base_ptr() as usize;
        p >= base && p < base + self.block.borrow().reserved()
    }

    fn entries(&self) -> &[KeptEntry] {
        self.root().entries.as_slice_in(self.block.borrow().extent_bytes())
    }

    fn strings(&self) -> &[u8] {
        self.root().strings.as_slice_in(self.block.borrow().extent_bytes())
    }

    fn key_of<'s>(&'s self, e: &'s KeptEntry) -> FactKey<'s> {
        FactKey { rel: str_at(self.strings(), e.rel_at, e.rel_len), ident: &e.ident, part: e.part }
    }

    fn entry<'s>(&'s self, e: &'s KeptEntry) -> Found<'s> {
        let ext = self.block.borrow().extent_bytes();
        let all_reads = self.root().reads.as_slice_in(ext);
        let strings = self.strings();
        let reads = if !crate::TRUST_MAPPED {
            let r_lo = e.reads_at as usize;
            let r_hi = r_lo.checked_add(e.nreads as usize).expect("KeptEntry reads range overflow");
            &all_reads[r_lo..r_hi]
        } else {
            &all_reads[e.reads_at as usize..(e.reads_at + e.nreads) as usize]
        };
        let types = if !crate::TRUST_MAPPED {
            let t_lo = e.types_at as usize;
            let t_hi = t_lo.checked_add(e.ntypes as usize).expect("KeptEntry types range overflow");
            &strings[t_lo..t_hi]
        } else {
            &strings[e.types_at as usize..(e.types_at + e.ntypes) as usize]
        };
        match e.what {
            GONE => Found::Gone,
            SAME => Found::Same { digest: e.digest, types, reads, strings },
            _ => {
                let packed = e.rows.get_in(ext).expect("a kept entry has rows");
                let rows = if e.count == 0 {
                    packed.rows()
                } else {
                    if !crate::TRUST_MAPPED {
                        let end = e.first.checked_add(e.count).expect("KeptEntry row slice overflow");
                        assert!(end <= packed.n, "KeptEntry rows {}..{} past packed n {}", e.first, end, packed.n);
                    }
                    packed.rows_in(e.first, e.count)
                };
                let range = (e.rows_at as usize, e.rows_len as usize);
                let atoms_max = (e.atoms_max != NO_ATOMS).then_some(e.atoms_max);
                Found::Kept(Kept { key: self.key_of(e), digest: e.digest, types, rows, atoms_max, reads, strings, file: self.block(), range })
            }
        }
    }

    /// An entry's relation name as bytes: what a search compares (`str`'s order is its bytes'), not checked as UTF-8
    /// at each probe (`str_at` is, for the key it gives).
    fn rel_bytes(&self, e: &KeptEntry) -> &[u8] {
        let strings = self.strings();
        if !crate::TRUST_MAPPED {
            let start = e.rel_at as usize;
            return start.checked_add(e.rel_len as usize).and_then(|end| strings.get(start..end)).unwrap_or(&[]);
        }
        &strings[e.rel_at as usize..(e.rel_at + e.rel_len) as usize]
    }

    fn find(&self, key: &FactKey) -> Option<(FactKey<'_>, Found<'_>)> {
        let rel = key.rel.as_bytes();
        let i = self.entries().binary_search_by(|e| self.rel_bytes(e).cmp(rel).then_with(|| e.ident.cmp(key.ident)).then_with(|| e.part.cmp(&key.part))).ok()?;
        let e = &self.entries()[i];
        Some((self.key_of(e), self.entry(e)))
    }

    /// The entries of `rel` under `ident`: their range, by one search of the name's bytes and the identity.
    fn span(&self, rel: &str, ident: &[u8; 32]) -> (usize, usize) {
        let (es, want) = (self.entries(), (rel.as_bytes(), ident));
        let lo = es.partition_point(|e| (self.rel_bytes(e), &e.ident) < want);
        (lo, lo + es[lo..].partition_point(|e| (self.rel_bytes(e), &e.ident) == want))
    }

    /// The entry of partition `part` among `span`'s (`span`), by its part alone.
    fn find_in(&self, (lo, hi): (usize, usize), part: i64) -> Option<(FactKey<'_>, Found<'_>)> {
        let es = &self.entries()[lo..hi];
        let e = &es[es.binary_search_by_key(&part, |e| e.part).ok()?];
        Some((self.key_of(e), self.entry(e)))
    }

    /// The entries of `rel`, by a binary search for their range.
    fn range(&self, rel: &str) -> impl Iterator<Item = (FactKey<'_>, Found<'_>)> + '_ {
        let es = self.entries();
        let r = rel.as_bytes();
        let lo = es.partition_point(|e| self.rel_bytes(e) < r);
        let hi = lo + es[lo..].partition_point(|e| self.rel_bytes(e) == r);
        es[lo..hi].iter().map(move |e| (self.key_of(e), self.entry(e)))
    }

    fn every(&self) -> impl Iterator<Item = (FactKey<'_>, Found<'_>)> + '_ {
        self.entries().iter().map(move |e| (self.key_of(e), self.entry(e)))
    }

    /// The entries of partition `part`, in key order: each `(rel, ident)` group's end found by a galloping search from
    /// its start, and `part` searched in it, so a read costs the groups' count, each a search of its own size, never
    /// the file's entries. A space that keeps one partition a run (a frame space: a few relations, a partition for
    /// every run's key) had every entry of every file tested on each read: callreal's frame read grew from 0.012 to
    /// 0.108 s of CPU over a session's 150 edits.
    fn of_part(&self, part: i64) -> impl Iterator<Item = (FactKey<'_>, Found<'_>)> + '_ {
        let es = self.entries();
        let mut at = 0;
        std::iter::from_fn(move || {
            while at < es.len() {
                let start = at;
                let group = (self.rel_bytes(&es[start]), &es[start].ident);
                let same = |e: &KeptEntry| (self.rel_bytes(e), &e.ident) == group;
                // Galloping: the first step past the group, then a search within the last step.
                let mut step = 1usize;
                while start.checked_add(step).is_some_and(|i| i < es.len() && same(&es[i])) {
                    step = step.saturating_mul(2);
                    if step >= es.len() {
                        break;
                    }
                }
                let lo = start.saturating_add(step / 2).min(es.len());
                let hi = start.saturating_add(step).min(es.len());
                at = (lo + es[lo..hi].partition_point(|e| same(e))).max(start + 1);
                if let Ok(i) = es[start..at].binary_search_by_key(&part, |e| e.part) {
                    let e = &es[start + i];
                    return Some((self.key_of(e), self.entry(e)));
                }
            }
            None
        })
    }
}

/// A space's chain of kept files, oldest first, read as one: a key's newest entry is its entry; a gone entry hides
/// it; a reads-only entry reads the rows of the newest older entry with rows.
pub struct KeptChain<'a, B: Borrow<Block> = Block> {
    pub files: &'a [KeptFacts<B>],
}

/// `found` (a newer file's entry for `key`) with its rows: a reads-only entry's from `older` (the key's older
/// entries, newest first).
fn resolve<'b>(key: FactKey<'b>, found: Found<'b>, mut older: impl Iterator<Item = Found<'b>>) -> Option<Kept<'b>> {
    match found {
        Found::Kept(k) => Some(k),
        Found::Gone => None,
        Found::Same { digest, types, reads, strings } => {
            let rows = older.find_map(|f| match f {
                Found::Kept(k) => Some(Some(k)),
                Found::Gone => Some(None),
                Found::Same { .. } => None,
            })??;
            Some(Kept { key, digest, types, reads, strings, ..rows })
        }
    }
}

/// A key's newest entry in a run of a chain's files, as `KeptChain::newest` gives it.
pub enum Newest<'b> {
    /// Its rows lie in these files (a reads-only entry's resolved, with its own reads).
    Kept(Kept<'b>),
    Gone,
    /// A reads-only entry whose rows lie in an older file than these.
    Same(Same<'b>),
}

/// What a reads-only entry records.
#[derive(Clone, Copy)]
pub struct Same<'b> {
    pub digest: u64,
    pub types: &'b [u8],
    reads: &'b [ReadDigest],
    strings: &'b [u8],
}

impl<'b> Same<'b> {
    pub fn reads(&self) -> impl Iterator<Item = (&'b str, u64)> + 'b {
        let strings = self.strings;
        self.reads.iter().map(move |r| (str_at(strings, r.rel_at, r.rel_len), r.digest))
    }
}

impl<B: Borrow<Block>> KeptChain<'_, B> {
    /// Each key's newest entry in these files, in key order, a reads-only entry resolved where its rows lie in them:
    /// what a merge of these files (the newest of a chain, K4) writes.
    pub fn newest(&self) -> Vec<(FactKey<'_>, Newest<'_>)> {
        let mut by: BTreeMap<FactKey<'_>, Vec<Found<'_>>> = BTreeMap::new();
        for f in self.files.iter().rev() {
            for (k, found) in f.every() {
                by.entry(k).or_default().push(found);
            }
        }
        by.into_iter()
            .map(|(k, fs)| {
                let n = match fs[0] {
                    Found::Kept(kept) => Newest::Kept(kept),
                    Found::Gone => Newest::Gone,
                    Found::Same { digest, types, reads, strings } => match resolve(k, fs[0], fs.into_iter().skip(1)) {
                        Some(kept) => Newest::Kept(kept),
                        None => Newest::Same(Same { digest, types, reads, strings }),
                    },
                };
                (k, n)
            })
            .collect()
    }

    /// Every key's entries across the files, `pick`ed per file, each key's newest first, resolved.
    fn merged<'s, I>(&'s self, pick: impl Fn(&'s KeptFacts<B>) -> I) -> Vec<Kept<'s>>
    where
        I: Iterator<Item = (FactKey<'s>, Found<'s>)>,
    {
        let mut by: BTreeMap<FactKey<'s>, Vec<Found<'s>>> = BTreeMap::new();
        for f in self.files.iter().rev() {
            for (k, found) in pick(f) {
                by.entry(k).or_default().push(found);
            }
        }
        by.into_iter().filter_map(|(k, fs)| resolve(k, fs[0], fs.into_iter().skip(1))).collect()
    }

    /// The bytes of rows the chain's files hold that newer entries replaced or hid: what a roll-up would drop.
    pub fn superseded_bytes(&self) -> usize {
        let mut seen: std::collections::HashSet<FactKey> = std::collections::HashSet::new();
        let mut out = 0;
        for f in self.files.iter().rev() {
            for (k, found) in f.every() {
                let newer = !seen.insert(k);
                match found {
                    // A reads-only entry reads the next older rows: those are not superseded.
                    Found::Same { .. } => {
                        seen.remove(&k);
                    }
                    Found::Kept(kept) if newer => out += kept.bytes(),
                    _ => {}
                }
            }
        }
        out
    }

    /// Every entry of partition `part`, across the files, each key's newest resolved, in key order: a partition's
    /// read merges its own entries, not every one of the chain.
    pub fn of_part(&self, part: i64) -> Vec<Kept<'_>> {
        self.merged(move |f| f.of_part(part))
    }

    /// The bytes of the files.
    pub fn bytes(&self) -> usize {
        self.files.iter().map(|f| f.bytes()).sum()
    }
}

impl<'a, B: Borrow<Block>> KeptChain<'a, B> {
    /// `key`'s entry, borrowed from the files, not from this chain (`KeptRead::get`, held past the chain).
    pub fn entry(&self, key: &FactKey) -> Option<Kept<'a>> {
        let files: &'a [KeptFacts<B>] = self.files;
        let mut found = files.iter().rev().filter_map(|f| f.find(key));
        let (own, first) = found.next()?;
        resolve(own, first, found.map(|(_, f)| f))
    }

    /// The entries of `rel` under `ident` in each file, oldest first (`entry_in`): a reader of many of one
    /// relation's partitions searches its name once a file, then each part by its number.
    pub fn spans(&self, rel: &str, ident: &[u8; 32]) -> Vec<(usize, usize)> {
        self.files.iter().map(|f| f.span(rel, ident)).collect()
    }

    /// The entry of partition `part` among `spans` (`spans`, of these files): `entry` of the key they are of.
    pub fn entry_in(&self, spans: &[(usize, usize)], part: i64) -> Option<Kept<'a>> {
        let files: &'a [KeptFacts<B>] = self.files;
        debug_assert_eq!(files.len(), spans.len(), "the spans of another chain");
        let mut found = files.iter().zip(spans).rev().filter_map(|(f, s)| f.find_in(*s, part));
        let (own, first) = found.next()?;
        resolve(own, first, found.map(|(_, f)| f))
    }
}

impl<B: Borrow<Block>> KeptRead for KeptChain<'_, B> {
    fn get(&self, key: &FactKey) -> Option<Kept<'_>> {
        self.entry(key)
    }
    fn of<'s>(&'s self, rel: &str) -> Box<dyn Iterator<Item = Kept<'s>> + 's> {
        let rel = rel.to_owned();
        Box::new(self.merged(move |f| f.range(&rel).collect::<Vec<_>>().into_iter()).into_iter())
    }
    fn all(&self) -> Box<dyn Iterator<Item = Kept<'_>> + '_> {
        Box::new(self.merged(|f| f.every()).into_iter())
    }
}

/// An entry as `KeptW` holds it until `finish` writes the directory.
#[derive(Clone)]
struct Pending {
    rel: String,
    ident: [u8; 32],
    part: i64,
    digest: u64,
    reads: Vec<(String, u64)>,
    types: Vec<u8>,
    what: u32,
    /// Its rows' range in the file (`ROWS`).
    rows: (usize, usize),
    /// Its rows of the packed relation there (`KeptEntry::first`, `count`): `(0, 0)`, all of them.
    first: (u32, u32),
    atoms_max: i64,
}

/// A small put (`BATCH_ROWS`) as `KeptW` holds it until `finish` packs it with the others: what its entry records,
/// its `m` rows of `a` columns in their order (`KeptW::vals` from `at`, column-major), the order recorded, and where
/// its levels are held (`KeptW::lvals`, `m` of them).
struct Small {
    meta: Pending,
    a: usize,
    m: usize,
    at: usize,
    lead: Vec<u16>,
    levels: Option<usize>,
}

/// The entry `meta` makes, its rows at `rows` of the file and `first` of the packed relation there.
fn pending_of(meta: Meta, what: u32, rows: (usize, usize), first: (u32, u32), atoms_max: i64) -> Pending {
    Pending {
        rel: meta.key.rel.to_owned(),
        ident: *meta.key.ident,
        part: meta.key.part,
        digest: meta.digest,
        reads: meta.reads.iter().map(|&(r, d)| (r.to_owned(), d)).collect(),
        types: meta.types.to_vec(),
        what,
        rows,
        first,
        atoms_max,
    }
}

/// What an entry records beside its rows.
#[derive(Clone, Copy)]
pub struct Meta<'a> {
    pub key: FactKey<'a>,
    pub digest: u64,
    pub reads: &'a [(&'a str, u64)],
    pub types: &'a [u8],
}

/// What a put wrote: its rows and bytes, and whether they came in canonical order (no sort).
#[derive(Clone, Copy, Debug, Default)]
pub struct Put {
    pub rows: usize,
    pub bytes: usize,
    pub in_order: bool,
    /// The ticks (`packed::ticks`) of the put's parts: its rows decoded (`RowsIn::decodes_whole`), its order checked
    /// and ranges read, its rows sorted and made
    /// distinct, its packing planned, and its rows placed in the file.
    pub ticks: [u64; 5],
}

/// A kept file being written: the next of a space's chain, or a roll-up of it. Each put's rows are packed into it as
/// they are put; the directory, sorted, is written by `finish`, which freezes the file and puts it on the disk.
pub struct KeptW {
    block: Block,
    root: usize,
    pending: Vec<Pending>,
    /// The small puts held (`BATCH_ROWS`), in the order put, their values and their levels.
    small: Vec<Small>,
    vals: Vec<i64>,
    lvals: Vec<i64>,
    /// Each packed relation a merge copied (`copy`), by its file and range there: where it lies in this one. Small
    /// puts' entries share one.
    copied: std::collections::HashMap<(usize, usize), usize>,
    #[cfg(not(any(unix, windows)))]
    path: std::path::PathBuf,
}

// SAFETY: one writer, through `&mut self`.
unsafe impl Send for KeptW {}

fn room() -> io::Error {
    io::Error::new(io::ErrorKind::StorageFull, "the kept file's room is spent")
}

/// `RERAIL_KEPT_CAPTURE=dir`: every put's rows as given, written to `dir` (`capture`) for kept_lab_replay to put
/// again with the run's own orders (a lab's input; unset, a put reads only this once-read setting).
fn capture_dir() -> Option<&'static Path> {
    static DIR: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let dir = std::env::var_os("RERAIL_KEPT_CAPTURE").map(std::path::PathBuf::from)?;
        std::fs::create_dir_all(&dir).ok()?;
        Some(dir)
    })
    .as_deref()
}

/// A put's input to `capture_dir`, one file a put, numbered in the order put: words (little-endian) `n`, `a`, the
/// order (`packed::Order` in its declared order), whether levels follow, the relation's name's bytes; the name; the
/// columns (column-major); the levels; then its recorded runs where given (`laid`): their count, and each run's end,
/// its hashed columns' count and columns, its value columns' count and columns (none hashed: the first value column
/// leads).
#[allow(clippy::too_many_arguments)]
fn capture(rel: &str, cols: &[i64], n: usize, a: usize, levels: Option<&[u32]>, given: crate::packed::Order, laid: Option<&crate::order::Laid>) {
    use crate::packed::Order;
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let Some(dir) = capture_dir() else { return };
    let order = match given {
        Order::Column => 0u64,
        Order::Set => 1,
        Order::Declared => 2,
        Order::Rows => 3,
        Order::AsGiven => 4,
    };
    let mut b: Vec<u8> = Vec::with_capacity(40 + rel.len() + cols.len() * 8 + n * 4);
    for w in [n as u64, a as u64, order, u64::from(levels.is_some()), rel.len() as u64] {
        b.extend_from_slice(&w.to_le_bytes());
    }
    b.extend_from_slice(rel.as_bytes());
    cols.iter().for_each(|v| b.extend_from_slice(&v.to_le_bytes()));
    levels.into_iter().flatten().for_each(|v| b.extend_from_slice(&v.to_le_bytes()));
    if let Some(l) = laid {
        let mut w = vec![l.runs().count() as u64];
        for (_, end, o) in l.runs() {
            w.push(u64::from(end));
            let hashed: Vec<usize> = o.hash_cols().map(|h| h.collect()).unwrap_or_default();
            let values: Vec<usize> = o.value_cols().collect();
            w.push(hashed.len() as u64);
            w.extend(hashed.iter().map(|&c| c as u64));
            w.push(values.len() as u64);
            w.extend(values.iter().map(|&c| c as u64));
        }
        w.iter().for_each(|v| b.extend_from_slice(&v.to_le_bytes()));
    }
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let _ = std::fs::write(dir.join(format!("{seq:08}.kc")), b);
}

impl KeptW {
    /// A new file at `path` (a name no reader opens, renamed into place once finished), tagged `tag`, with room for
    /// `reserve` bytes (its file is sparse: room not written takes no disk).
    pub fn create(path: &Path, tag: u64, reserve: usize) -> io::Result<KeptW> {
        assert_ne!(tag, 0, "a kept file's tag is not 0");
        #[cfg(any(unix, windows))]
        let block = Block::file(path, kind::KEPT, reserve)?;
        #[cfg(not(any(unix, windows)))]
        let block = Block::anon(kind::KEPT, reserve);
        let root: *mut KeptRoot = block.try_alloc_t(1).ok_or_else(room)?;
        // SAFETY: the root just allocated in this open block, which has no other writer.
        unsafe { (*root).tag = tag };
        block.set_root(root);
        let root = block.offset_of(root);
        Ok(KeptW {
            block,
            root,
            pending: Vec::new(),
            small: Vec::new(),
            vals: Vec::new(),
            lvals: Vec::new(),
            copied: std::collections::HashMap::new(),
            #[cfg(not(any(unix, windows)))]
            path: path.to_owned(),
        })
    }

    /// Rows prepared by `packed::prepare` (K3: sorted unless they came in order, deduplicated, each column's
    /// encoding chosen), packed into this file.
    pub fn put(&mut self, meta: Meta, rows: &Prepared) -> io::Result<Put> {
        if self.block.reserved() - self.block.used() < rows.bytes() {
            return Err(room());
        }
        // The greatest atom, as packing found each column's greatest value.
        // A node path's (`p`, decision 0722) is its high 32 bits.
        let atoms_max = meta.types.iter().enumerate().filter(|&(c, &t)| matches!(t, b's' | b'p') && c < rows.arity()).filter_map(|(c, &t)| rows.col_max(c).map(|m| if t == b'p' { m >> 32 } else { m })).max();
        let t0 = crate::packed::ticks();
        let (packed, stats) = rows.place_in(&self.block);
        let at = self.block.offset_of(std::ptr::from_ref(packed));
        self.pend(meta, ROWS, (at, self.block.used() - at), (0, 0), atoms_max.unwrap_or(NO_ATOMS));
        let [r, d, p] = rows.ticks;
        Ok(Put { rows: stats.rows, bytes: stats.bytes, in_order: rows.in_order, ticks: [0, r, d, p, crate::packed::ticks() - t0] })
    }

    /// `n` rows of `a` columns (`cols`, column-major) with each row's level when they have one, prepared and packed
    /// (`put`), in the calling thread's scratch, in order `given` (`packed::Order`) with column 0 its sort column:
    /// `Column`, sorted on column 0 only, so a probe of it is a range (`Packed::leads`); `Rows`, sorted on every
    /// column, the first `MAX_KEY` recorded; or as given.
    /// `laid`: how the rows lie, as their writers recorded them (`packed::prepare_rows`).
    #[allow(clippy::too_many_arguments)]
    pub fn put_cols(&mut self, meta: Meta, cols: &[i64], n: usize, a: usize, levels: Option<&[u32]>, given: crate::packed::Order, laid: Option<&crate::order::Laid>) -> io::Result<Put> {
        if capture_dir().is_some() {
            capture(meta.key.rel, cols, n, a, levels, given, laid);
        }
        // Packing reads no widths (`packed::prepare` takes the arity): nothing allocated a put.
        let spec = crate::relation::Spec { widths: Vec::new(), sort: (a > 0).then_some(0), indexes: Vec::new(), min_log: 0 };
        crate::scratch::with(|s| {
            let ordered = crate::packed::order(s, cols, n, a, &spec, levels, given, laid);
            self.put_ordered(s, meta, ordered, 0)
        })
    }

    /// `rows` in their order (`packed::Ordered`): a small put's held (`BATCH_ROWS`) to be packed with others as the
    /// file finishes, any other's planned and packed now (`put`). `decode`: the ticks its rows took to decode.
    fn put_ordered<'s>(&mut self, s: &'s crate::scratch::Scratch, meta: Meta, rows: crate::packed::Ordered<'s>, decode: u64) -> io::Result<Put> {
        let (m, a) = (rows.len(), rows.arity());
        if m == 0 || m >= BATCH_ROWS {
            let mut put = self.put(meta, &rows.plan(s))?;
            put.ticks[0] = decode;
            return Ok(put);
        }
        let t0 = crate::packed::ticks();
        // Its values appended to the ones held, a column at a time (`Ordered::col_into`, through a chunk's buffer
        // cleared as far as its rows reach).
        let at = self.vals.len();
        let mut raw = rerail_delta_core::flat::encode::buf();
        let buf = rerail_delta_core::flat::encode::buf_of(&mut raw, m);
        let mut atoms_max: Option<i64> = None;
        for c in 0..a {
            rows.col_into(c, buf);
            // The greatest atom, from its rows as they are (a node path's, `p`, its high 32 bits: decision 0722).
            match meta.types.get(c) {
                Some(b's') => atoms_max = atoms_max.max(buf.iter().copied().max()),
                Some(b'p') => atoms_max = atoms_max.max(buf.iter().map(|&x| x >> 32).max()),
                _ => {}
            }
            // copy: growth: a small put's rows held until its file packs them with the others' (`BATCH_ROWS`).
            self.vals.extend_from_slice(buf);
        }
        // copy: growth: as its values.
        let levels = rows.levels().map(|l| (self.lvals.len(), self.lvals.extend_from_slice(l)).0);
        let [r, d] = rows.ticks();
        let in_order = rows.in_order();
        self.small.push(Small { meta: pending_of(meta, ROWS, (0, 0), (0, 0), atoms_max.unwrap_or(NO_ATOMS)), a, m, at, lead: rows.lead().to_vec(), levels });
        Ok(Put { rows: m, bytes: 0, in_order, ticks: [decode, r, d, 0, crate::packed::ticks() - t0] })
    }

    /// The small puts held (`BATCH_ROWS`) packed: those of one arity, order and levels together as one packed
    /// relation, in the order put, each entry its rows' range of it; one alone as its own. `finish` calls it; a lab
    /// that times the puts calls it first. The bytes placed.
    pub fn place_small(&mut self) -> io::Result<usize> {
        let before = self.block.used();
        let small = std::mem::take(&mut self.small);
        let mut groups: std::collections::BTreeMap<(usize, &[u16], bool), Vec<&Small>> = std::collections::BTreeMap::new();
        for p in &small {
            groups.entry((p.a, &p.lead[..], p.levels.is_some())).or_default().push(p);
        }
        let (vals, lvals) = (std::mem::take(&mut self.vals), std::mem::take(&mut self.lvals));
        for ((a, lead, levelled), group) in groups {
            let n: usize = group.iter().map(|p| p.m).sum();
            let placed = crate::scratch::with(|s| -> io::Result<(usize, usize)> {
                // copy: memory hierarchy: the group's rows into one packed relation's columns, each put's after the one's
                // before.
                let raw: &mut [i64] = s.take(n * a);
                let mut at = 0;
                for p in &group {
                    for c in 0..a {
                        raw[c * n + at..c * n + at + p.m].copy_from_slice(&vals[p.at + c * p.m..p.at + (c + 1) * p.m]);
                    }
                    at += p.m;
                }
                let levels = levelled.then(|| {
                    let l: &mut [i64] = s.take(n);
                    let mut at = 0;
                    for p in &group {
                        let from = p.levels.expect("a group's puts all have levels");
                        // copy: as the rows.
                        l[at..at + p.m].copy_from_slice(&lvals[from..from + p.m]);
                        at += p.m;
                    }
                    &*l
                });
                let prepared = crate::packed::prepare_placed(s, raw, n, a, levels, lead.to_vec());
                if self.block.reserved() - self.block.used() < prepared.bytes() {
                    return Err(room());
                }
                let (packed, _) = prepared.place_in(&self.block);
                let at = self.block.offset_of(std::ptr::from_ref(packed));
                Ok((at, self.block.used() - at))
            })?;
            let whole = group.len() == 1;
            let mut first = 0u32;
            for p in group {
                let m = p.m as u32;
                let mut e = p.meta.clone();
                e.rows = placed;
                e.first = if whole { (0, 0) } else { (first, m) };
                first += m;
                self.pending.push(e);
            }
        }
        Ok(self.block.used() - before)
    }

    /// `rows`, read where they lie (decision 0353 step 8), packed as `put_cols` packs columns: nothing is read into
    /// columns first.
    pub fn put_rows(&mut self, meta: Meta, rows: &dyn crate::packed::RowsIn, levels: Option<&[u32]>, given: crate::packed::Order, laid: Option<&crate::order::Laid>) -> io::Result<Put> {
        let a = rows.arity();
        if capture_dir().is_some() {
            // The rows as given, read a chunk a call (`RowsIn::read`).
            let n = rows.n();
            let mut cols = vec![0i64; n * a];
            for (c, col) in cols.chunks_mut(n.max(1)).enumerate().take(a) {
                for (k, out) in col.chunks_mut(crate::col::CHUNK).enumerate() {
                    rows.read(c, crate::packed::At::From(k * crate::col::CHUNK), out);
                }
            }
            capture(meta.key.rel, &cols, n, a, levels, given, laid);
        }
        // Packing reads no widths (`packed::prepare` takes the arity): nothing allocated a put.
        let spec = crate::relation::Spec { widths: Vec::new(), sort: (a > 0).then_some(0), indexes: Vec::new(), min_log: 0 };
        let n = rows.n();
        crate::scratch::with(|s| {
            // A source that decodes a row whole (`RowsIn::decodes_whole`) decoded once, into the scratch.
            let decoded = rows.decodes_whole().then(|| s.try_take::<i64>(0, n * a).ok()).flatten();
            let t0 = crate::packed::ticks();
            let (ordered, decode) = match decoded {
                Some(cols) => {
                    // Rows that stay as they lie have their columns' statistics gathered as they are decoded.
                    let known = if crate::packed::stays_as_laid(given, laid) {
                        crate::packed::decode_stated(rows, cols)
                    } else {
                        rows.columns_into(cols);
                        None
                    };
                    let decode = crate::packed::ticks() - t0;
                    (crate::packed::order_stated(s, cols, n, a, &spec, levels, given, laid, known), decode)
                }
                None => (crate::packed::order_rows(s, rows, &spec, levels, given, laid), 0),
            };
            self.put_ordered(s, meta, ordered, decode)
        })
    }

    /// An entry of another file of the chain, its rows moved whole into this one (a merge, K4: one `memcpy`, nothing
    /// re-encoded), with `meta` in place of what it records when given (new reads, its rows the same). Only a merge
    /// calls it: the chain past `MAX_FILES`, or most of it replaced; the merged files are swept once it commits.
    pub fn copy(&mut self, kept: &Kept, meta: Option<Meta>) -> io::Result<()> {
        let (from, len) = kept.range;
        let reads: Vec<(&str, u64)> = kept.reads().collect();
        let meta = meta.unwrap_or(Meta { key: kept.key, digest: kept.digest, reads: &reads, types: kept.types });
        let first = if kept.rows.is_whole() { (0, 0) } else { (kept.rows.first, kept.rows.n) };
        // A packed relation small puts share (`BATCH_ROWS`) copied once, each of their entries a range of the copy.
        let key = (kept.file.base_ptr() as usize, from);
        if let Some(&at) = self.copied.get(&key) {
            self.pend(meta, ROWS, (at, len), first, kept.atoms_max.unwrap_or(NO_ATOMS));
            return Ok(());
        }
        let at = self.block.try_alloc(len, 8).ok_or_else(room)?;
        self.copied.insert(key, at);
        // The chain outgrew the blocks a launch binds (`MAX_FILES`), or its bytes are mostly replaced: its newest
        // files' rows move once into one file, and the files they leave are swept (0353 rule 5).
        // SAFETY: `len` bytes just allocated in this open block; the source is the frozen file's range of the rows,
        // whose references are relative and all within it (`Prepared::place_in`), both 8-aligned.
        unsafe { std::ptr::copy_nonoverlapping(kept.file.base_ptr().add(from), self.block.base_ptr().add(at), len) };
        self.pend(meta, ROWS, (at, len), first, kept.atoms_max.unwrap_or(NO_ATOMS));
        Ok(())
    }

    /// A reads-only entry: the relation's rows are the chain's as they are, its reads and digest these.
    pub fn same(&mut self, meta: Meta) {
        self.pend(meta, SAME, (0, 0), (0, 0), NO_ATOMS);
    }

    /// The relation is no longer kept.
    pub fn gone(&mut self, key: FactKey) {
        self.pend(Meta { key, digest: 0, reads: &[], types: &[] }, GONE, (0, 0), (0, 0), NO_ATOMS);
    }

    fn pend(&mut self, meta: Meta, what: u32, rows: (usize, usize), first: (u32, u32), atoms_max: i64) {
        self.pending.push(pending_of(meta, what, rows, first, atoms_max));
    }

    /// The bytes written so far (the small puts held not yet: `BATCH_ROWS`).
    pub fn used(&self) -> usize {
        self.block.used()
    }

    /// The directory written, sorted by key, then the file frozen (truncated to what it holds) and written back as
    /// `flush` says (decision 0481). A key put twice is refused.
    pub fn finish(mut self, flush: Flush) -> io::Result<()> {
        self.place_small()?;
        self.pending.sort_by(|a, b| (a.rel.as_str(), &a.ident, a.part).cmp(&(b.rel.as_str(), &b.ident, b.part)));
        if let Some(w) = self.pending.windows(2).find(|w| (w[0].rel.as_str(), &w[0].ident, w[0].part) == (w[1].rel.as_str(), &w[1].ident, w[1].part)) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, format!("kept relation {} part {} put twice", w[0].rel, w[0].part)));
        }
        // The strings: each relation's name once, then each entry's types.
        let mut strings: Vec<u8> = Vec::new();
        let mut names: std::collections::HashMap<String, (u32, u32)> = std::collections::HashMap::new();
        let mut name = |s: &str, strings: &mut Vec<u8>| {
            *names.entry(s.to_owned()).or_insert_with(|| {
                let at = strings.len() as u32;
                // The relations' names, a string table being built.
                strings.extend_from_slice(s.as_bytes());
                (at, s.len() as u32)
            })
        };
        let mut entries: Vec<(u32, u32, u32, u32)> = Vec::with_capacity(self.pending.len());
        let mut reads: Vec<(u32, u32, u64)> = Vec::new();
        for p in &self.pending {
            let (rel_at, rel_len) = name(&p.rel, &mut strings);
            let reads_at = reads.len() as u32;
            for (r, d) in &p.reads {
                let (at, len) = name(r, &mut strings);
                reads.push((at, len, *d));
            }
            let types_at = strings.len() as u32;
            // The entry's types, the same table.
            strings.extend_from_slice(&p.types);
            entries.push((rel_at, rel_len, reads_at, types_at));
        }
        let es: *mut KeptEntry = self.block.try_alloc_t(self.pending.len().max(1)).ok_or_else(room)?;
        let rs: *mut ReadDigest = self.block.try_alloc_t(reads.len().max(1)).ok_or_else(room)?;
        let ss: *mut u8 = self.block.try_alloc_t(strings.len().max(1)).ok_or_else(room)?;
        let root: *mut KeptRoot = self.block.ptr(self.root);
        // SAFETY: the arrays were just allocated in this open block, sized as written; the root is its own.
        unsafe {
            // The string table built above, into the file it describes.
            std::ptr::copy_nonoverlapping(strings.as_ptr(), ss, strings.len());
            for (i, &(at, len, d)) in reads.iter().enumerate() {
                let r = &mut *rs.add(i);
                r.rel_at = at;
                r.rel_len = len;
                r.digest = d;
            }
            for (i, (p, &(rel_at, rel_len, reads_at, types_at))) in self.pending.iter().zip(&entries).enumerate() {
                let e = es.add(i);
                (*e).ident = p.ident;
                (*e).part = p.part;
                (*e).digest = p.digest;
                (*e).rel_at = rel_at;
                (*e).rel_len = rel_len;
                (*e).reads_at = reads_at;
                (*e).nreads = p.reads.len() as u32;
                (*e).types_at = types_at;
                (*e).ntypes = p.types.len() as u32;
                (*e).what = p.what;
                (*e).atoms_max = p.atoms_max;
                (*e).first = p.first.0;
                (*e).count = p.first.1;
                if p.what == ROWS {
                    self.block.rel(&raw const (*e).rows, self.block.ptr::<Packed>(p.rows.0));
                    (*e).rows_at = p.rows.0 as u64;
                    (*e).rows_len = p.rows.1 as u64;
                }
            }
            self.block.span(&raw const (*root).entries, es, self.pending.len());
            self.block.span(&raw const (*root).reads, rs, reads.len());
            self.block.span(&raw const (*root).strings, ss, strings.len());
        }
        #[cfg(any(unix, windows))]
        {
            self.block.sync_mapped(flush)?;
            let frozen = self.block.freeze();
            frozen.sync_mapped(flush)?;
        }
        #[cfg(not(any(unix, windows)))]
        {
            use std::io::Write as _;
            let frozen = self.block.freeze();
            let mut f = std::fs::File::create(&self.path)?;
            let bytes = frozen.bytes(0, frozen.header().length as usize);
            // The kernel reads and writes a reservation's pages without faulting them in (Windows: `crate::windows`).
            crate::mem::commit(bytes.as_ptr().cast_mut(), bytes.len())?;
            f.write_all(bytes)?;
            if flush.waits() {
                f.sync_data()?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("rerail-kept-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        crate::mapped::make_folder(&d).unwrap();
        d
    }

    fn meta(key: FactKey<'_>, digest: u64) -> Meta<'_> {
        Meta { key, digest, reads: &[], types: &[] }
    }

    /// Rows of two columns, as columns.
    fn put(w: &mut KeptW, m: Meta, rows: &[(i64, i64)], levels: Option<&[u32]>) -> Put {
        let cols: Vec<i64> = rows.iter().map(|r| r.0).chain(rows.iter().map(|r| r.1)).collect();
        w.put_cols(m, &cols, rows.len(), 2, levels, crate::packed::Order::Column, None).unwrap()
    }

    fn rows_of(k: &Kept) -> Vec<Vec<i64>> {
        (0..k.rows.len()).map(|i| k.row(i)).collect()
    }

    const A: [u8; 32] = [1; 32];
    const B: [u8; 32] = [2; 32];

    /// A kept put is written off the run's path, so all its work is on its own thread: a put of many rows out of
    /// order (sorted, encodings chosen, placed: each past the packer's parallel sizes) hands no job to the pool.
    #[test]
    fn a_big_put_runs_on_its_own_thread() {
        let d = dir("own-thread");
        let n: i64 = 600_000;
        let data: Vec<(i64, i64)> = (0..n).map(|i| ((i * 7919) % 600_011, (i * 31) % 70_001)).collect();
        let mut w = KeptW::create(&d.join("c1.blk"), 12, 256 << 20).unwrap();
        let account = std::sync::Arc::new(rerail_context::account::Account::default());
        let p = {
            let _open = rerail_context::account::open(account.clone());
            put(&mut w, meta(FactKey { rel: "calls", ident: &A, part: 0 }, 7), &data, None)
        };
        assert!(!p.in_order && p.rows == n as usize);
        assert_eq!(account.jobs(), [0, 0], "no share of the put on another thread");
        w.finish(Flush::Synced).unwrap();
        let files = [KeptFacts::open(&d.join("c1.blk"), 12).unwrap()];
        let chain = KeptChain { files: &files };
        let got = chain.get(&FactKey { rel: "calls", ident: &A, part: 0 }).unwrap();
        let mut want: Vec<Vec<i64>> = data.iter().map(|r| vec![r.0, r.1]).collect();
        want.sort();
        assert_eq!(rows_of(&got), want);
    }

    /// A kept relation reads from a mapping of its file, its columns lying in that mapping: its rows in canonical
    /// order, its levels following them, what a run checks.
    #[test]
    fn a_kept_relation_is_read_where_it_lies() {
        let d = dir("lies");
        let data: Vec<(i64, i64)> = (0..5_000).map(|i| ((i * 7919) % 5_003, i % 13)).collect();
        let levels: Vec<u32> = (0..5_000).map(|i| i % 4).collect();
        let mut w = KeptW::create(&d.join("c1.blk"), 11, 64 << 20).unwrap();
        let reads = [("defs", 5), ("uses", 6)];
        let p = put(&mut w, Meta { reads: &reads, types: b"ii", ..meta(FactKey { rel: "calls", ident: &A, part: 0 }, 99) }, &data, Some(&levels));
        assert!(!p.in_order && p.rows == 5_000);
        assert!(p.bytes < 5_000 * 16 / 3, "{} bytes for 5,000 rows of two columns", p.bytes);
        w.finish(Flush::Synced).unwrap();
        let files = [KeptFacts::open(&d.join("c1.blk"), 11).unwrap()];
        let chain = KeptChain { files: &files };
        let got = chain.get(&FactKey { rel: "calls", ident: &A, part: 0 }).unwrap();
        assert!(files[0].holds(got.rows), "the rows lie in the kept file's mapping");
        assert_eq!((got.digest, got.types), (99, &b"ii"[..]));
        assert_eq!(got.reads().collect::<Vec<_>>(), [("defs", 5), ("uses", 6)]);
        let mut want: Vec<Vec<i64>> = data.iter().map(|r| vec![r.0, r.1]).collect();
        want.sort();
        assert_eq!(rows_of(&got), want);
        let lv = got.rows.levels().unwrap();
        for (i, row) in rows_of(&got).iter().enumerate() {
            let orig = data.iter().position(|r| (r.0, r.1) == (row[0], row[1])).unwrap();
            assert_eq!(lv.get(i), levels[orig] as i64);
        }
        assert!(chain.get(&FactKey { rel: "calls", ident: &B, part: 0 }).is_none());
        assert!(KeptFacts::open(&d.join("c1.blk"), 12).is_err(), "a file not the row's is refused");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Rows a source decodes whole, a block at a time (`RowsIn::columns_into_telling`).
    struct Told {
        cols: Vec<Vec<i64>>,
        block: usize,
    }

    impl crate::packed::RowsIn for Told {
        fn n(&self) -> usize {
            self.cols[0].len()
        }
        fn arity(&self) -> usize {
            self.cols.len()
        }
        fn get(&self, r: usize, c: usize) -> i64 {
            self.cols[c][r]
        }
        fn decodes_whole(&self) -> bool {
            true
        }
        fn columns_into_telling(&self, out: &mut [i64], done: &mut dyn FnMut(&[i64], usize)) {
            let n = self.n();
            let mut i = 0;
            while i < n {
                let e = (i + self.block).min(n);
                for (c, col) in self.cols.iter().enumerate() {
                    out[c * n + i..c * n + e].copy_from_slice(&col[i..e]);
                }
                done(out, e);
                i = e;
            }
        }
    }

    /// Rows that stay as they lie (one recorded run on their sort column) have their columns' statistics gathered as
    /// they are decoded (`packed::decode_stated`), told a block at a time (blocks no chunk's multiple): the statistics
    /// a pass over the laid out columns gathers, chunk by chunk. The plan takes them where the rows stay as they lie,
    /// not where they move; and the put's entry reads its rows either way.
    #[test]
    fn rows_that_stay_as_they_lie_are_planned_by_the_statistics_their_decode_gathered() {
        use crate::col::{CHUNK, Stats};
        let n = 5_000usize;
        let cols = vec![(0..n as i64).map(|i| i / 3).collect::<Vec<_>>(), (0..n as i64).map(|i| (i * 7919) % 5_003).collect(), (0..n as i64).map(|i| i * 1_000_003 + i % 7).collect()];
        let rows = Told { cols: cols.clone(), block: 1_000 };
        let mut out = vec![0i64; 3 * n];
        let known = crate::packed::decode_stated(&rows, &mut out).expect("past a few rows, statistics");
        assert_eq!(out, cols.concat(), "the rows decoded");
        for (c, col) in cols.iter().enumerate() {
            let (first, last) = (col[0], col[n - 1]);
            let mut want = Stats::piece(first, last, n, None).wanting(crate::packed::sampled_want_of(col));
            for (k, ch) in col.chunks(CHUNK).enumerate() {
                want.push_chunk(k * CHUNK, ch);
            }
            assert_eq!(format!("{:?}", known[c]), format!("{want:?}"), "column {c}'s statistics");
        }
        let laid = crate::order::Laid::one(n as u32, crate::order::Order::on(0, &[]));
        assert!(crate::packed::stays_as_laid(crate::packed::Order::Set, Some(&laid)));
        let spec = crate::relation::Spec { widths: Vec::new(), sort: Some(0), indexes: Vec::new(), min_log: 0 };
        crate::scratch::with(|s| {
            let o = crate::packed::order_stated(s, &out, n, 3, &spec, None, crate::packed::Order::Set, Some(&laid), Some(known.clone()));
            assert!(o.in_order() && o.whole_given(), "rows as they lie: planned by the decode's statistics");
        });
        // Rows that move (column 0 reversed, sorted on it): their decode's statistics are not theirs.
        let moved: Vec<i64> = cols.iter().flat_map(|c| c.iter().rev().copied()).collect();
        crate::scratch::with(|s| {
            let o = crate::packed::order_stated(s, &moved, n, 3, &spec, None, crate::packed::Order::Set, None, Some(known.clone()));
            assert!(!o.in_order());
        });
        // Put whole: its entry reads its rows.
        let d = dir("stated");
        let mut w = KeptW::create(&d.join("c1.blk"), 11, 64 << 20).unwrap();
        w.put_rows(Meta { types: b"iii", ..meta(FactKey { rel: "told", ident: &A, part: 0 }, 5) }, &rows, None, crate::packed::Order::Set, Some(&laid)).unwrap();
        w.finish(Flush::Synced).unwrap();
        let files = [KeptFacts::open(&d.join("c1.blk"), 11).unwrap()];
        let chain = KeptChain { files: &files };
        let got = chain.get(&FactKey { rel: "told", ident: &A, part: 0 }).unwrap();
        assert_eq!(rows_of(&got), (0..n).map(|r| cols.iter().map(|c| c[r]).collect()).collect::<Vec<Vec<i64>>>());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A kept relation's columns resolved once (`Read::column`) and its fills of several columns (`Read::fill`, a run
    /// of `FILL` rows at a time) read what its cells read, across a fill's runs and from any row.
    #[test]
    fn a_kept_relations_columns_and_fills_read_what_cells_read() {
        use crate::bistate::{ColumnRead, Read};
        use crate::ids::{ColumnIndex, RowId};
        let d = dir("fills");
        let data: Vec<(i64, i64)> = (0..600).map(|i| (i * 3, (i * 7919) % 601 - 300)).collect();
        let mut w = KeptW::create(&d.join("c1.blk"), 11, 16 << 20).unwrap();
        put(&mut w, meta(FactKey { rel: "r", ident: &A, part: 0 }, 1), &data, None);
        w.finish(Flush::Synced).unwrap();
        let files = [KeptFacts::open(&d.join("c1.blk"), 11).unwrap()];
        let chain = KeptChain { files: &files };
        let got = chain.get(&FactKey { rel: "r", ident: &A, part: 0 }).unwrap();
        let cols = [ColumnIndex::new(1), ColumnIndex::new(0)];
        let c = got.column(cols[0]);
        for id in (0..600).rev().map(RowId::new) {
            assert_eq!(c.get(id), Read::get(&got, id, cols[0]), "row {id}");
        }
        let (from, n) = (37u32, 563usize);
        let mut out = vec![0i64; 2 * n];
        got.fill(&cols, RowId::new(from), &mut out);
        for i in 0..n {
            let id = RowId::new(from + i as u32);
            assert_eq!([out[i], out[n + i]], [Read::get(&got, id, cols[0]), Read::get(&got, id, cols[1])], "row {id} of the fill");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// An entry records the greatest atom its rows hold, as their packing found it: of its atom columns (`s`) only,
    /// none where it has no atom column or no rows, the same through a reads-only entry and a roll-up's copy.
    #[test]
    fn an_entry_records_its_greatest_atom() {
        let d = dir("atoms");
        let key = |rel, part| FactKey { rel, ident: &A, part };
        let mut w = KeptW::create(&d.join("c1.blk"), 1, 16 << 20).unwrap();
        // Column 1 an atom: its greatest 40, not column 0's 900 (sorted, the last row's), nor the first row's.
        put(&mut w, Meta { types: b"is", ..meta(key("p", 0), 1) }, &[(900, 7), (5, 40), (6, 3)], None);
        put(&mut w, Meta { types: b"ss", ..meta(key("p", 1), 2) }, &[(1, 2), (8, 0)], None);
        put(&mut w, Meta { types: b"ii", ..meta(key("p", 2), 3) }, &[(1, 99)], None);
        put(&mut w, Meta { types: b"ss", ..meta(key("p", 3), 4) }, &[], None);
        w.finish(Flush::Synced).unwrap();
        let mut w = KeptW::create(&d.join("c2.blk"), 2, 16 << 20).unwrap();
        w.same(Meta { types: b"is", reads: &[("x", 9)], ..meta(key("p", 0), 10) });
        w.finish(Flush::Synced).unwrap();
        let files = [KeptFacts::open(&d.join("c1.blk"), 1).unwrap(), KeptFacts::open(&d.join("c2.blk"), 2).unwrap()];
        let v = KeptChain { files: &files };
        let maxes = |v: &KeptChain| -> Vec<Option<i64>> { (0..4).map(|p| v.get(&key("p", p)).unwrap().atoms_max).collect() };
        assert_eq!(maxes(&v), [Some(40), Some(8), None, None]);
        let mut w = KeptW::create(&d.join("c3.blk"), 3, 16 << 20).unwrap();
        for k in v.all() {
            w.copy(&k, None).unwrap();
        }
        w.finish(Flush::Synced).unwrap();
        let rolled = [KeptFacts::open(&d.join("c3.blk"), 3).unwrap()];
        assert_eq!(maxes(&KeptChain { files: &rolled }), [Some(40), Some(8), None, None]);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A partition's entries (`of_part`) are each `(rel, ident)` group's entry of that part, in key order, the same as
    /// a test of every entry: groups of one entry and of many, a part some groups lack, the first and last entries.
    #[test]
    fn a_partitions_entries_are_found_group_by_group() {
        let d = dir("of_part");
        let key = |rel, ident, part| FactKey { rel, ident, part };
        let mut w = KeptW::create(&d.join("c1.blk"), 1, 64 << 20).unwrap();
        let mut puts: Vec<(&str, &[u8; 32], i64)> = Vec::new();
        for p in 0..300 {
            puts.push(("frame", &A, p * 3));
        }
        puts.extend([("lone", &A, 7), ("plan", &A, 0), ("plan", &A, 7), ("plan", &B, 7), ("plan", &B, 897), ("z", &B, 897)]);
        for &(rel, ident, part) in &puts {
            put(&mut w, meta(key(rel, ident, part), part as u64), &[(part, 1)], None);
        }
        w.finish(Flush::Synced).unwrap();
        let f = KeptFacts::open(&d.join("c1.blk"), 1).unwrap();
        for part in [0, 1, 3, 7, 21, 897, 898, -1] {
            let got: Vec<(String, [u8; 32], i64)> = f.of_part(part).map(|(k, _)| (k.rel.to_owned(), *k.ident, k.part)).collect();
            let want: Vec<(String, [u8; 32], i64)> = f.every().filter(|(k, _)| k.part == part).map(|(k, _)| (k.rel.to_owned(), *k.ident, k.part)).collect();
            assert_eq!(got, want, "part {part}");
        }
        assert_eq!(f.of_part(7).count(), 3, "lone, plan A and plan B hold part 7; frame's parts are multiples of 3");
        assert_eq!(f.of_part(897).count(), 3);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// K-R4 (decision 0456): a later file's entry replaces an earlier one's, a gone entry hides it, a reads-only
    /// entry reads the earlier rows with its own reads; a relation's parts come in key order; a roll-up copies the
    /// live entries whole and reads the same.
    #[test]
    fn a_chain_reads_newest_first() {
        let d = dir("chain");
        let key = |rel, ident, part| FactKey { rel, ident, part };
        let mut w = KeptW::create(&d.join("c1.blk"), 1, 16 << 20).unwrap();
        put(&mut w, meta(key("p", &A, 0), 1), &[(1, 1)], None);
        put(&mut w, meta(key("p", &A, 7), 2), &[(2, 2)], None);
        put(&mut w, meta(key("q", &B, 0), 3), &[(3, 3), (4, 4)], Some(&[5, 6]));
        w.finish(Flush::Synced).unwrap();
        let mut w = KeptW::create(&d.join("c2.blk"), 2, 16 << 20).unwrap();
        put(&mut w, meta(key("p", &A, 7), 20), &[(3, 3)], None);
        w.gone(key("p", &A, 0));
        put(&mut w, meta(key("p", &A, 3), 30), &[(1, 1)], None);
        w.same(Meta { reads: &[("x", 9)], ..meta(key("q", &B, 0), 33) });
        w.finish(Flush::Synced).unwrap();
        let files = [KeptFacts::open(&d.join("c1.blk"), 1).unwrap(), KeptFacts::open(&d.join("c2.blk"), 2).unwrap()];
        let v = KeptChain { files: &files };
        assert_eq!(v.of("p").map(|k| (k.key.part, k.digest)).collect::<Vec<_>>(), [(3, 30), (7, 20)]);
        assert!(v.get(&key("p", &A, 0)).is_none(), "gone in the later file");
        assert_eq!(rows_of(&v.get(&key("p", &A, 7)).unwrap()), [vec![3, 3]]);
        let q = v.get(&key("q", &B, 0)).unwrap();
        assert_eq!((q.digest, q.reads().collect::<Vec<_>>(), rows_of(&q)), (33, vec![("x", 9)], vec![vec![3, 3], vec![4, 4]]));
        assert!(files[0].holds(q.rows), "a reads-only entry's rows are the earlier file's");
        assert_eq!(v.all().count(), 3);
        assert_eq!(KeptChain { files: &files[..1] }.all().count(), 3, "the first file alone is as it was");
        assert!(v.superseded_bytes() > 0, "p 0 and p 7 of the first file");
        // The roll-up: each live entry copied whole.
        let mut w = KeptW::create(&d.join("c3.blk"), 3, 16 << 20).unwrap();
        for k in v.all() {
            w.copy(&k, None).unwrap();
        }
        w.finish(Flush::Synced).unwrap();
        let rolled = [KeptFacts::open(&d.join("c3.blk"), 3).unwrap()];
        let r = KeptChain { files: &rolled };
        type Flat = Vec<(String, i64, u64, Vec<(String, u64)>, Vec<Vec<i64>>, Option<Vec<i64>>)>;
        let flat = |c: &dyn KeptRead| -> Flat {
            c.all()
                .map(|k| {
                    let reads = k.reads().map(|(a, b)| (a.to_owned(), b)).collect();
                    let levels = k.rows.levels().map(|l| (0..l.len()).map(|i| l.get(i)).collect());
                    (k.key.rel.to_owned(), k.key.part, k.digest, reads, rows_of(&k), levels)
                })
                .collect()
        };
        assert_eq!(flat(&r), flat(&v));
        assert_eq!(r.superseded_bytes(), 0);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Small puts (`BATCH_ROWS`) of one arity and order are packed together as the file finishes, each entry a range
    /// of one packed relation: each reads its own rows alone, in its order, a probe of its leading column within
    /// them; a put of more rows is packed alone. A roll-up copies the shared packed relation once.
    #[test]
    fn small_puts_are_packed_together() {
        let d = dir("together");
        let key = |rel, part| FactKey { rel, ident: &A, part };
        let mut w = KeptW::create(&d.join("c1.blk"), 4, 16 << 20).unwrap();
        // Out of order and with a duplicate: each put sorted and made distinct alone.
        let parts: Vec<Vec<(i64, i64)>> = (1..=40).map(|p| (0..p % 7 + 1).rev().map(|i| (i * 3, p)).chain([(0, p)]).collect()).collect();
        for (p, rows) in parts.iter().enumerate() {
            let put = put(&mut w, meta(key("live", p as i64 + 1), p as u64), rows, None);
            assert_eq!((put.rows, put.bytes), (rows.len() - 1, 0), "held until the file finishes");
        }
        let big: Vec<(i64, i64)> = (0..BATCH_ROWS as i64).map(|i| (i, 1)).collect();
        put(&mut w, meta(key("big", 0), 9), &big, None);
        w.finish(Flush::Synced).unwrap();
        let files = [KeptFacts::open(&d.join("c1.blk"), 4).unwrap()];
        let v = KeptChain { files: &files };
        let shared = std::ptr::from_ref(v.get(&key("live", 1)).unwrap().rows.packed);
        for (p, rows) in parts.iter().enumerate() {
            let k = v.get(&key("live", p as i64 + 1)).unwrap();
            assert!(std::ptr::eq(k.rows.packed, shared) && !k.rows.is_whole(), "part {}: a range of the one packed relation", p + 1);
            let mut want: Vec<Vec<i64>> = rows.iter().map(|r| vec![r.0, r.1]).collect();
            want.sort();
            want.dedup();
            assert_eq!(rows_of(&k), want, "part {}", p + 1);
            let threes: Vec<i64> = want.iter().filter(|r| r[0] == 3).map(|r| r[1]).collect();
            assert_eq!(k.rows.probe(&[0], &[3]).map(|i| k.rows.get(i, 1)).collect::<Vec<_>>(), threes, "part {}'s 3 alone", p + 1);
            assert_eq!(k.rows.probe(&[0], &[1]).count(), 0);
        }
        let b = v.get(&key("big", 0)).unwrap();
        assert!(b.rows.is_whole() && !std::ptr::eq(b.rows.packed, shared), "a put of BATCH_ROWS rows packed alone");
        let shares: usize = v.of("live").map(|k| k.bytes()).sum();
        let whole = v.get(&key("live", 1)).unwrap().range.1;
        assert!(shares <= whole && shares + 40 >= whole, "the entries' shares of the packed relation's {whole} bytes: {shares}");
        let mut w = KeptW::create(&d.join("c2.blk"), 5, 16 << 20).unwrap();
        for k in v.all() {
            w.copy(&k, None).unwrap();
        }
        w.finish(Flush::Synced).unwrap();
        let rolled = [KeptFacts::open(&d.join("c2.blk"), 5).unwrap()];
        let r = KeptChain { files: &rolled };
        assert!(r.of("live").all(|k| std::ptr::eq(k.rows.packed, r.get(&key("live", 1)).unwrap().rows.packed)), "copied once, shared as it was");
        assert_eq!(r.all().map(|k| rows_of(&k)).collect::<Vec<_>>(), v.all().map(|k| rows_of(&k)).collect::<Vec<_>>());
        assert!(rolled[0].bytes() < files[0].bytes() + 4096, "{} bytes rolled up from {}", rolled[0].bytes(), files[0].bytes());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A key put twice in one file is refused.
    #[test]
    fn a_key_put_twice_is_refused() {
        let d = dir("twice");
        let mut w = KeptW::create(&d.join("c1.blk"), 1, 16 << 20).unwrap();
        put(&mut w, meta(FactKey { rel: "p", ident: &A, part: 0 }, 1), &[(1, 1)], None);
        put(&mut w, meta(FactKey { rel: "p", ident: &A, part: 0 }, 1), &[(1, 1)], None);
        assert!(w.finish(Flush::Synced).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(not(feature = "trust-mapped"))]
    #[test]
    fn kept_str_at_and_corrupt_entry_handle_overflow_without_oob() {
        // `str_at` with wrapping u32 `at + len` or OOB must return "" cleanly, never panic or wrap.
        let strings = b"hello_world";
        assert_eq!(str_at(strings, u32::MAX, 10), "");
        assert_eq!(str_at(strings, 8, 100), "");
        assert_eq!(str_at(strings, 0, 5), "hello");

        // Corrupt a `KeptEntry`'s `reads_at + nreads` and `rows` Rel inside a mutable copy of a valid kept block.
        let d = dir("corrupt_entry");
        let path = d.join("k.blk");
        let mut w = KeptW::create(&path, 9, 4 << 20).unwrap();
        put(&mut w, meta(FactKey { rel: "r", ident: &A, part: 0 }, 1), &[(1, 2)], None);
        w.finish(Flush::Synced).unwrap();

        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_dir_all(&d);
        let b = Block::anon(kind::KEPT, bytes.len().next_multiple_of(crate::block::PAGE));
        // SAFETY: copy valid frozen block image into anonymous mutable block for TOCTOU corruption test.
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), b.base_ptr(), bytes.len());
        }
        let kf = KeptFacts::over(b, 9).expect("valid kept block");
        let e_ptr = kf.entries().as_ptr().cast_mut();
        // Corrupt `reads_at + nreads` to overflow u32.
        unsafe {
            (*e_ptr).reads_at = u32::MAX;
            (*e_ptr).nreads = 4;
        }
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = kf.find(&FactKey { rel: "r", ident: &A, part: 0 });
        }));
        assert!(r.is_err(), "corrupt KeptEntry reads_at + nreads overflow must panic cleanly");
    }
}
