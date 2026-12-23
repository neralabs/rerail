//! A space's kept facts (decisions 0401, 0456): a chain of frozen files in `<store>.facts/<space>/`, each a
//! `rerail_blocks::kept` file whose entries' rows are packed (each column in the bits its values need), mapped by every
//! process that reads the space. SQLite keeps only which files the chain has (`facts_chain`), replaced in the
//! transaction that commits a run's writes.
//!
//! The store's writer appends the space's next file behind the run (`write_space`): what the run put, packed there
//! (0456 K3: freezing is encoding). Rows stay in the file they were written in (the user, 2026-11-28): a write merges
//! files only when the chain would hold more than a launch reading it binds (`kept::MAX_FILES`), then the newest ones,
//! as few as bring it back within and each next one that weighs no more than twice what joins it, so the files' sizes
//! grow geometrically; or the whole chain, when what its newer entries replaced outweighs what it still reads. A
//! merged entry is moved whole (one `memcpy`). Each file is made under a name no reader opens, frozen, renamed into place
//! and its directory synced before its row names it. The files a committed write replaced are removed by the next
//! write (`sweep`): the transaction may still roll back when this one returns, and a process that mapped one keeps
//! reading it.

use super::atoms::stored::{clone_file, new_tag, private_dir, sync_dir};
use super::{StoreError, StoreResult};
use rerail_blocks::kept::{FactKey, KeptChain, KeptFacts, KeptRead, KeptW, MAX_FILES, Meta, Newest};
use rerail_blocks::packed::RowsIn;
use rerail_blocks::relation::{Relation, RelationW as _, View};
use rusqlite::Connection;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Maps a forked process's atom ids to the store's, in place.
type MapIds<'a> = &'a dyn Fn(&mut [i64]) -> StoreResult<()>;

/// The bytes of replaced rows under which a chain is not rolled up for them: a roll-up then saves less than it costs.
const ROLL_FLOOR: usize = 1 << 20;

// The puts' types (`KeptPut`, `KeptWhat`, `KeptRows`, `KeptPicked`, `BlockFlat`) are the store base's
// (`kept_facts/base.rs`), which the observer makes its puts with: re-exported here, where they were.
pub use rerail_store_base::content_store::kept_facts::base::*;
// The same path as the store base's, for a crate whose `content_store` is either (rerail-facts-base: the store in its tests).
pub use rerail_store_base::content_store::kept_facts::base;

/// The relation a space's reader records are kept under (decision 0401 step 8, F4): an entry a program (its key, the
/// run's `prepared_key`), its rows the identities of the entries that program asked or put in the space, four words
/// each. A record only grows: the writer adds a put of one to the record kept (`write_space`). Collection keeps what
/// a live program's record names (`collect_kept_facts`). No relation's name starts with a NUL.
pub const READERS: &str = "\0readers";

/// The relation a partition's holder is kept under (t33 step 3): one row, the SHA-256 key of the source that holds
/// the space's entries of that partition, and the plan they were made under (zeros for none), four words each.
/// Collection drops a held partition once the store keeps no source of that key, or once its plan is dead
/// (`collect_kept_facts`), as the facts memo's rows died with their source or their plan: a memo entry kept as kept
/// facts lives exactly as long as the memo row it replaced would have.
///
/// A holder is put with its partition's whole entry: the writer drops what else the partition kept (`write_chain`),
/// and a wave's earlier puts of it (`KeptGather::add`), so its user writes an entry without reading what it was.
pub const HOLDER: &str = "\0holder";

fn holder_ident() -> [u8; 32] {
    use sha2::Digest as _;
    sha2::Sha256::digest(b"rerail.kept-facts/holder/v1").into()
}

/// `rel`'s rows of partition `part`: `n` rows of `types.len()` words, which `fill` gives row by row, written into a
/// block of their own as they are given (`BlockFlat`, never a heap vector) and digested there; with none, the
/// partition's rows of `rel` gone. A fill that gives other than `n` whole rows is refused. Kept as given: in the order
/// given, none dropped (`sorted_put` keeps them sorted on every column).
pub fn filled_put<E: Into<StoreError>>(rel: &str, ident: [u8; 32], part: i64, types: &[u8], n: usize, fill: impl FnOnce(&mut dyn FnMut(i64)) -> Result<(), E>) -> StoreResult<KeptPut> {
    block_put(rel, ident, part, types, n, true, fill)
}

/// `filled_put`, its rows kept sorted on every column (columns ascending, duplicates dropped; not sorted when they
/// come in that order, as the store's tables do), the order recorded: a probe of leading columns is a range
/// (`Packed::probe`), and the prefilter merges its runs on them.
pub fn sorted_put<E: Into<StoreError>>(rel: &str, ident: [u8; 32], part: i64, types: &[u8], n: usize, fill: impl FnOnce(&mut dyn FnMut(i64)) -> Result<(), E>) -> StoreResult<KeptPut> {
    block_put(rel, ident, part, types, n, false, fill)
}

fn block_put<E: Into<StoreError>>(rel: &str, ident: [u8; 32], part: i64, types: &[u8], n: usize, given: bool, fill: impl FnOnce(&mut dyn FnMut(i64)) -> Result<(), E>) -> StoreResult<KeptPut> {
    use sha2::Digest as _;
    let width = types.len();
    let (what, digest) = if n == 0 {
        (KeptWhat::Gone, 0)
    } else {
        // Not as given: a store table, sorted on every column (`sorted_put`).
        let mut block = if given { BlockFlat::new(n, width, true) } else { BlockFlat::new(n, width, false).sorted_on_every_column() };
        let mut h = sha2::Sha256::new();
        let mut given = 0;
        fill(&mut |v| {
            if given < n * width {
                block.put(given / width, given % width, v);
                h.update(v.to_le_bytes());
            }
            given += 1;
        })
        .map_err(Into::into)?;
        if given != n * width {
            return Err(StoreError::Invalid(format!("{rel}: {given} values for {n} rows of {width}")));
        }
        (KeptWhat::Picked(Box::new(block)), u64::from_le_bytes(h.finalize()[..8].try_into().expect("8 bytes")))
    };
    Ok(KeptPut { rel: rel.to_owned(), ident, part, digest, reads: Vec::new(), types: types.to_vec(), what })
}

/// The put that makes the source of SHA-256 key `source`, and `plan`, partition `part`'s holder in its space.
pub fn holder_put(part: i64, source: [u8; 32], plan: Option<[u8; 32]>) -> KeptPut {
    let mut row = BlockFlat::new(1, 8, true);
    for (c, w) in source.as_chunks::<8>().0.iter().chain(plan.unwrap_or([0; 32]).as_chunks::<8>().0).enumerate() {
        row.put(0, c, i64::from_le_bytes(*w));
    }
    let digest = u64::from_le_bytes(source[..8].try_into().expect("8 bytes")) ^ plan.map_or(0, |p| u64::from_le_bytes(p[..8].try_into().expect("8 bytes")));
    KeptPut { rel: HOLDER.into(), ident: holder_ident(), part, digest, reads: Vec::new(), types: b"iiiiiiii".to_vec(), what: KeptWhat::Picked(Box::new(row)) }
}

/// The put that makes `plan` alone partition `part`'s holder in its space: held while the plan is not dead, whatever
/// sources the store keeps (a holder of no source, its key zero).
pub fn plan_holder_put(part: i64, plan: [u8; 32]) -> KeptPut {
    holder_put(part, [0; 32], Some(plan))
}

/// The source key and plan a holder entry names.
fn holder_of(entry: &rerail_blocks::kept::Kept<'_>) -> Option<([u8; 32], Option<[u8; 32]>)> {
    if entry.rows.len() != 1 || entry.types.len() != 8 {
        return None;
    }
    let digest = |at: usize| {
        let mut d = [0u8; 32];
        for (c, w) in d.as_chunks_mut::<8>().0.iter_mut().enumerate() {
            *w = entry.rows.get(0, at + c).to_le_bytes();
        }
        d
    };
    let plan = digest(4);
    Some((digest(0), (plan != [0; 32]).then_some(plan)))
}

/// A reader record's put: program `key`'s `idents`, sorted, as rows of four words, digested.
fn readers_put(key: [u8; 32], idents: &BTreeSet<[u8; 32]>) -> KeptPut {
    use sha2::Digest as _;
    let mut rows = BlockFlat::new(idents.len(), 4, true);
    let mut w = rows.writer();
    let mut hash = sha2::Sha256::new();
    for id in idents {
        hash.update(id);
        w.extend(id.as_chunks::<8>().0.iter().map(|w| i64::from_le_bytes(*w)));
    }
    let digest = u64::from_le_bytes(hash.finalize()[..8].try_into().expect("8 bytes"));
    KeptPut { rel: READERS.into(), ident: key, part: 0, digest, reads: Vec::new(), types: b"iiii".to_vec(), what: KeptWhat::Picked(Box::new(rows)) }
}

/// The identities a kept reader record names.
pub fn record_idents<'a>(record: &'a rerail_blocks::kept::Kept<'_>) -> impl Iterator<Item = [u8; 32]> + 'a {
    (0..record.rows.len()).map(|i| {
        let mut id = [0u8; 32];
        for (c, w) in id.as_chunks_mut::<8>().0.iter_mut().enumerate() {
            *w = record.rows.get(i, c).to_le_bytes();
        }
        id
    })
}

/// The identities a reader record's put names (`readers_put`): its rows, read where they lie.
fn put_idents(p: &KeptPut) -> Vec<[u8; 32]> {
    let KeptWhat::Picked(rows) = &p.what else { return Vec::new() };
    (0..rows.n()).map(|r| {
        let mut id = [0u8; 32];
        for (c, w) in id.as_chunks_mut::<8>().0.iter_mut().enumerate() {
            *w = rows.get(r, c).to_le_bytes();
        }
        id
    })
    .collect()
}

/// What a run's program asked or put of each space's entries (decision 0401 step 8), bound in the run's context
/// (`KeptReader`) by a run whose program the store keeps: recorded in the space as the program's reader record, in
/// the file of the puts that name them or, for what it only asked, at the run's end (`flush`), before its manifest.
pub struct ReaderLog {
    key: [u8; 32],
    spaces: std::sync::Mutex<HashMap<[u8; 32], Asked>>,
}

/// A space's identities a run's program asked or put: those its record holds or will (`known`, the stored record's
/// read at the first ask), and those asked that no write records yet.
#[derive(Default)]
struct Asked {
    seeded: bool,
    known: HashSet<[u8; 32]>,
    pending: BTreeSet<[u8; 32]>,
}

/// The run's reader log, in its context (decision 0442: the context goes with its jobs); none for a run whose
/// program no manifest will name.
#[derive(Clone, Default)]
pub struct KeptReader(pub Option<std::sync::Arc<ReaderLog>>);

impl ReaderLog {
    pub fn new(key: [u8; 32]) -> ReaderLog {
        ReaderLog { key, spaces: Default::default() }
    }

    /// `ident` asked in `space`; `stored`: the program's record as the space keeps it, read at a space's first ask.
    pub fn asked(&self, space: &[u8; 32], ident: &[u8; 32], stored: impl FnOnce(&[u8; 32]) -> Vec<[u8; 32]>) {
        let mut spaces = self.spaces.lock().unwrap_or_else(|e| e.into_inner());
        let a = spaces.entry(*space).or_default();
        if !a.seeded {
            a.seeded = true;
            a.known.extend(stored(&self.key));
        }
        if a.known.insert(*ident) {
            a.pending.insert(*ident);
        }
    }

    /// The record's put to write with `idents` put in `space`: those and what was asked, when any is new.
    fn put(&self, space: &[u8; 32], idents: impl Iterator<Item = [u8; 32]>) -> Option<KeptPut> {
        let mut spaces = self.spaces.lock().unwrap_or_else(|e| e.into_inner());
        let a = spaces.entry(*space).or_default();
        let mut new = std::mem::take(&mut a.pending);
        new.extend(idents.filter(|id| a.known.insert(*id)));
        (!new.is_empty()).then(|| readers_put(self.key, &new))
    }

    /// What was asked and no write recorded, queued for each space: before the run's manifest, which names the key.
    pub fn flush(&self, store: &super::ContentStore) {
        let pending: Vec<([u8; 32], BTreeSet<[u8; 32]>)> = {
            let mut spaces = self.spaces.lock().unwrap_or_else(|e| e.into_inner());
            spaces.iter_mut().filter(|(_, a)| !a.pending.is_empty()).map(|(s, a)| (*s, std::mem::take(&mut a.pending))).collect()
        };
        for (space, idents) in pending {
            store.queue_kept(space, vec![readers_put(self.key, &idents)]);
        }
    }
}

/// The directory of a store's kept facts.
pub fn facts_dir(store: &Path) -> PathBuf {
    let mut p = store.as_os_str().to_owned();
    p.push(".facts");
    PathBuf::from(p)
}

pub fn space_dir(store: &Path, space: &[u8; 32]) -> PathBuf {
    facts_dir(store).join(rerail_prof::code_rule_dsl::prof::lower_hex(&space[..]))
}

/// A space's chain as its rows name it, oldest first: (seq, name, tag).
pub type ChainRows = Vec<(i64, String, u64)>;

/// The rows of `space`'s chain; empty when it keeps no facts.
pub fn chain_rows(connection: &Connection, space: &[u8; 32]) -> StoreResult<ChainRows> {
    let mut st = connection.prepare_cached("SELECT seq, name, tag FROM main.facts_chain WHERE space = ?1 ORDER BY seq")?;
    let rows = st.query_map([&space[..]], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)? as u64)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// `space`'s chain rows as the store's last commit names them, read on a connection of its own, outside any
/// transaction a reader's connection is in.
fn last_commit_rows(store: &Path, space: &[u8; 32]) -> StoreResult<ChainRows> {
    let c = Connection::open_with_flags(store, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|e| StoreError::Invalid(e.to_string()))?;
    chain_rows(&c, space)
}

/// A space's files, mapped, oldest first.
#[derive(Default)]
pub struct KeptSpace {
    pub files: Vec<KeptFacts>,
}

impl KeptSpace {
    /// The files `rows` name, mapped, each checked against its tag.
    pub fn open(store: &Path, space: &[u8; 32], rows: &ChainRows) -> StoreResult<KeptSpace> {
        Self::mapped(store, space, rows).map_err(|(path, e)| StoreError::Corrupt(format!("a space's kept facts: {}: {e}", path.display())))
    }

    /// `space` as connection `t` finds it: its chain's rows, read, then the files they name, mapped; `None` when it
    /// keeps none. A writer's commit sweeps the files it replaced (`sweep`), and one the rows named can go between
    /// the read and the mapping (another shared object's writer in this process, or another process): the rows are
    /// read again, and name the files that commit wrote. Outside a transaction each read is the store's last commit;
    /// inside a write transaction no commit comes between; inside a read transaction the rows are read again on a
    /// connection of their own (`last_commit_rows`). A file gone from the last commit's rows is corruption.
    pub fn read(store: &Path, t: &Connection, space: &[u8; 32]) -> StoreResult<Option<KeptSpace>> {
        Ok(Self::read_rows(store, t, space)?.map(|(_, kept)| kept))
    }

    /// `read`, with the rows the space was mapped by (a reader that keeps a mapping while its chain stays).
    pub fn read_rows(store: &Path, t: &Connection, space: &[u8; 32]) -> StoreResult<Option<(ChainRows, KeptSpace)>> {
        Self::settle(store, t, space, chain_rows(t, space)?)
    }

    /// `read_rows` from `rows`, read on `t` earlier: the rows read again where a file they name is gone.
    pub(crate) fn settle(store: &Path, t: &Connection, space: &[u8; 32], mut rows: ChainRows) -> StoreResult<Option<(ChainRows, KeptSpace)>> {
        loop {
            if rows.is_empty() {
                return Ok(None);
            }
            match Self::mapped(store, space, &rows) {
                Ok(kept) => return Ok(Some((rows, kept))),
                Err((path, e)) => {
                    // Read again on `t`, then on a connection of its own: inside a transaction (a virtual table's
                    // statement), `t` reads its snapshot, whose rows name the files a later commit swept, however
                    // often it reads them.
                    let again = match e.kind() == std::io::ErrorKind::NotFound {
                        true => match chain_rows(t, space)? {
                            now if now != rows => Some(now),
                            _ => Some(last_commit_rows(store, space)?),
                        },
                        false => None,
                    };
                    match again {
                        Some(now) if now != rows => rows = now,
                        _ => return Err(StoreError::Corrupt(format!("a space's kept facts: {}: {e}", path.display()))),
                    }
                }
            }
        }
    }

    /// `open`'s files, or the first that does not open, with why.
    fn mapped(store: &Path, space: &[u8; 32], rows: &ChainRows) -> Result<KeptSpace, (PathBuf, std::io::Error)> {
        let dir = space_dir(store, space);
        let files = rows
            .iter()
            .map(|(_, name, tag)| {
                let path = dir.join(name);
                KeptFacts::open(&path, *tag).map_err(|e| (path, e))
            })
            .collect::<Result<_, _>>()?;
        Ok(KeptSpace { files })
    }

    /// The space as one.
    pub fn view(&self) -> KeptChain<'_> {
        KeptChain { files: &self.files }
    }
}

/// Removes the files of `dir` that `rows` (read in the write transaction) do not name: the files a committed write
/// replaced, a rolled-back write's, a crashed maker's under its making name. A process mapping one keeps reading it.
/// A staged file (`KeptStage`, named `s-…`) is removed only while no run of any process or context stages one in this
/// space (`STAGING_LOCK`, taken exclusive): until its wave's commit names it, its run holds the lock shared.
fn sweep(dir: &Path, rows: &ChainRows) {
    let named: HashSet<&str> = rows.iter().map(|(_, n, _)| n.as_str()).collect();
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    // No lock: no run ever staged here.
    let lock = staging_lock(dir, false);
    let quiet = lock.as_ref().map_or_else(|e| e.kind() == std::io::ErrorKind::NotFound, |f| f.try_lock().is_ok());
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if named.contains(name.as_str()) || name == STAGING_LOCK || (!quiet && name.starts_with(STAGED_PREFIX)) {
            continue;
        }
        let path = e.path();
        clear_readonly(&path);
        let _ = std::fs::remove_file(path);
    }
}

fn clear_readonly(path: &Path) {
    #[cfg(windows)]
    if let Ok(meta) = std::fs::metadata(path) {
        let mut perms = meta.permissions();
        if perms.readonly() {
            perms.set_readonly(false);
            let _ = std::fs::set_permissions(path, perms);
        }
    }
    #[cfg(not(windows))]
    let _ = path;
}

/// A space directory's lock on its staged files (`KeptStage`): a run holds it shared from staging a file until its
/// wave's commit linked it (`StagedFile::held`), and a sweep removes a staged file only under it exclusive. A file
/// lock, so runs in other contexts (decision 0442) and other processes see it, and a crashed run's goes with it: its
/// staged files are the next sweep's. In-process bookkeeping missed the first: one context's sweep removed another
/// context's staged file in the same store before its commit named it, and every reader then found the chain naming a
/// file that was not there ("corrupt content store").
const STAGING_LOCK: &str = "staging.lock";
const STAGED_PREFIX: &str = "s-";

/// The lock of space directory `dir`, made where `create` (a stager's); a sweep's finds none where no run ever staged.
fn staging_lock(dir: &Path, create: bool) -> std::io::Result<std::fs::File> {
    let mut o = std::fs::OpenOptions::new();
    o.read(true).write(true).create(create).truncate(false);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    o.open(dir.join(STAGING_LOCK))
}

/// A space's puts written to a file of their own ahead of their wave (`KeptStage`): what its commit links.
#[derive(Clone)]
struct StagedFile {
    space: [u8; 32],
    name: String,
    tag: u64,
    /// The bytes its file takes on the disk, which its chain row records (`segments::file_bytes`).
    bytes: u64,
    /// Its space's `STAGING_LOCK`, held shared until every copy of this is dropped: after its commit.
    _held: std::sync::Arc<std::fs::File>,
}

/// A gather's stage job until one takes it: the cores (`cores_spawn`), its wave's commit, or a reader of its files,
/// whichever comes first, so none waits for a core that never takes it.
type StageTask = Arc<std::sync::Mutex<Option<KeptStage>>>;

/// Runs `task`'s stage job if no one has taken it.
fn run_stage(task: &StageTask) {
    let stage = task.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(stage) = stage {
        stage.run();
    }
}

/// Where a gather's stage job leaves its files for the gather's commit job: `None` until it ran, the commit waiting.
type StagedSlot = std::sync::Arc<(std::sync::Mutex<Option<Result<Vec<StagedFile>, String>>>, std::sync::Condvar)>;

/// Whether `p` is written ahead of its wave (`KeptStage`): its rows are columns as they are, no atom column that a
/// forked process maps to the store's ids at its commit, and no documents' places the commit's transaction finds.
/// Not a reader record: it only grows (decision 0401 step 8), the record the chain holds joined in the commit's
/// transaction (`write_chain`); staged alone, the newest wave's record hid every earlier one's, and the next run asked
/// their entries again and wrote its record, a write in a warm run.
/// An atom column (a symbol's, `s`; a node path's, `p`, its high 32 bits an atom, decision 0722) is staged where the
/// process is not forked (decision 0741): its ids are the store's already, and only a forked one maps them at its
/// commit.
fn stages(p: &KeptPut, forked: bool) -> bool {
    p.rel != READERS && matches!(p.what, KeptWhat::Rows(_) | KeptWhat::Picked(_)) && (!forked || !p.types.iter().any(|t| matches!(t, b's' | b'p')))
}

/// A kept gather's rows, written as it closes (`Gather::close`): each space's in a file of its own, on a job of the
/// cores, outside any transaction, and let go. Its wave's commit (`KeptWrite`) only links the files into their chains.
/// Held until the wave sealed, a cold run's kept puts were 2.3 GB of the writer's queue at the cross part's peak
/// (3,089 files). On the cores, not the writer's lane: a reader of the space reads the files as soon as they are made
/// (`PendingWave`), not once every wave sealed before has committed.
pub(super) struct KeptStage {
    spaces: Vec<([u8; 32], Vec<KeptPut>)>,
    waves: Vec<PendingOf>,
    slot: StagedSlot,
    path: PathBuf,
    flush: rerail_blocks::block::Flush,
}

/// A space's queued wave, as its stage job makes it readable: the keys the commit writes other than in its staged file
/// (`hidden`: a retag, a gone entry, a documents' table, rows a forked process maps at the commit), and whether the
/// commit does what no file shows (a held partition's other entries gone: `unreadable`).
struct PendingOf {
    space: [u8; 32],
    wave: Arc<PendingWave>,
    hidden: Vec<(String, [u8; 32], i64)>,
    unreadable: bool,
}

impl KeptStage {
    fn run(mut self) {
        // A panic is the stage's failure: its commit fails, its readers wait for the commit, none waits for ever.
        let spaces = std::mem::take(&mut self.spaces);
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| spaces.into_iter().map(|(space, puts)| stage_space(&self.path, &space, &puts, self.flush)).collect::<StoreResult<Vec<_>>>()))
            .unwrap_or_else(|_| Err(StoreError::Invalid("staging a kept gather's rows panicked".into())));
        for p in &self.waves {
            let files = match &made {
                Ok(files) if !p.unreadable => {
                    let mut out = Vec::new();
                    let mut held = Vec::new();
                    if let Some(f) = files.iter().find(|f| f.space == p.space) {
                        out.push((f.name.clone(), f.tag));
                        held.push(Arc::clone(&f._held));
                    }
                    match (!p.hidden.is_empty()).then(|| gone_file(&self.path, &p.space, &p.hidden, self.flush)).transpose() {
                        Ok(gone) => {
                            if let Some(g) = gone {
                                out.push((g.name.clone(), g.tag));
                                held.push(Arc::clone(&g._held));
                            }
                            Some((out, held))
                        }
                        Err(_) => None,
                    }
                }
                _ => None,
            };
            p.wave.made(files);
        }
        let (slot, ready) = &*self.slot;
        *slot.lock().expect("the staged slot") = Some(made.map_err(|e| e.to_string()));
        ready.notify_all();
    }
}

/// A file of `space`'s directory naming `keys` gone, read after a queued wave's staged file (`PendingWave`): never
/// linked into the chain, swept as a staged file is once no run stages in the space.
fn gone_file(store: &Path, space: &[u8; 32], keys: &[(String, [u8; 32], i64)], flush: rerail_blocks::block::Flush) -> StoreResult<StagedFile> {
    let dir = space_dir(store, space);
    private_dir(&dir).map_err(StoreError::io("make folder", &dir))?;
    let tag = loop {
        let t = new_tag();
        if t != 0 {
            break t;
        }
    };
    let name = format!("{STAGED_PREFIX}{tag:016x}.blk");
    let path = dir.join(&name);
    let lock = dir.join(STAGING_LOCK);
    let held = staging_lock(&dir, true).map_err(StoreError::io("open", &lock))?;
    held.lock_shared().map_err(StoreError::io("lock", &lock))?;
    let mut w = KeptW::create(&path, tag, 1 << 20).map_err(StoreError::io("create", &path))?;
    for (rel, ident, part) in keys {
        w.gone(FactKey { rel, ident, part: *part });
    }
    w.finish(flush).map_err(StoreError::io("write", &path))?;
    Ok(StagedFile { space: *space, name, tag, bytes: 0, _held: std::sync::Arc::new(held) })
}

/// A kept wave queued for a space and not committed yet, as the space's readers see it meanwhile (decisions 0102 §2
/// and 0765: a queued write is read from memory until it is written): the files its stage job made, the staged rows
/// its commit links and the keys its commit writes otherwise, gone. A reader binds what the commit will hold, or
/// misses a key whose entry the commit writes, and never waits for the writer's commits. Registered as the wave's
/// gather's keys are queued (`KeptGather::reserve`), in that order; let go once its space is queued no more, after its
/// commit (`ContentStore::when_written`): a reader then reads the committed chain, which names its files.
type MadeWave = (Vec<(String, u64)>, Vec<Arc<std::fs::File>>);
type PendingWaveMap = HashMap<(PathBuf, [u8; 32]), Vec<Arc<PendingWave>>>;

pub(super) struct PendingWave {
    order: u64,
    /// Its stage job, which a reader runs where no one has yet (`StageTask`); set as its gather closes.
    stage: std::sync::OnceLock<StageTask>,
    /// `None` while its files are made; then the files (name, tag), oldest first, with their locks (a sweep keeps
    /// them while held), or `None` where they show the commit wrongly (the reader waits for the commit, as before).
    made: std::sync::Mutex<Option<Option<MadeWave>>>,
}

impl PendingWave {
    fn made(&self, files: Option<MadeWave>) {
        *self.made.lock().expect("a pending wave") = Some(files);
    }

    /// Its files once made (`Some`), `Some(None)` where it is not readable ahead of its commit.
    fn files(&self) -> Option<Option<Vec<(String, u64)>>> {
        self.made.lock().expect("a pending wave").as_ref().map(|m| m.as_ref().map(|(files, _)| files.clone()))
    }
}

/// The kept waves queued and not committed, by store and space (`PendingWave`), for the shared object (decision 0442),
/// as its writers are.
#[derive(Default)]
struct PendingKept {
    waves: std::sync::Mutex<PendingWaveMap>,
    next: std::sync::atomic::AtomicU64,
}

fn pending_kept() -> Arc<PendingKept> {
    rerail_prof::code_rule_dsl::logic::profile::shared::<PendingKept>()
}

impl PendingKept {
    fn register(&self, store: &Path, space: [u8; 32]) -> Arc<PendingWave> {
        let wave = Arc::new(PendingWave { order: self.next.fetch_add(1, std::sync::atomic::Ordering::Relaxed), stage: Default::default(), made: Default::default() });
        self.waves.lock().expect("the pending kept waves").entry((store.to_owned(), space)).or_default().push(Arc::clone(&wave));
        wave
    }

    fn remove(&self, store: &Path, space: &[u8; 32], wave: &Arc<PendingWave>) {
        let mut all = self.waves.lock().expect("the pending kept waves");
        let key = (store.to_owned(), *space);
        if let Some(list) = all.get_mut(&key) {
            list.retain(|w| !Arc::ptr_eq(w, wave));
            if list.is_empty() {
                all.remove(&key);
            }
        }
    }

    /// `space`'s queued waves, in the order they closed.
    fn of(&self, store: &Path, space: &[u8; 32]) -> Vec<Arc<PendingWave>> {
        let mut list = self.waves.lock().expect("the pending kept waves").get(&(store.to_owned(), *space)).cloned().unwrap_or_default();
        list.sort_by_key(|w| w.order);
        list
    }
}

/// `puts` (all `stages`) of `space` written to a new file of the space's directory, named by its tag alone: its
/// chain row, and so its place in the chain, is the commit's.
fn stage_space(store: &Path, space: &[u8; 32], puts: &[KeptPut], flush: rerail_blocks::block::Flush) -> StoreResult<StagedFile> {
    let _span = rerail_prof::code_rule_dsl::logic::profile::span(|| "kept facts: a gather's rows staged".into());
    let dir = space_dir(store, space);
    private_dir(&dir).map_err(StoreError::io("make folder", &dir))?;
    let tag = loop {
        let t = new_tag();
        if t != 0 {
            break t;
        }
    };
    let name = format!("{STAGED_PREFIX}{tag:016x}.blk");
    let path = dir.join(&name);
    let lock = dir.join(STAGING_LOCK);
    let held = staging_lock(&dir, true).map_err(StoreError::io("open", &lock))?;
    held.lock_shared().map_err(StoreError::io("lock", &lock))?;
    let reserve = puts.iter().map(|p| room_of(&p.what)).sum::<usize>() + (64 << 20);
    let mut w = KeptW::create(&path, tag, reserve).map_err(StoreError::io("create", &path))?;
    // The puts' scratch pages kept from one put to the next (`scratch::holding`), given back once after the last.
    rerail_blocks::scratch::holding(|| {
        puts.iter().try_for_each(|p| {
            let reads: Vec<(&str, u64)> = p.reads.iter().map(|(r, d)| (r.as_str(), *d)).collect();
            let meta = Meta { key: p.key(), digest: p.digest, reads: &reads, types: &p.types };
            put_rows(&mut w, meta, p, None, &path)
        })
    })?;
    place_small(&mut w, &path)?;
    w.finish(flush).map_err(StoreError::io("write", &path))?;
    sync_dir(&dir, flush).map_err(StoreError::io("sync", &dir))?;
    let bytes = super::segments::file_bytes(&path);
    Ok(StagedFile { space: *space, name, tag, bytes, _held: std::sync::Arc::new(held) })
}

/// Links `f` as the newest file of its space's chain, in the commit's transaction.
fn link_staged(t: &Connection, f: &StagedFile) -> StoreResult<()> {
    let seq = chain_rows(t, &f.space)?.last().map_or(1, |r| r.0 + 1);
    t.prepare_cached("INSERT INTO main.facts_chain(space, seq, name, tag, bytes) VALUES (?1, ?2, ?3, ?4, ?5)")?.execute(rusqlite::params![&f.space[..], seq, f.name, f.tag as i64, f.bytes as i64])?;
    Ok(())
}

/// A put's rows read where they lie, for the packer (decision 0353 step 8: nothing is read into columns or a
/// scratch first): a relation's live rows (neither its own dead nor the run's), down its chain for a continuation; or
/// the rows a picked put reads where they lie (`KeptPicked`).
enum PutRows<'a> {
    /// A relation's rows, `ids` of them where some are dead; `far`, the block its chain's far base lies in
    /// (`KeptRows::far`), which its rows below its own are read through.
    Rel { rel: &'a Relation, far: Option<&'a rerail_blocks::block::Block>, ids: Option<Vec<u32>>, n: usize },
    Picked(&'a dyn KeptPicked),
}

impl RowsIn for PutRows<'_> {
    fn n(&self) -> usize {
        match self {
            PutRows::Rel { n, .. } => *n,
            PutRows::Picked(r) => r.n(),
        }
    }
    fn arity(&self) -> usize {
        match self {
            PutRows::Rel { rel, .. } => rel.arity as usize,
            PutRows::Picked(r) => r.arity(),
        }
    }
    #[inline]
    fn get(&self, r: usize, c: usize) -> i64 {
        match self {
            PutRows::Rel { rel, far, ids, .. } => {
                let id = ids.as_ref().map_or(r as u32, |ids| ids[r]);
                // A continuation (decision 0384 steps 7 and 8) is kept with every row it reads, its base's first.
                if rel.continues() { rel.get_far(*far, id, c) } else { rel.rows.get(id, c) }
            }
            PutRows::Picked(rows) => rows.get(r, c),
        }
    }
    /// A relation's chunk read where it lies: rows from a position on, as a range of its column (`Rows::read_range`: a
    /// chunk at a time, a sealed chunk decoded in one pass); rows by id, through the column resolved once (`reader`).
    /// A continuation's rows, down its chain, row by row. A picked put's by its own read.
    #[inline]
    fn read(&self, c: usize, at: rerail_blocks::packed::At<'_>, out: &mut [i64]) {
        use rerail_blocks::packed::At;
        match self {
            PutRows::Rel { rel, ids, .. } if !rel.continues() => match (ids, at) {
                (None, At::From(r)) => rel.rows.read_range(c, r as u32, out),
                // Live rows by id (the dead ones skipped): each run of consecutive ids a range of the column.
                (Some(ids), At::From(r)) => {
                    let ids = &ids[r..r + out.len()];
                    let mut j = 0;
                    while j < ids.len() {
                        let mut e = j + 1;
                        while e < ids.len() && ids[e] == ids[j] + (e - j) as u32 {
                            e += 1;
                        }
                        rel.rows.read_range(c, ids[j], &mut out[j..e]);
                        j = e;
                    }
                }
                (ids, at) => {
                    let col = rel.rows.reader(c);
                    let id = |r: usize| ids.as_ref().map_or(r as u32, |ids| ids[r]);
                    match at {
                        At::From(r) => {
                            for (j, o) in out.iter_mut().enumerate() {
                                *o = col.get(id(r + j));
                            }
                        }
                        At::Rows(rows) => {
                            for (o, &r) in out.iter_mut().zip(rows) {
                                *o = col.get(id(r as usize));
                            }
                        }
                    }
                }
            },
            PutRows::Rel { rel, far, ids, .. } => {
                let one = |r: usize| {
                    let id = ids.as_ref().map_or(r as u32, |ids| ids[r]);
                    if rel.continues() { rel.get_far(*far, id, c) } else { rel.rows.get(id, c) }
                };
                match at {
                    At::From(r) => {
                        for (j, o) in out.iter_mut().enumerate() {
                            *o = one(r + j);
                        }
                    }
                    At::Rows(rows) => {
                        for (o, &r) in out.iter_mut().zip(rows) {
                            *o = one(r as usize);
                        }
                    }
                }
            }
            PutRows::Picked(rows) => rows.read(c, at, out),
        }
    }
    /// A relation's rows decoded once a column (`read`: a range of its sealed chunks decoded a pass, or by id), where
    /// each of the packer's passes read a value through its column's reader (`IntCol::get_coded`) again. A
    /// continuation's are read down its chain, row by row, where they lie.
    fn decodes_whole(&self) -> bool {
        match self {
            PutRows::Rel { rel, .. } => !rel.continues(),
            PutRows::Picked(rows) => rows.decodes_whole(),
        }
    }
    fn columns_into(&self, out: &mut [i64]) {
        match self {
            PutRows::Picked(rows) => rows.columns_into(out),
            PutRows::Rel { .. } => {
                let n = self.n();
                for c in 0..self.arity() {
                    self.read(c, rerail_blocks::packed::At::From(0), &mut out[c * n..(c + 1) * n]);
                }
            }
        }
    }
    /// A relation's rows a block at a time (`DECODE_BLOCK` rows, every column), each said written as it is: its
    /// chunks are read while in cache (`packed::decode_stated`).
    fn columns_into_telling(&self, out: &mut [i64], done: &mut dyn FnMut(&[i64], usize)) {
        match self {
            PutRows::Picked(rows) => {
                rows.columns_into(out);
                done(out, self.n());
            }
            PutRows::Rel { .. } => {
                let n = self.n();
                let mut i = 0;
                while i < n {
                    let e = (i + DECODE_BLOCK).min(n);
                    for c in 0..self.arity() {
                        self.read(c, rerail_blocks::packed::At::From(i), &mut out[c * n + i..c * n + e]);
                    }
                    done(out, e);
                    i = e;
                }
            }
        }
    }
}

/// The rows of a relation decoded a block at a time where a put reads them as they are written
/// (`columns_into_telling`): 16 chunks of every column, a range's decoder set up once for each.
const DECODE_BLOCK: usize = 16 * rerail_blocks::col::CHUNK;

/// `rows` with each atom column's ids mapped (a forked process's to the store's, `map`): each column's distinct ids
/// mapped once, a value then read through its column's table.
struct Mapped<'a> {
    rows: &'a dyn RowsIn,
    tables: Vec<Option<HashMap<i64, i64>>>,
}

impl RowsIn for Mapped<'_> {
    fn n(&self) -> usize {
        self.rows.n()
    }
    fn arity(&self) -> usize {
        self.rows.arity()
    }
    #[inline]
    fn get(&self, r: usize, c: usize) -> i64 {
        let v = self.rows.get(r, c);
        match &self.tables[c] {
            Some(t) => t[&v],
            None => v,
        }
    }
    #[inline]
    fn read(&self, c: usize, at: rerail_blocks::packed::At<'_>, out: &mut [i64]) {
        self.rows.read(c, at, out);
        if let Some(t) = &self.tables[c] {
            for v in out.iter_mut() {
                *v = t[v];
            }
        }
    }
    fn decodes_whole(&self) -> bool {
        self.rows.decodes_whole()
    }
    fn columns_into(&self, out: &mut [i64]) {
        self.rows.columns_into(out);
        let n = self.rows.n();
        for (c, t) in self.tables.iter().enumerate() {
            if let Some(t) = t {
                for v in &mut out[c * n..(c + 1) * n] {
                    *v = t[v];
                }
            }
        }
    }
}

impl<'a> Mapped<'a> {
    fn of(rows: &'a dyn RowsIn, types: &[u8], map: MapIds) -> StoreResult<Mapped<'a>> {
        let mut tables = Vec::with_capacity(rows.arity());
        for c in 0..rows.arity() {
            let path = match types.get(c) {
                Some(b's') => false,
                // A node path (decision 0722): its atom is its high 32 bits; its steps are as they are.
                Some(b'p') => true,
                _ => {
                    tables.push(None);
                    continue;
                }
            };
            let values: std::collections::BTreeSet<i64> = (0..rows.n()).map(|r| rows.get(r, c)).collect();
            let mut ids: Vec<i64> = if path { values.iter().map(|v| v >> 32).collect::<std::collections::BTreeSet<_>>().into_iter().collect() } else { values.iter().copied().collect() };
            let from = ids.clone();
            map(&mut ids)?;
            let atoms: HashMap<i64, i64> = from.into_iter().zip(ids).collect();
            tables.push(Some(if path { values.into_iter().map(|v| (v, atoms[&(v >> 32)] << 32 | (v & 0xffff_ffff))).collect() } else { atoms }));
        }
        Ok(Mapped { rows, tables })
    }
}

/// A put's rows (`PutRows`) and their levels.
fn rows_of<'a>(what: &'a KeptWhat) -> (PutRows<'a>, Option<std::borrow::Cow<'a, [u32]>>) {
    use std::borrow::Cow;
    match what {
        KeptWhat::Rows(r) => {
            let rel = r.relation();
            let far = r.far();
            let total = r.rows() as usize;
            // Its base: in its block, or, a far link's (`Relation::far`), in the block its chain reaches (`far`).
            // SAFETY: a far base's descriptor lies at its offset in that block, which its holder keeps while it lends it.
            let far_base = rel.far().zip(far).map(|((_, off), b)| unsafe { &*b.ptr::<Relation>(off).cast_const() });
            let view = if rel.continues() { View::new(rel.base().or(far_base), rel) } else { View::full(rel) };
            let dead = r.dead();
            let live = |id: usize| view.live(id as u32) && dead.get(id / 64).is_none_or(|w| w >> (id % 64) & 1 == 0);
            let levels = r.levels();
            let levels = (levels.len() == total && total > 0).then_some(levels);
            // A relation of its own (no base): a row is live where neither its dead bits nor the run's say otherwise,
            // read a word (64 rows) at a time.
            let words = total.div_ceil(64);
            let own = if rel.continues() { None } else { Some(rel.dead.as_slice()) };
            let dead_word = |w: usize| own.map_or(0, |o| o.get(w).copied().unwrap_or(0)) | dead.get(w).copied().unwrap_or(0);
            let all_live = match own {
                Some(_) => (0..words).all(|w| {
                    let x = dead_word(w);
                    // Bits past the last row are not rows.
                    let x = if w + 1 == words && !total.is_multiple_of(64) { x & ((1u64 << (total % 64)) - 1) } else { x };
                    x == 0
                }),
                None => (0..total).all(live),
            };
            if all_live {
                (PutRows::Rel { rel, far, ids: None, n: total }, levels.map(Cow::Borrowed))
            } else {
                let ids: Vec<u32> = (0..total).filter(|&id| live(id)).map(|id| id as u32).collect();
                let lv = levels.map(|l| Cow::Owned(ids.iter().map(|&id| l[id as usize]).collect()));
                (PutRows::Rel { rel, far, n: ids.len(), ids: Some(ids) }, lv)
            }
        }
        KeptWhat::Picked(rows) => {
            let n = rows.n();
            (PutRows::Picked(rows.as_ref()), rows.levels().filter(|l| l.len() == n && n > 0))
        }
        KeptWhat::Reads | KeptWhat::Gone => unreachable!("a put with rows"),
        KeptWhat::Documents { .. } => unreachable!("a documents' table is resolved first (`write_space`)"),
    }
}

/// Writes `p`'s rows (`KeptWhat::Rows` or `Picked`) into `w`, the packer reading them where they lie (`PutRows`): a
/// relation's live rows in its block, a picked put's in its source or block; atom columns (`types` `s`) mapped as they
/// are read through `map` (a forked process's ids to the store's, `Mapped`). Nothing is gathered into columns or the
/// writer's scratch first: that was a second copy of every kept row, at eight bytes a value (blocks are never copied,
/// decision 0353). An I/O error names `file`, the file `w` writes.
fn put_rows(w: &mut KeptW, meta: Meta, p: &KeptPut, map: Option<MapIds>, file: &Path) -> StoreResult<()> {
    // A relation's rows in the order their writers recorded (`laid_of`), else sorted on one column (decision 0678
    // step 8); picked rows in their own order (`KeptPicked::order`).
    // A relation of its own's live rows are a set (its dead bits cover the duplicates it dropped): none compared to
    // drop one (`Order::Set`). A continuation's, its base's with its own, are made distinct as they are packed.
    let given = match &p.what {
        KeptWhat::Picked(k) => k.order(),
        KeptWhat::Rows(r) if !r.relation().continues() => rerail_blocks::packed::Order::Set,
        _ => rerail_blocks::packed::Order::Column,
    };
    // The profile's record of the put (`rerail_prof::kept_writes`) from here: the rows found (`rows_of`) included.
    let recorded = rerail_prof::kept_writes::on();
    let clock = recorded && rerail_prof::kept_writes::thread_clock();
    // The put's work wherever it runs: its thread's and its parallel loops' jobs' (`rerail_prof::kept_writes::Account`).
    let account = clock.then(|| std::sync::Arc::new(rerail_prof::kept_writes::Account::default()));
    let span = account.clone().map(rerail_prof::kept_writes::open);
    let k0 = if recorded { rerail_prof::kept_writes::ticks() } else { 0 };
    let (rows, levels) = rows_of(&p.what);
    let spike = reuse_spike(&rows, map.is_some(), &p.what);
    // The packer keeps rows in the order their writers recorded, never finds one (AD-015).
    let laid = laid_of(&p.what, &rows);
    let mapped = map.map(|m| Mapped::of(&rows, &p.types, m)).transpose()?;
    let rows: &dyn RowsIn = match &mapped { Some(m) => m, None => &rows };
    // `RERAIL_KEPT_PUT_TRACE`: each put's relation, its values and the time its rows took to pack and write.
    let traced = rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var_os("RERAIL_KEPT_PUT_TRACE").is_some()).then(std::time::Instant::now);
    let (rows_in, arity) = (rows.n() as u64, rows.arity() as u32);
    let put = w.put_rows(meta, rows, levels.as_deref(), given, laid.as_ref()).map_err(StoreError::io("write", file))?;
    if let Some((path, kind, sealed, sealed_bytes, chunks, shape)) = spike {
        use std::io::Write;
        let [dec, r, d, pl, place] = put.ticks;
        let line = format!("{}\t{kind}\t{}\t{}\t{:?}\t{}\t{}\t{sealed}\t{chunks}\t{sealed_bytes}\t{}\t{dec}\t{r}\t{d}\t{pl}\t{place}{shape}\n", p.rel, put.rows, rows_in, given, u8::from(put.in_order), arity, put.bytes);
        let _ = std::fs::OpenOptions::new().create(true).append(true).open(path).and_then(|mut f| f.write_all(line.as_bytes()));
    }
    if recorded {
        let whole = rerail_prof::kept_writes::ticks() - k0;
        drop(span);
        let (counts, pool) = account.map_or(([0; 2], [0; 2]), |a| (a.counts(), a.jobs()));
        let [dec, r, d, pl, place] = put.ticks;
        rerail_prof::kept_writes::add(rerail_prof::kept_writes::Write {
            rel: p.rel.clone(),
            arity,
            rows_in,
            rows: put.rows as u64,
            bytes: put.bytes as u64,
            ticks: [dec, r, d, pl, place, whole],
            counts,
            pool,
            digest: p.digest,
        });
    }
    if let Some(t0) = traced {
        eprintln!("RERAIL_KEPT_PUT {} values {} arity {} us {}", p.rel, expected_bytes(&p.what) / 3, p.types.len(), t0.elapsed().as_micros());
    }
    Ok(())
}

/// `w`'s small puts (`kept::BATCH_ROWS`) packed together, as its finish would, and recorded in the profile as one
/// write of no rows (`rerail_prof::kept_writes`, "small puts packed together"): their puts recorded their rows, and
/// their plan and placing are this.
fn place_small(w: &mut KeptW, path: &Path) -> StoreResult<()> {
    let recorded = rerail_prof::kept_writes::on();
    let clock = recorded && rerail_prof::kept_writes::thread_clock();
    let account = clock.then(|| std::sync::Arc::new(rerail_prof::kept_writes::Account::default()));
    let span = account.clone().map(rerail_prof::kept_writes::open);
    let k0 = if recorded { rerail_prof::kept_writes::ticks() } else { 0 };
    let bytes = w.place_small().map_err(StoreError::io("write", path))?;
    if recorded && bytes > 0 {
        let whole = rerail_prof::kept_writes::ticks() - k0;
        drop(span);
        let (counts, pool) = account.map_or(([0; 2], [0; 2]), |a| (a.counts(), a.jobs()));
        rerail_prof::kept_writes::add(rerail_prof::kept_writes::Write { rel: "small puts packed together".into(), arity: 0, rows_in: 0, rows: 0, bytes: bytes as u64, ticks: [0, 0, 0, 0, whole, whole], counts, pool, digest: 0 });
    }
    Ok(())
}

thread_local! {
    /// SPIKE: `reuse_spike`'s narrow-width bytes of the put being recorded.
    static NARROW: std::cell::Cell<(usize, usize, usize, usize, usize)> = const { std::cell::Cell::new((0, 0, 0, 0, 0)) };
}

/// SPIKE (`RERAIL_KEPT_REUSE_SPIKE=file`, read once): a put's source as chunk re-use would see it: its kind (a
/// relation's rows whole, by live ids, down a chain, mapped, or picked), and for a relation's own rows its columns'
/// chunks sealed of all, and the sealed chunks' bytes (`rows::sealed_bytes`); and its live rows' recorded runs (AD-015):
/// their count, the orders among them, the first's value columns, the hashed runs, the longest run's rows; a whole relation's
/// columns' bytes at the narrowest byte width each 4,096-row block takes, as is and less its least. A line a put,
/// appended to the file.
fn reuse_spike(rows: &PutRows<'_>, mapped: bool, what: &KeptWhat) -> Option<(&'static std::path::Path, &'static str, usize, usize, usize, String)> {
    static FILE: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
    let path = FILE.get_or_init(|| std::env::var_os("RERAIL_KEPT_REUSE_SPIKE").map(std::path::PathBuf::from)).as_deref()?;
    let (kind, sealed, bytes, chunks) = match rows {
        PutRows::Picked(_) => ("picked", 0, 0, 0),
        PutRows::Rel { rel, .. } if rel.continues() => ("chain", 0, 0, 0),
        PutRows::Rel { rel, ids, .. } => {
            let r = &rel.rows;
            let nchunks = r.nchunks.load(std::sync::atomic::Ordering::Relaxed) as usize;
            let (mut sealed, mut bytes) = (0, 0);
            for c in 0..r.ncols as usize {
                for k in 0..nchunks {
                    if let Some(s) = r.col(c).sealed(k) {
                        sealed += 1;
                        bytes += std::mem::size_of_val(s) + s.bytes();
                    }
                }
            }
            // Bytes at the narrowest byte width a 4,096-row block of a column takes: its values as they are, and
            // less the block's least.
            // And the bytes its columns hold as they are (each at its width), and at 4 bytes for an 8-byte column
            // whose values all fit 32 bits (unsigned, or signed), with the count of such columns.
            let (mut plain, mut based, mut held, mut fit4, mut cols4) = (0usize, 0usize, 0usize, 0usize, 0usize);
            let n = r.len();
            let mut buf = vec![0i64; 4096];
            let width = |span: u64| if span < 1 << 8 { 1 } else if span < 1 << 16 { 2 } else if span < 1 << 32 { 4 } else { 8 };
            for c in 0..r.ncols as usize {
                let w = r.col(c).width as usize;
                let (mut cmin, mut cmax) = (i64::MAX, i64::MIN);
                let mut lo = 0u32;
                while lo < n {
                    let m = (n - lo).min(4096) as usize;
                    r.read_range(c, lo, &mut buf[..m]);
                    let (a, b) = buf[..m].iter().fold((i64::MAX, i64::MIN), |(a, b), &v| (a.min(v), b.max(v)));
                    let mag = buf[..m].iter().map(|v| v.unsigned_abs() << 1).max().unwrap_or(0);
                    plain += m * width(mag);
                    based += m * width(b.wrapping_sub(a) as u64);
                    (cmin, cmax) = (cmin.min(a), cmax.max(b));
                    lo += m as u32;
                }
                let fits = (cmin >= 0 && cmax <= i64::from(u32::MAX)) || (cmin >= i64::from(i32::MIN) && cmax <= i64::from(i32::MAX));
                held += n as usize * w;
                let narrow = w == 8 && n > 0 && fits;
                fit4 += n as usize * if narrow { 4 } else { w };
                cols4 += usize::from(narrow);
            }
            NARROW.with(|x| x.set((plain, based, held, fit4, cols4)));
            (if ids.is_some() { "rel_ids" } else { "rel_whole" }, sealed, bytes, nchunks * r.ncols as usize)
        }
    };
    // A relation's live rows' recorded runs: how many, how many orders among them, the first, hashed ones, the
    // longest run's rows.
    let shape = laid_of(what, rows).map_or_else(String::new, |l| {
        let orders: Vec<&rerail_blocks::order::Order> = l.runs().map(|(_, _, o)| o).collect();
        let mut distinct: Vec<&rerail_blocks::order::Order> = Vec::new();
        for o in &orders {
            if !distinct.contains(o) {
                distinct.push(o);
            }
        }
        let hashed = orders.iter().filter(|o| !o.by_values()).count();
        let longest = l.runs().map(|(a, b, _)| b - a).max().unwrap_or(0);
        let first = orders.first().map_or(String::new(), |o| o.value_cols().map(|c| c.to_string()).collect::<Vec<_>>().join(","));
        let (plain, based, held, fit4, cols4) = NARROW.with(std::cell::Cell::take);
        format!("\t{}\t{}\t{first}\t{hashed}\t{longest}\t{plain}\t{based}\t{held}\t{fit4}\t{cols4}", orders.len(), distinct.len())
    });
    Some((path, if mapped { "mapped" } else { kind }, sealed, bytes, chunks, shape))
}

/// How a relation's live rows (`rows_of`) lie as their writers recorded them (AD-015): the relation's runs, those of
/// its live rows alone where some are dead. `None` for picked rows (their order is `KeptPicked::order`).
fn laid_of(what: &KeptWhat, rows: &PutRows<'_>) -> Option<rerail_blocks::order::Laid> {
    match (what, rows) {
        (KeptWhat::Rows(r), PutRows::Rel { ids, .. }) => {
            let l = r.laid();
            Some(match ids {
                Some(ids) => l.picked(ids),
                None => l,
            })
        }
        _ => None,
    }
}

/// The most bytes a put's packed rows take (8 a value, the sort's duplicates included), and their descriptors.
fn room_of(what: &KeptWhat) -> usize {
    match what {
        KeptWhat::Rows(r) => {
            let rel = r.relation();
            (r.rows() as usize) * (rel.arity as usize * 8 + 8) + (rel.arity as usize + 2) * 256
        }
        KeptWhat::Picked(p) => p.n() * p.arity() * 8 + (p.arity() + 2) * 256,
        KeptWhat::Documents { rows, .. } => rows.len() * super::PLACED_WORDS * 8 + (super::PLACED_WORDS + 2) * 256,
        KeptWhat::Reads | KeptWhat::Gone => 0,
    }
}

/// The bytes a put's rows are expected to pack into: about 3 bytes a value (ep2's kept facts, 0456 step 4). Weighs
/// the new file against the chain's newest ones; never sizes anything.
fn expected_bytes(what: &KeptWhat) -> usize {
    match what {
        KeptWhat::Rows(r) => r.rows() as usize * r.relation().arity as usize * 3,
        KeptWhat::Picked(p) => p.n() * p.arity() * 3,
        KeptWhat::Documents { rows, .. } => rows.len() * super::PLACED_WORDS * 3,
        KeptWhat::Reads | KeptWhat::Gone => 0,
    }
}

/// Appends `space`'s next file in transaction `t`, with `puts` (each key once). Past `MAX_FILES` it is merged with
/// the chain's newest files, as few as bring the chain back within and each next one that weighs no more than twice
/// what joins it (0456 K4: sizes grow geometrically, so a value is moved a logarithmic number of times), or with the
/// whole chain when what it holds that newer entries replaced outweighs the rest. `map` maps a forked process's atom
/// ids to the store's.
pub fn write_space(store: &Path, t: &Connection, space: &[u8; 32], puts: Vec<KeptPut>, map: Option<MapIds>) -> StoreResult<Option<ChainRows>> {
    write_chain(store, t, space, puts, map, None)
}

/// Collection's roll-up of `space` in transaction `t` (decision 0401 F4): its next base, one file of the entries
/// `keep` keeps, when it keeps fewer than the space holds; with none kept, the space is dropped (its rows; its files
/// go once committed, `sweep_committed`). `None` when every entry stays.
pub fn rewrite_space(store: &Path, t: &Connection, space: &[u8; 32], keep: &dyn Fn(&FactKey<'_>) -> bool) -> StoreResult<Option<ChainRows>> {
    write_chain(store, t, space, Vec::new(), None, Some(keep))
}

/// The files of a space collection dropped, removed once its commit is: a process mapping one keeps reading it.
/// A run staging a file in it (`STAGING_LOCK`) keeps the directory and its staged files; the rest are swept.
pub fn drop_space_files(store: &Path, space: &[u8; 32]) {
    let dir = space_dir(store, space);
    let lock = staging_lock(&dir, false);
    if lock.as_ref().map_or_else(|e| e.kind() == std::io::ErrorKind::NotFound, |f| f.try_lock().is_ok()) {
        let _ = std::fs::remove_dir_all(&dir);
    } else {
        sweep(&dir, &ChainRows::default());
    }
}

/// The files of `space` its committed `rows` do not name, removed (`sweep`): those a collection's roll-up replaced.
pub fn sweep_space(store: &Path, space: &[u8; 32], rows: &ChainRows) {
    sweep(&space_dir(store, space), rows);
}

/// The files of `space` its chain does not name, removed, in `t`, a transaction holding the store's write lock: the
/// chain as it is now, its rows read in `t`, and none committed while it sweeps. After a collection's commit, its own
/// rows are not the chain's for long: a sweep by them, outside a transaction, removed the file another context's
/// commit had just named, and every reader then found a chain naming a file not there ("corrupt content store").
/// A file a writer makes is made inside its own write transaction, and a staged one holds `STAGING_LOCK`, so neither is
/// unnamed and unguarded here. The space's directory goes where its chain is empty (`drop_space_files`).
pub fn sweep_committed(store: &Path, t: &Connection, space: &[u8; 32]) -> StoreResult<ChainRows> {
    let rows = chain_rows(t, space)?;
    if rows.is_empty() {
        drop_space_files(store, space);
    } else {
        sweep_space(store, space, &rows);
    }
    Ok(rows)
}

/// `write_space`, or with `keep`, `rewrite_space`.
fn write_chain(store: &Path, t: &Connection, space: &[u8; 32], puts: Vec<KeptPut>, map: Option<MapIds>, keep: Option<&dyn Fn(&FactKey<'_>) -> bool>) -> StoreResult<Option<ChainRows>> {
    if puts.is_empty() && keep.is_none() {
        return Ok(None);
    }
    // A documents' table's places, found in this transaction: its rows as kept.
    let mut puts = puts
        .into_iter()
        .map(|mut p| {
            if let KeptWhat::Documents { rows, tape } = &p.what {
                let rows = super::document_places::resolve(t, rows, *tape)?;
                p.what = KeptWhat::Picked(Box::new(rows));
            }
            Ok(p)
        })
        .collect::<StoreResult<Vec<_>>>()?;
    let dir = space_dir(store, space);
    private_dir(&dir).map_err(StoreError::io("make folder", &dir))?;
    let opened = rerail_prof::code_rule_dsl::logic::profile::span(|| "kept facts: the space's files opened".into());
    let rows = chain_rows(t, space)?;
    // By the committed chain only: a later write of the space in the same transaction reads the rows an earlier one
    // left, uncommitted, and the next transaction's first write sweeps what they replaced.
    if super::connection::first_write_of_space(store, space) {
        sweep(&dir, &rows);
    }
    let old = KeptSpace::open(store, space, &rows)?;
    drop(opened);
    let chain = old.view();
    if rows.is_empty() && keep.is_some() {
        return Ok(None);
    }
    // A reader record only grows: a put of one is what the space keeps and what it adds (decision 0401 step 8).
    for p in puts.iter_mut().filter(|p| p.rel == READERS) {
        let Some(was) = chain.get(&p.key()) else { continue };
        let all: BTreeSet<[u8; 32]> = record_idents(&was).chain(put_idents(p)).collect();
        *p = readers_put(p.ident, &all);
    }
    // Collection's: the whole chain rewritten without what `keep` drops, when it drops any.
    if let Some(keep) = keep {
        let newest = chain.newest();
        if newest.iter().all(|(k, _)| keep(k)) {
            return Ok(None);
        }
        if !newest.iter().any(|(k, n)| keep(k) && matches!(n, Newest::Kept(_))) {
            t.prepare_cached("DELETE FROM main.facts_chain WHERE space = ?1")?.execute([&space[..]])?;
            return Ok(Some(Vec::new()));
        }
    }
    // A held partition is put whole (`HOLDER`): what else it kept goes.
    let held: BTreeSet<i64> = puts.iter().filter(|p| p.rel == HOLDER && !matches!(p.what, KeptWhat::Gone)).map(|p| p.part).collect();
    if !held.is_empty() {
        let named: HashSet<(&str, [u8; 32], i64)> = puts.iter().map(|p| (p.rel.as_str(), p.ident, p.part)).collect();
        let gone: Vec<KeptPut> = chain
            .all()
            .filter(|e| held.contains(&e.key.part) && e.key.rel != READERS && !named.contains(&(e.key.rel, *e.key.ident, e.key.part)))
            .map(|e| KeptPut { rel: e.key.rel.to_owned(), ident: *e.key.ident, part: e.key.part, digest: 0, reads: Vec::new(), types: e.types.to_vec(), what: KeptWhat::Gone })
            .collect();
        puts.extend(gone);
    }
    let put_keys: HashSet<FactKey<'_>> = puts.iter().map(KeptPut::key).collect();
    // The files merged into this one: none while the chain with it keeps within `MAX_FILES`, its rows staying where
    // they were written. Past that the newest ones, as few as bring it back within, and each next one that weighs no
    // more than twice the bytes joining it.
    let mut from = old.files.len();
    let need = (old.files.len() + 1).saturating_sub(MAX_FILES);
    if need > 0 {
        let mut joining: usize = puts.iter().map(|p| expected_bytes(&p.what)).sum();
        while from > 0 && (old.files.len() - from < need || old.files[from - 1].bytes() <= 2 * joining) {
            joining += old.files[from - 1].bytes();
            from -= 1;
        }
    }
    // Or every file, when what the chain would hold that newer entries replaced outweighs what it reads.
    let replaced: usize = puts.iter().filter(|p| !matches!(p.what, KeptWhat::Reads)).filter_map(|p| chain.get(&p.key())).map(|k| k.bytes()).sum();
    let dropped = chain.superseded_bytes() + replaced;
    if (dropped > ROLL_FLOOR && 2 * dropped > chain.bytes()) || keep.is_some() {
        from = 0;
    }
    let (older, merged) = (KeptChain { files: &old.files[..from] }, KeptChain { files: &old.files[from..] });
    let carried: Vec<(FactKey<'_>, Newest<'_>)> = merged.newest().into_iter().filter(|(k, _)| !put_keys.contains(k) && keep.is_none_or(|keep| keep(k))).collect();
    let carried_bytes: usize = carried.iter().map(|(_, n)| if let Newest::Kept(k) = n { k.bytes() + 64 } else { 0 }).sum();
    let reads_rows: usize = puts.iter().filter(|p| matches!(p.what, KeptWhat::Reads)).filter_map(|p| chain.get(&p.key())).map(|k| k.bytes()).sum();
    let reserve = carried_bytes + reads_rows + puts.iter().map(|p| room_of(&p.what)).sum::<usize>() + (64 << 20);
    let tag = loop {
        let t = new_tag();
        if t != 0 {
            break t;
        }
    };
    let seq = rows.last().map_or(1, |r| r.0 + 1);
    let name = format!("c{seq}-{tag:016x}.blk");
    let making = dir.join(format!("{name}.new"));
    let mut w = KeptW::create(&making, tag, reserve).map_err(StoreError::io("create", &making))?;
    let carrying = rerail_prof::code_rule_dsl::logic::profile::span(|| "kept facts: the merged files' entries carried".into());
    // What the merged files held: rows copied whole; a gone or reads-only entry kept while an older file holds the key.
    for (key, n) in &carried {
        match n {
            Newest::Kept(k) => w.copy(k, None).map_err(StoreError::io("write", &making))?,
            Newest::Gone => {
                if older.get(key).is_some() {
                    w.gone(*key);
                }
            }
            Newest::Same(same) => {
                if older.get(key).is_some() {
                    let reads: Vec<(&str, u64)> = same.reads().collect();
                    w.same(Meta { key: *key, digest: same.digest, reads: &reads, types: same.types });
                }
            }
        }
    }
    drop(carrying);
    let putting = rerail_prof::code_rule_dsl::logic::profile::span(|| "kept facts: the puts written".into());
    // The puts' scratch pages kept from one put to the next (`scratch::holding`), given back once after the last.
    rerail_blocks::scratch::holding(|| -> StoreResult<()> {
    for p in &puts {
        let reads: Vec<(&str, u64)> = p.reads.iter().map(|(r, d)| (r.as_str(), *d)).collect();
        let meta = Meta { key: p.key(), digest: p.digest, reads: &reads, types: &p.types };
        match &p.what {
            KeptWhat::Rows(_) | KeptWhat::Picked(_) => {
                put_rows(&mut w, meta, p, map, &making)?;
            }
            KeptWhat::Documents { .. } => unreachable!("a documents' table is resolved first (above)"),
            KeptWhat::Reads => {
                if let Some(k) = chain.get(&p.key()) {
                    // Its rows' digest and types are the entry's: a retag changes the reads alone (its put has
                    // none; a digest of 0 left every retagged relation unbound, ep2's k1 deriving 877 strata again).
                    let meta = Meta { types: k.types, digest: k.digest, ..meta };
                    // Rows in a merged file are copied with the new reads; rows in an older one stay there.
                    if merged.files.iter().any(|f| f.holds(k.rows)) { w.copy(&k, Some(meta)).map_err(StoreError::io("write", &making))? } else { w.same(meta) }
                }
            }
            KeptWhat::Gone => {
                if older.get(&p.key()).is_some() {
                    w.gone(p.key());
                }
            }
        }
    }
    Ok(())
    })?;
    place_small(&mut w, &making)?;
    drop(putting);
    let finishing = rerail_prof::code_rule_dsl::logic::profile::span(|| "kept facts: the block finished and synced".into());
    // Written back as the store's flush mode says (decision 0481): by default the OS writes it at its own pace.
    let flush = crate::content_store::flush_of(t);
    w.finish(flush).map_err(StoreError::io("write", &making))?;
    let dest = dir.join(&name);
    clear_readonly(&dest);
    rerail_store_base::content_store::private_files::retry_held_file_io(|| std::fs::rename(&making, &dest)).map_err(|e| StoreError::naming(&making, &dest, e))?;
    sync_dir(&dir, flush).map_err(StoreError::io("sync", &dir))?;
    drop(finishing);
    if from < rows.len() {
        t.prepare_cached("DELETE FROM main.facts_chain WHERE space = ?1 AND seq >= ?2")?.execute(rusqlite::params![&space[..], rows[from].0])?;
    }
    let bytes = super::segments::file_bytes(&dir.join(&name)) as i64;
    t.prepare_cached("INSERT INTO main.facts_chain(space, seq, name, tag, bytes) VALUES (?1, ?2, ?3, ?4, ?5)")?.execute(rusqlite::params![&space[..], seq, name, tag as i64, bytes])?;
    let mut now: ChainRows = rows[..from].to_vec();
    now.push((seq, name, tag));
    Ok(Some(now))
}

/// Spaces' next files, queued for the store's writer (`ContentStore::queue_kept`): each space's puts of a wave
/// together, appended as one file in the wave's transaction.
pub(super) struct KeptWrite {
    spaces: Vec<([u8; 32], Vec<KeptPut>)>,
    /// The files its gather's rows were staged in (`KeptStage`), linked before its own puts are written.
    staged: Option<StagedSlot>,
    /// Its stage job, where no core has taken it yet: run here, so the commit never waits for a core.
    stage: Option<StageTask>,
    /// Its spaces' waves as readers see them until it commits (`PendingWave`).
    pending: Vec<([u8; 32], Arc<PendingWave>)>,
}

impl KeptWrite {
    pub(super) fn run(&mut self, store: &super::ContentStore) -> StoreResult<()> {
        let outcome = self.commit(store);
        // Committed (the process holds its chains' rows) or failed: its readers read the store's chain from here.
        // Let go once its spaces are queued no more (`when_written`): a reader that finds one queued finds its wave.
        for (space, wave) in std::mem::take(&mut self.pending) {
            let path = store.database_path.clone();
            store.when_written(&space_key(&space), Box::new(move || pending_kept().remove(&path, &space, &wave)));
        }
        outcome
    }

    fn commit(&mut self, store: &super::ContentStore) -> StoreResult<()> {
        let spaces = std::mem::take(&mut self.spaces);
        let staged: Vec<StagedFile> = match self.staged.as_ref() {
            None => Vec::new(),
            Some(slot) => {
                // Its stage job, on the cores, made its files as its gather closed: run here where no core has taken
                // it, waited for where one runs it.
                if let Some(task) = self.stage.take() {
                    run_stage(&task);
                }
                let (made, ready) = &**slot;
                let mut made = made.lock().expect("the staged slot");
                while made.is_none() {
                    made = ready.wait(made).expect("the staged slot");
                }
                match made.clone().expect("made") {
                    Ok(files) => files,
                    Err(e) => return Err(StoreError::Invalid(format!("kept facts staged: {e}"))),
                }
            }
        };
        let path = store.database_path.clone();
        let written = store.immediate_transaction_once(|t| {
            // Forked (decision 0170): the puts' atom columns are mapped to the store's ids in this transaction.
            let map = |v: &mut [i64]| store.atoms.to_store(t, super::ProcessIds::of_process(v)).map(drop);
            for f in &staged {
                link_staged(t, f)?;
            }
            let mut written = Vec::new();
            // The files each write unnames (a merge's), removed once the transaction commits (`remove_replaced`).
            let mut replaced: Vec<([u8; 32], Vec<String>)> = Vec::new();
            for (space, puts) in spaces {
                let before = chain_rows(t, &space)?;
                if let Some(row) = write_space(&path, t, &space, puts, store.atoms.forked().then_some(&map as &dyn Fn(&mut [i64]) -> StoreResult<()>))? {
                    let gone: Vec<String> = before.iter().filter(|(_, n, _)| !row.iter().any(|(_, m, _)| m == n)).map(|(_, n, _)| n.clone()).collect();
                    if !gone.is_empty() {
                        replaced.push((space, gone));
                    }
                    written.push((space, row));
                }
            }
            for f in &staged {
                if !written.iter().any(|(s, _)| *s == f.space) {
                    written.push((f.space, chain_rows(t, &f.space)?));
                }
            }
            Ok((written, replaced))
        })?;
        let (written, replaced) = written;
        // Once the store has committed them: in the writer's batch, the batch (`after_commit`).
        let at = path.clone();
        super::connection::after_commit(Box::new(move || remove_replaced(&at, &replaced)));
        // Committed: the rows this process holds are the new ones (where it holds the store's rows at all).
        super::held::snapshot_kept(&path, |kept| {
            if let Some(rows) = kept {
                rows.extend(written);
            }
        });
        Ok(())
    }
}

/// The files of each space a committed write no longer names (a merge replaced them), removed: their rows went in
/// its transaction, and with them their bytes from the store's total (`store_bytes`), so the disk holds what the total
/// says. A file's name is its maker's alone (its tag), never named again, and a process mapping one keeps reading it.
/// Left to the next sweep (a process's first write of the space, a collection), a long run kept every file its merges
/// replaced: 405 files beside 385 named over 10 files of the Python pack. Where one cannot be removed (mapped, on
/// Windows), that sweep removes it.
fn remove_replaced(store: &Path, replaced: &[([u8; 32], Vec<String>)]) {
    for (space, names) in replaced {
        let dir = space_dir(store, space);
        for name in names {
            let path = dir.join(name);
            clear_readonly(&path);
            let _ = std::fs::remove_file(path);
        }
    }
}

/// A run's wave's kept puts, by space (`ContentStore::gather`): one file a space a wave, where a file a put made
/// each write weigh the chain again, and sync its file and directory (a cold data-layer run over 50
/// files: 2,442 blocks, 15.7 s of the writer's CPU and most of the run's wall, its queue full at 300 files).
/// A space's puts gathered, and each one's place among them by its key (relation, digest, part).
type Gathered = (Vec<KeptPut>, std::collections::HashMap<(String, [u8; 32], i64), usize>);

#[derive(Default)]
struct KeptGather {
    spaces: std::collections::BTreeMap<[u8; 32], Gathered>,
    bytes: usize,
    /// The bytes its puts' rows are expected to pack into (`expected_bytes`), lent relations' among them: its
    /// `weight`, so a run's gather closes, and its rows are staged and packed, while the run goes on (decision 0741:
    /// a lent relation holds 64 bytes, and the cross part's gather closed only at the run's end, its 1.5 s of
    /// packing on the writer after every stratum had run).
    packing: usize,
    /// The process is forked (decision 0170): its atom columns are mapped at the commit, not staged (`stages`).
    forked: bool,
    /// The store its files are staged beside, and how they are flushed (`KeptStage`).
    path: PathBuf,
    flush: Option<rerail_blocks::block::Flush>,
    /// Each space's pending wave, registered as its keys are queued (`reserve`): registered as it closed, after, a
    /// read between the two found the space's write queued and no wave to read, and waited for the writer's commit
    /// (`settle`, a strict run's violation; before the write-back's fix, now and then a wait no seal ended).
    reserved: std::collections::HashMap<[u8; 32], Arc<PendingWave>>,
}

/// The bytes a put holds until written: a flat put's rows, and a little for the rest (a relation is lent, not held).
fn held_bytes(p: &KeptPut) -> usize {
    64 + match &p.what {
        KeptWhat::Picked(k) => k.held(),
        KeptWhat::Documents { rows, .. } => rows.held(),
        _ => 0,
    }
}

impl KeptGather {
    /// `puts` of `space` folded as one wave's are (`add`): each key once.
    fn folded(space: [u8; 32], puts: Vec<KeptPut>) -> Vec<KeptPut> {
        let mut g = KeptGather::default();
        g.add(space, puts);
        g.spaces.remove(&space).map(|(list, _)| list).unwrap_or_default()
    }

    /// `space`'s puts, each key once: a later put replaces an earlier one of its key, but a retag (`Reads`) keeps the
    /// rows an earlier put of this wave gave it, and their digest, with its reads. A retag has no digest of its own
    /// (its rows are the entry's): taken over, it gave a relation handed off with its rows (its digest known then) and
    /// retagged at the run's end digest 0, and every reader of it ran again in the next run. A program's reader record
    /// joins its earlier one, as the space's record only grows (decision 0401 step 8): each names what its own puts
    /// did, and replaced, the wave's last record was the program's, so the next run asked the others' entries again,
    /// and wrote its record (a warm run's write). A held partition is put whole (`HOLDER`): its earlier puts of this
    /// wave go with it, its reader records kept.
    ///
    /// The puts it replaces are returned, for the caller to drop: a put's blocks are let go as it drops (a `munmap`), and
    /// the store's writer holds its state's lock over the add (`ContentStore::gather`), which every input's job of a
    /// run takes at its end (the 50-file data layer's most waited-on lock once others were cut).
    fn add(&mut self, space: [u8; 32], puts: Vec<KeptPut>) -> Vec<KeptPut> {
        let mut gone = Vec::new();
        let (list, at) = self.spaces.entry(space).or_default();
        let held: BTreeSet<i64> = puts.iter().filter(|p| p.rel == HOLDER && !matches!(p.what, KeptWhat::Gone)).map(|p| p.part).collect();
        if !held.is_empty() && list.iter().any(|p| held.contains(&p.part) && p.rel != READERS) {
            let (kept, dropped): (Vec<KeptPut>, Vec<KeptPut>) = std::mem::take(list).into_iter().partition(|p| !held.contains(&p.part) || p.rel == READERS);
            self.bytes -= dropped.iter().map(held_bytes).sum::<usize>();
            self.packing -= dropped.iter().map(|p| expected_bytes(&p.what)).sum::<usize>();
            gone.extend(dropped);
            *list = kept;
            *at = list.iter().enumerate().map(|(i, p)| ((p.rel.clone(), p.ident, p.part), i)).collect();
        }
        for mut p in puts {
            self.bytes += held_bytes(&p);
            self.packing += expected_bytes(&p.what);
            let key = (p.rel.clone(), p.ident, p.part);
            match at.get(&key) {
                Some(&i) => {
                    let was = &mut list[i];
                    if p.rel == READERS {
                        // A reader record only grows (decision 0401 step 8): two of a wave are one, naming both's.
                        let all: BTreeSet<[u8; 32]> = put_idents(was).into_iter().chain(put_idents(&p)).collect();
                        gone.push(std::mem::replace(was, readers_put(p.ident, &all)));
                        gone.push(p);
                    } else if matches!(p.what, KeptWhat::Reads) && !matches!(was.what, KeptWhat::Reads | KeptWhat::Gone) {
                        was.reads = std::mem::take(&mut p.reads);
                        gone.push(p);
                    } else {
                        // A put replaced: its rows are no longer packed.
                        self.packing -= expected_bytes(&was.what);
                        gone.push(std::mem::replace(was, p));
                    }
                }
                None => {
                    at.insert(key, list.len());
                    list.push(p);
                }
            }
        }
        gone
    }
}

/// The key a space's queued kept writes hold (`ContentStore::kept_row` settles it).
fn space_key(space: &[u8; 32]) -> super::write_back::Key {
    super::write_back::Key::of(&[b"kept facts", space])
}

impl super::write_back::Gather for KeptGather {
    fn keys(&self) -> Vec<(super::write_back::Key, Option<super::write_back::Held>)> {
        self.spaces.keys().map(|s| (space_key(s), None)).collect()
    }
    fn held(&self, _: &super::write_back::Key) -> Option<super::write_back::Held> {
        None
    }
    fn holds(&self, key: &super::write_back::Key) -> bool {
        self.spaces.keys().any(|s| space_key(s) == *key)
    }
    fn bytes(&self) -> usize {
        self.bytes
    }
    fn weight(&self) -> usize {
        self.bytes + self.packing
    }
    fn reserve(&mut self) {
        let registry = pending_kept();
        for (space, (puts, _)) in &self.spaces {
            if !puts.is_empty() && !self.reserved.contains_key(space) {
                self.reserved.insert(*space, registry.register(&self.path, *space));
            }
        }
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn close(self: Box<Self>) -> Option<super::write_back::Closed> {
        let forked = self.forked;
        let (path, flush) = (self.path.clone(), self.flush.unwrap_or(rerail_blocks::block::Flush::Os));
        let mut reserved = self.reserved;
        let spaces: Vec<([u8; 32], Vec<KeptPut>)> = self.spaces.into_iter().map(|(s, (puts, _))| (s, puts)).filter(|(_, p)| !p.is_empty()).collect();
        if spaces.is_empty() {
            return None;
        }
        let keys = spaces.iter().map(|(s, _)| (space_key(s), None)).collect();
        // Its rows staged now (`KeptStage`, on the cores); the rest, and the links, at its wave's commit. Each space's
        // wave readable by its readers once staged (`PendingWave`), in the order the waves close.
        let registry = pending_kept();
        let (mut staged, mut rest, mut waves) = (Vec::new(), Vec::new(), Vec::new());
        for (space, puts) in spaces {
            let (now, later): (Vec<KeptPut>, Vec<KeptPut>) = puts.into_iter().partition(|p| stages(p, forked));
            let hidden = later.iter().filter(|p| p.rel != READERS).map(|p| (p.rel.clone(), p.ident, p.part)).collect();
            let unreadable = later.iter().any(|p| p.rel == HOLDER && !matches!(p.what, KeptWhat::Gone));
            let wave = reserved.remove(&space).unwrap_or_else(|| registry.register(&path, space));
            waves.push(PendingOf { space, wave, hidden, unreadable });
            if !now.is_empty() {
                staged.push((space, now));
            }
            if !later.is_empty() {
                rest.push((space, later));
            }
        }
        let slot = StagedSlot::default();
        let pending = waves.iter().map(|p| (p.space, Arc::clone(&p.wave))).collect();
        let pending_waves: Vec<Arc<PendingWave>> = waves.iter().map(|p| Arc::clone(&p.wave)).collect();
        let stage: StageTask = Arc::new(std::sync::Mutex::new(Some(KeptStage { spaces: staged, waves, slot: StagedSlot::clone(&slot), path, flush })));
        // The waves hold their stage job until it runs: a reader's own (the cycle ends as the job is taken).
        for w in &pending_waves {
            let _ = w.stage.set(Arc::clone(&stage));
        }
        let on_cores = Arc::clone(&stage);
        rerail_prof::code_rule_dsl::logic::profile::cores_spawn(move || run_stage(&on_cores));
        Some(super::write_back::Closed {
            what: "kept facts",
            bytes: self.bytes,
            keys,
            syms: super::write_back::Syms::Mapped,
            job: super::write_back::Work(super::write_back::Kind::Kept(Box::new(KeptWrite { spaces: rest, staged: Some(slot), stage: Some(stage), pending }))),
            now: None,
        })
    }
}

impl super::ContentStore {
    /// Writes `space`'s next kept file with `puts`, behind the run (the store's writer, in its wave's transaction):
    /// gathered with the wave's other puts, one file a space. It holds the puts' relations until they are packed.
    pub fn queue_kept(&self, space: [u8; 32], puts: Vec<KeptPut>) {
        if puts.is_empty() {
            return;
        }
        // The run's program reads what it puts: its reader record goes in the same file (decision 0401 step 8), so no
        // collection sees the entries without it. Partitions governed by a `HOLDER` entry are collected atomically by
        // their holder (not per-ident via `READERS`), so their shared per-relation idents are excluded from `READERS`.
        let mut puts = puts;
        let held_parts: HashSet<i64> = puts.iter().filter(|p| p.rel == HOLDER).map(|p| p.part).collect();
        if puts.iter().any(|p| p.rel != READERS && !held_parts.contains(&p.part))
            && let Some(record) = rerail_prof::code_rule_dsl::logic::profile::with_bound::<KeptReader, _>(|r| {
                r.0.as_ref().and_then(|log| {
                    log.put(
                        &space,
                        puts.iter()
                            .filter(|p| p.rel != READERS && !held_parts.contains(&p.part) && !matches!(p.what, KeptWhat::Gone))
                            .map(|p| p.ident),
                    )
                })
            })
        {
            puts.push(record);
        }
        let mut puts = Some(puts);
        let forked = self.atoms.forked();
        // The puts the gather's replace are dropped here, once the writer's state is let go (`KeptGather::add`).
        let mut gone = Vec::new();
        let make = || KeptGather {
            forked,
            path: self.database_path.clone(),
            // The store's flush mode as it configures its connections (`store_flush`): no SQL inside the waves.
            flush: Some(super::connection::store_flush().unwrap_or(rerail_blocks::block::Flush::Os)),
            ..Default::default()
        };
        if self.gather("kept facts", make, |g| gone = g.add(space, puts.take().expect("the puts"))) {
            drop(gone);
            return;
        }
        // Outside a run's waves (or with no writer): its own job, its puts folded as a wave's are (a later put of a key
        // replaces an earlier one, `KeptGather::add`), as the writer refuses a key put twice.
        let puts = KeptGather::folded(space, puts.take().expect("the puts"));
        let held: usize = puts.iter().map(held_bytes).sum();
        let write = KeptWrite { spaces: vec![(space, puts)], staged: None, stage: None, pending: Vec::new() };
        self.write_back_syms(super::write_back::Syms::Mapped, "kept facts", held, vec![(space_key(&space), None)], super::write_back::Work(super::write_back::Kind::Kept(Box::new(write))));
    }

    /// [`Self::queue_kept`] as a job of its own called `what`: a write a warm run may make
    /// (`profile::WARM_WRITES_ALLOWED`, the journal's aged cursor) is so named, not gathered with the run's others.
    pub fn queue_kept_as(&self, space: [u8; 32], puts: Vec<KeptPut>, what: &'static str) {
        if what == "kept facts" {
            return self.queue_kept(space, puts);
        }
        if puts.is_empty() {
            return;
        }
        let puts = KeptGather::folded(space, puts);
        let held: usize = puts.iter().map(held_bytes).sum();
        let write = KeptWrite { spaces: vec![(space, puts)], staged: None, stage: None, pending: Vec::new() };
        self.write_back_syms(super::write_back::Syms::Mapped, what, held, vec![(space_key(&space), None)], super::write_back::Work(super::write_back::Kind::Kept(Box::new(write))));
    }

    /// Waits until every kept write this process queued for `space` is written, reading nothing: so it may be asked
    /// as a thread ends, its connection gone.
    pub fn settle_kept(&self, space: &[u8; 32]) {
        self.settle(&space_key(space));
    }

    /// The rows of `space`'s chain once every kept write this process queued for it is written (`settle`): what a
    /// run reads before its first wave (decision 0104), its own earlier runs' writes included. `None` when it keeps
    /// none.
    pub fn kept_row(&self, space: &[u8; 32]) -> StoreResult<Option<ChainRows>> {
        if let Some(rows) = self.pending_row(space)? {
            return Ok(rows);
        }
        self.settle(&space_key(space));
        self.committed_row(space)
    }

    /// `space`'s chain with the waves this process queued for it and has not committed, read ahead of their commits
    /// (`PendingWave`): the committed chain's rows, then each wave's files, in the order the waves closed. A gather
    /// still gathering the space is closed first (into its run's wave, not sealed). `None` where a queued write is not
    /// readable so: a job not of a gather (`queue_kept_as`, a write outside a run's waves), or a wave whose commit
    /// does what its files do not show; the caller then waits for the commits (`settle`).
    fn pending_row(&self, space: &[u8; 32]) -> StoreResult<Option<Option<ChainRows>>> {
        let jobs = self.queued_for_read(&space_key(space));
        if jobs == 0 {
            return Ok(None);
        }
        let waves = pending_kept().of(&self.database_path, space);
        if waves.len() < jobs {
            return Ok(None);
        }
        let mut files = Vec::new();
        for w in &waves {
            // Made by its stage job: run here where no one has taken it, else waited for as whoever took it runs it.
            if let Some(task) = w.stage.get() {
                run_stage(task);
            }
            match rerail_accel::exec::help_until_as("a queued kept wave's files", || w.files()) {
                Some(made) => files.extend(made),
                None => return Ok(None),
            }
        }
        // The committed chain read after the waves: a wave committed meanwhile is in it, its staged file named once.
        let mut rows = self.committed_row(space)?.unwrap_or_default();
        let mut seq = rows.last().map_or(0, |r| r.0);
        for (name, tag) in files {
            if rows.iter().any(|r| r.1 == name) {
                continue;
            }
            seq += 1;
            rows.push((seq, name, tag));
        }
        Ok(Some((!rows.is_empty()).then_some(rows)))
    }

    /// `space`'s chain's rows as the store's last commit has them, this process's commits included.
    fn committed_row(&self, space: &[u8; 32]) -> StoreResult<Option<ChainRows>> {
        // Once the snapshot holds the store's rows (read before the first wave, kept current by this process's
        // writer), a space it holds none of keeps none: answered with no SQL inside the waves (decision 0104).
        if let Some(Some(held)) = super::held::snapshot_kept(&self.database_path, |kept| kept.as_ref().map(|rows| rows.get(space).cloned())) {
            return Ok(held.filter(|r| !r.is_empty()));
        }
        let connection = self.connection.lock().expect("content store mutex poisoned");
        Ok(Some(chain_rows(&connection, space)?).filter(|r| !r.is_empty()))
    }

    /// Every space's row, read once a process before a run's first wave (decision 0104): from then on `kept_row`
    /// answers from memory, and this process's writer keeps it current. Returns the spaces read now (none when an
    /// earlier run of the process read them).
    pub fn preload_kept(&self) -> StoreResult<usize> {
        // Held under the snapshot's lock while read: this process's writer, committing meanwhile, replaces its row
        // after this read, not before it.
        super::held::snapshot_kept(&self.database_path, |kept| self.read_kept_rows(kept)).unwrap_or(Ok(0))
    }

    fn read_kept_rows(&self, kept: &mut Option<HashMap<[u8; 32], ChainRows>>) -> StoreResult<usize> {
        if kept.is_some() {
            return Ok(0);
        }
        let mut rows: HashMap<[u8; 32], ChainRows> = HashMap::new();
        {
            let connection = self.connection.lock().expect("content store mutex poisoned");
            let mut st = connection.prepare("SELECT space, seq, name, tag FROM main.facts_chain ORDER BY space, seq")?;
            let read = st.query_map([], |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)? as u64)))?;
            for r in read {
                let (space, seq, name, tag) = r?;
                if let Ok(space) = <[u8; 32]>::try_from(space.as_slice()) {
                    rows.entry(space).or_default().push((seq, name, tag));
                }
            }
        }
        let n = rows.len();
        *kept = Some(rows);
        Ok(n)
    }

    /// Collection's roll-up of the kept spaces (decision 0401 F4): each space whose reader records name a dead
    /// program (a plan the keep decision marked dead, `corpus_plans.live = 0`) written again as one base without the
    /// entries only dead programs' records name, nor those records; a space left with none is dropped. An entry no
    /// record names (an older build's, a session's) stays; so does one a live program's record names, and one of a
    /// program the store has not decided on. Each partition whose holder (`HOLDER`) the store no longer keeps, or whose
    /// plan is dead, goes too, with its holder. Run under the collection's lease, before the dead plans' rows go. The
    /// spaces rewritten or dropped.
    pub fn collect_kept_facts(&self) -> StoreResult<usize> {
        let (dead, spaces): (HashSet<[u8; 32]>, Vec<[u8; 32]>) = {
            let connection = self.connection.lock().expect("content store mutex poisoned");
            let dead = super::corpus_runs::kept::with_corpus(&self.database_path, &connection, |c| c.plans().into_iter().filter(|p| !p.1).map(|p| p.0).collect())?;
            let spaces = connection.prepare("SELECT DISTINCT space FROM facts_chain")?.query_map([], |r| r.get::<_, Vec<u8>>(0))?.filter_map(|s| s.ok().and_then(|s| <[u8; 32]>::try_from(s.as_slice()).ok())).collect();
            (dead, spaces)
        };
        let path = self.database_path.clone();
        let mut done = 0;
        for space in spaces {
            // A space with neither holders nor, while plans are dead, reader records has nothing to collect: no write
            // transaction for it. Its chain as committed, never a queued wave's (`pending_row`): the collection
            // writes the chain again from what it reads.
            self.settle(&space_key(&space));
            let committed = match self.committed_row(&space)? {
                Some(rows) => self.open_kept(&space, rows)?.map(|(_, kept)| Arc::new(kept)),
                None => None,
            };
            if let Some(kept) = committed {
                let chain = kept.view();
                if chain.of(HOLDER).next().is_none() && (dead.is_empty() || chain.of(READERS).next().is_none()) {
                    continue;
                }
            }
            let written = self.immediate_transaction(|t| {
                // The mapping `kept_space` made above, where the chain is still the one it mapped: mapped again here,
                // each space a commit changed was mapped twice a collection.
                let rows = chain_rows(t, &space)?;
                let old = self.space_mapped(&space, rows)?;
                let chain = old.view();
                // The partitions governed by a `HOLDER` entry, and those whose holder the store no longer keeps.
                let mut held_parts = HashSet::new();
                let mut unheld = HashSet::new();
                for entry in chain.of(HOLDER) {
                    held_parts.insert(entry.key.part);
                    let held = match holder_of(&entry) {
                        Some((_, Some(plan))) if dead.contains(&plan) => false,
                        Some((key, Some(_))) if key == [0; 32] => true,
                        Some((key, _)) => super::objects::source_id_by_hash(t, super::HashKey::from_sha256_digest(key))?.is_some(),
                        None => false,
                    };
                    if !held {
                        unheld.insert(entry.key.part);
                    }
                }
                let (mut live, mut gone) = (HashSet::new(), HashSet::new());
                let mut any_dead = false;
                if !dead.is_empty() {
                    for record in chain.of(READERS) {
                        let is_dead = dead.contains(record.key.ident);
                        any_dead |= is_dead;
                        (if is_dead { &mut gone } else { &mut live }).extend(record_idents(&record));
                    }
                }
                if !any_dead && unheld.is_empty() {
                    return Ok(None);
                }
                let keep = |k: &FactKey<'_>| {
                    if k.rel == READERS {
                        return !dead.contains(k.ident);
                    }
                    if held_parts.contains(&k.part) {
                        return !unheld.contains(&k.part);
                    }
                    live.contains(k.ident) || !gone.contains(k.ident)
                };
                rewrite_space(&path, t, &space, &keep)
            })?;
            if written.is_none() {
                continue;
            }
            done += 1;
            // Swept by the chain as it is now, under the write lock (`sweep_committed`), not by the rows written.
            let rows = self.immediate_transaction(|t| sweep_committed(&path, t, &space))?;
            super::held::snapshot_kept(&path, |kept| {
                if let Some(kept) = kept {
                    kept.insert(space, rows);
                }
            });
        }
        Ok(done)
    }

    /// `space`'s chain as `rows` (`kept_row`'s) name it, mapped, with the rows it was opened by; `None` when it keeps
    /// none. Where a file `rows` name is gone, they are rows a writer has since replaced: the rows this process holds
    /// are kept current by its own writer alone, and another writes the store too (another shared object's writer in
    /// this process, or another process), whose next write sweeps the files its commit replaced. The store's last
    /// commit is then read, held in their place, and opened. A file its rows name that is gone is corruption.
    pub fn open_kept(&self, space: &[u8; 32], mut rows: ChainRows) -> StoreResult<Option<(ChainRows, KeptSpace)>> {
        loop {
            match KeptSpace::mapped(&self.database_path, space, &rows) {
                Ok(kept) => return Ok(Some((rows, kept))),
                Err((path, e)) if e.kind() != std::io::ErrorKind::NotFound => {
                    return Err(StoreError::Corrupt(format!("a space's kept facts: {}: {e}", path.display())));
                }
                Err(_) => {}
            }
            // A commit of this process's writer replaced the files since `rows` were read: the rows this process holds
            // name their replacements (its writer updates them before the commit removes the files, `after_commit`),
            // read with no SQL inside the waves. Read from the store, a reader in the waves between its rows and their
            // files met a merge's commit and was refused (`RERAIL_SQL_STRICT`: `PRAGMA page_count`, opening the
            // thread's connection).
            match self.kept_row(space)? {
                Some(now) if now != rows => rows = now,
                None => return Ok(None),
                Some(_) => break,
            }
        }
        let read = {
            let connection = self.connection.lock().expect("content store mutex poisoned");
            KeptSpace::read_rows(&self.database_path, &connection, space)?
        };
        let now = read.as_ref().map(|(rows, _)| rows.clone()).unwrap_or_default();
        super::held::snapshot_kept(&self.database_path, |kept| {
            if let Some(kept) = kept {
                kept.insert(*space, now.clone());
            }
        });
        Ok(read)
    }

    /// The kept facts of `space` as this process holds its chain's rows (else the store's last commit), mapped
    /// (`open_kept`); `None` when it keeps none.
    /// The process maps a chain once while its rows stay the same: every reader of the space shares the mapping
    /// (`MappedSpaces`), as the kept inputs' bound chains are shared.
    pub fn kept_space(&self, space: &[u8; 32]) -> StoreResult<Option<Arc<KeptSpace>>> {
        let Some(rows) = self.kept_row(space)? else { return Ok(None) };
        let key = (self.database_path.clone(), *space);
        let mapped = rerail_prof::code_rule_dsl::logic::profile::shared::<MappedSpaces>();
        if let Some((was, kept)) = mapped.0.lock().unwrap_or_else(|e| e.into_inner()).get(&key)
            && *was == rows
        {
            return Ok(Some(Arc::clone(kept)));
        }
        let Some((rows, kept)) = self.open_kept(space, rows)? else { return Ok(None) };
        let kept = Arc::new(kept);
        mapped.0.lock().unwrap_or_else(|e| e.into_inner()).insert(key, (rows, Arc::clone(&kept)));
        Ok(Some(kept))
    }
}

impl super::ContentStore {
    /// Space `space`'s files as `rows` name them, the mapping kept (`MappedSpaces`) where it is of these rows.
    fn space_mapped(&self, space: &[u8; 32], rows: ChainRows) -> StoreResult<Arc<KeptSpace>> {
        let key = (self.database_path.clone(), *space);
        let mapped = rerail_prof::code_rule_dsl::logic::profile::shared::<MappedSpaces>();
        if let Some((was, kept)) = mapped.0.lock().unwrap_or_else(|e| e.into_inner()).get(&key)
            && *was == rows
        {
            return Ok(Arc::clone(kept));
        }
        let kept = Arc::new(KeptSpace::open(&self.database_path, space, &rows)?);
        mapped.0.lock().unwrap_or_else(|e| e.into_inner()).insert(key, (rows, Arc::clone(&kept)));
        Ok(kept)
    }
}

/// A space's chain as mapped: the rows that named its files, and the mapping.
type MappedChain = (ChainRows, Arc<KeptSpace>);

/// Each space's chain as this process mapped it, by the store's file and the space, with the rows that named its
/// files (`kept_space`): mapped again only when a commit changed them. A file a row names is never rewritten (a
/// write makes a new file, and its row), so a mapping of the same rows reads what a new one would. The shared
/// object's (decision 0442), shared by design by the runs on a store.
#[derive(Default)]
struct MappedSpaces(std::sync::Mutex<HashMap<(PathBuf, [u8; 32]), MappedChain>>);

/// Drops cached kept-fact space mappings for `store` in the active shared state so their file views are unmapped.
pub(super) fn forget_mapped(store: &Path) {
    let canonical = dunce::canonicalize(store).ok();
    let matches = |path: &Path| {
        path == store
            || canonical
                .as_ref()
                .is_some_and(|c| path == c || dunce::canonicalize(path).is_ok_and(|g| g == *c))
    };
    let mapped = rerail_prof::code_rule_dsl::logic::profile::shared::<MappedSpaces>();
    let gone: Vec<MappedChain> = {
        let mut map = mapped.0.lock().unwrap_or_else(|e| e.into_inner());
        let keys: Vec<(PathBuf, [u8; 32])> = map.keys().filter(|(path, _)| matches(path)).cloned().collect();
        keys.into_iter().filter_map(|k| map.remove(&k)).collect()
    };
    drop(gone);
}

/// Drops cached kept-fact space mappings for every store under `directory` in the active shared state so Windows
/// can rename or remove `directory`.
pub(super) fn forget_mapped_under(directory: &Path) {
    let canonical = dunce::canonicalize(directory).ok();
    let under = |path: &Path| {
        path.starts_with(directory)
            || canonical.as_ref().is_some_and(|c| {
                path.starts_with(c) || dunce::canonicalize(path).is_ok_and(|g| g.starts_with(c))
            })
    };
    let mapped = rerail_prof::code_rule_dsl::logic::profile::shared::<MappedSpaces>();
    let gone: Vec<MappedChain> = {
        let mut map = mapped.0.lock().unwrap_or_else(|e| e.into_inner());
        let keys: Vec<(PathBuf, [u8; 32])> = map.keys().filter(|(path, _)| under(path)).cloned().collect();
        keys.into_iter().filter_map(|k| map.remove(&k)).collect()
    };
    drop(gone);
}

impl super::ContentStore {
    /// Notes `space`'s chain as a write in a transaction of this process's left it (`written`, from `write_space`),
    /// once that transaction has committed: the rows this process holds are the new ones.
    pub(in crate::content_store) fn note_kept(&self, space: &[u8; 32], written: Option<ChainRows>) {
        let Some(rows) = written else { return };
        super::held::snapshot_kept(&self.database_path, |kept| {
            if let Some(held) = kept {
                held.insert(*space, rows);
            }
        });
    }
}

/// The kept facts of the store at `from` copied beside the store at `to` (in place of any there), by the clone the
/// file system makes where it can: a store copied whole carries them, as its atoms.
pub fn copy_facts(from: &Path, to: &Path) -> std::io::Result<()> {
    let (src, dst) = (facts_dir(from), facts_dir(to));
    if dst.exists() {
        std::fs::remove_dir_all(&dst)?;
    }
    if !src.is_dir() {
        return Ok(());
    }
    for space in std::fs::read_dir(&src)? {
        let space = space?;
        let into = dst.join(space.file_name());
        private_dir(&into)?;
        for f in std::fs::read_dir(space.path())? {
            let f = f?;
            let name = f.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".new") && name != STAGING_LOCK {
                clone_file(&f.path(), &into.join(f.file_name()))?;
            }
        }
    }
    Ok(())
}

pub(in crate::content_store) mod vtab;

/// A relation and part kind's entries, rows and bytes (`by_relation`).
#[cfg(any(test, feature = "test-hooks"))]
pub type KeptOf = ((String, &'static str), (usize, usize, usize));

/// What the store `path`'s chain keeps, by relation and part kind ("rows" for part 0, "granule" for an input's
/// granules, part > 0, "beside" for the parts beside them, part < 0): entries, rows and bytes, largest first.
#[cfg(any(test, feature = "test-hooks"))]
pub fn by_relation(path: &std::path::Path) -> StoreResult<Vec<KeptOf>> {
    let c = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|e| StoreError::Invalid(e.to_string()))?;
    let spaces: Vec<Vec<u8>> = c.prepare("SELECT DISTINCT space FROM facts_chain").and_then(|mut q| q.query_map([], |r| r.get(0))?.collect()).map_err(|e| StoreError::Invalid(e.to_string()))?;
    let mut by: std::collections::HashMap<(String, &'static str), (usize, usize, usize)> = Default::default();
    for s in &spaces {
        let space: [u8; 32] = s.as_slice().try_into().map_err(|_| StoreError::Invalid("a space of another length".into()))?;
        let Some(kept) = KeptSpace::read(path, &c, &space)? else { continue };
        for k in kept.view().all() {
            // Its share of a packed relation it lies in with others' (`kept::BATCH_ROWS`), by rows.
            let bytes = k.bytes();
            let what = match k.key.part { 0 => "rows", p if p > 0 => "granule", _ => "beside" };
            let e = by.entry((k.key.rel.to_owned(), what)).or_default();
            (e.0, e.1, e.2) = (e.0 + 1, e.1 + k.rows.len(), e.2 + bytes);
        }
    }
    let mut rows: Vec<_> = by.into_iter().collect();
    rows.sort_by_key(|(_, (_, _, b))| std::cmp::Reverse(*b));
    Ok(rows)
}


#[cfg(test)]
mod tests;
