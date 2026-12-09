use rerail_blocks::rows::RowsW;
use rerail_blocks::relation::RelationW;
use super::*;
use rerail_blocks::block::{Block, kind};
use rerail_blocks::relation::{RelW, Relation, Spec, freeze};
use rusqlite::Connection;

/// A relation of the run's, as the engine lends one: its rows in a block of its own.
struct Lent {
    block: Block,
    at: usize,
    dead: Vec<u64>,
}

// SAFETY: a frozen relation in a block nothing writes.
unsafe impl Send for Lent {}
unsafe impl Sync for Lent {}

impl KeptRows for Lent {
    fn relation(&self) -> &Relation {
        // SAFETY: `at` is the relation's descriptor in `block`, which lives as long as this.
        unsafe { &*self.block.ptr::<Relation>(self.at) }
    }
    fn dead(&self) -> &[u64] {
        &self.dead
    }
    fn levels(&self) -> &[u32] {
        &[]
    }
    /// Its rows as they lie: runs in order on every column.
    fn laid(&self) -> rerail_blocks::order::Laid {
        let rel = self.relation();
        let view = if rel.continues() { rerail_blocks::relation::View::new(rel.base(), rel) } else { rerail_blocks::relation::View::full(rel) };
        rerail_blocks::order::Laid::stated(rel.len_all(), rerail_blocks::order::Order::every(rel.arity as usize), &|r, c| view.get(r, c))
    }
}

fn lent(rows: &[(i64, i64)]) -> Box<dyn KeptRows> {
    lent_dead(rows, &[])
}

/// `lent`, its rows `dead` killed by the run (the entry's dead bits).
fn lent_dead(rows: &[(i64, i64)], dead: &[u32]) -> Box<dyn KeptRows> {
    let block = Block::anon(kind::FACTS, 16 << 20);
    let spec = Spec { widths: vec![8, 8], sort: Some(0), indexes: vec![vec![0]], min_log: 4 };
    let rel = Relation::create(&block, &spec, None);
    let lock = std::sync::Mutex::new(());
    let w = RelW { block: &block, rel, lock: &lock };
    for &(a, b) in rows {
        w.push(&[a, b]);
    }
    freeze(&block, rel, &spec, None);
    let at = block.offset_of(std::ptr::from_ref(rel));
    let mut bits = vec![0u64; rows.len().div_ceil(64)];
    for id in dead {
        bits[*id as usize / 64] |= 1 << (id % 64);
    }
    Box::new(Lent { block, at, dead: if dead.is_empty() { Vec::new() } else { bits } })
}

const SPACE: [u8; 32] = [7; 32];
const ID: [u8; 32] = [1; 32];

fn put(rel: &str, part: i64, digest: u64, what: KeptWhat) -> KeptPut {
    KeptPut { rel: rel.into(), ident: ID, part, digest, reads: vec![("r".into(), digest)], types: b"ii".to_vec(), what }
}

fn flat(rows: &[i64]) -> KeptWhat {
    KeptWhat::Picked(Box::new(BlockFlat::of_rows(rows, 2, false)))
}

/// A store's file with its schema, and a connection to it.
fn store(name: &str) -> (PathBuf, Connection) {
    let dir = std::env::temp_dir().join(format!("rerail-kept-facts-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("store.sqlite");
    drop(crate::content_store::ContentStore::open(&path).unwrap());
    let c = Connection::open(&path).unwrap();
    (path, c)
}

fn write(path: &Path, c: &Connection, puts: Vec<KeptPut>) {
    c.execute_batch("BEGIN IMMEDIATE").unwrap();
    write_space(path, c, &SPACE, puts, None).unwrap();
    c.execute_batch("COMMIT").unwrap();
}

/// The space as a new reader opens it: each entry's (rel, part, digest, rows in canonical order).
fn read(path: &Path, c: &Connection) -> Vec<(String, i64, u64, Vec<Vec<i64>>)> {
    let rows = chain_rows(c, &SPACE).unwrap();
    let space = KeptSpace::open(path, &SPACE, &rows).unwrap();
    space.view().all().map(|k| (k.key.rel.to_owned(), k.key.part, k.digest, (0..k.rows.len()).map(|i| k.row(i)).collect())).collect()
}

fn files(path: &Path) -> Vec<String> {
    // The space's kept files: not its staging lock, which a run staging rows made (`STAGING_LOCK`).
    let mut out: Vec<String> = std::fs::read_dir(space_dir(path, &SPACE)).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).filter(|n| n != STAGING_LOCK).collect();
    out.sort();
    out
}

/// K-R5 (decision 0456): a write appends one file of its puts only (a relation's live rows packed, a granule's
/// rows, a reads-only entry, a gone entry), read with the chain as one; rows stay in the file they were written in:
/// small writes append a file each until the chain holds `MAX_FILES`, then merge the newest small files only, the
/// big first file never moved; a write replacing a relation appends, its old rows superseded where they lie, until
/// what was replaced passes `ROLL_FLOOR` and outweighs what the chain reads: then a write merges every file into one,
/// read the same, and a reader of the old chain reads it still; the files a commit replaced go at the next write.
#[test]
fn a_space_appends_and_rolls_up() {
    let (path, c) = store("space");
    // 100,000 rows of no pattern a column's encoding takes away: about 16 bits a value, past what a write merges.
    let big: Vec<i64> = (0..100_000i64).flat_map(|i| [(i * 7919) % 100_003, (i * 104_729) % 150_001]).collect();
    write(&path, &c, vec![put("p", 0, 1, KeptWhat::Rows(lent(&[(3, 30), (1, 10)]))), put("q", 0, 2, flat(&big)), put("g", 4, 3, flat(&[5, 6]))]);
    assert_eq!(chain_rows(&c, &SPACE).unwrap().len(), 1);
    assert_eq!(read(&path, &c)[1], ("p".into(), 0, 1, vec![vec![1, 10], vec![3, 30]]), "a relation's rows in canonical order");
    let q_bytes = std::fs::metadata(space_dir(&path, &SPACE).join(&chain_rows(&c, &SPACE).unwrap()[0].1)).unwrap().len();
    assert!(q_bytes < 100_000 * 16 / 2, "packed: {q_bytes} bytes for 100,000 rows of two 8-byte columns");
    // A reader of the first file as it is now.
    let first = KeptSpace::open(&path, &SPACE, &chain_rows(&c, &SPACE).unwrap()).unwrap();
    write(&path, &c, vec![put("p", 0, 11, flat(&[9, 9])), put("g", 4, 0, KeptWhat::Gone)]);
    let rows = chain_rows(&c, &SPACE).unwrap();
    assert_eq!(rows.len(), 2, "appended");
    let second = std::fs::metadata(space_dir(&path, &SPACE).join(&rows[1].1)).unwrap().len();
    assert!(second < q_bytes / 4, "the second file holds its puts only: {second} bytes");
    let got = read(&path, &c);
    assert_eq!(got.iter().map(|(r, p, d, _)| (r.as_str(), *p, *d)).collect::<Vec<_>>(), [("p", 0, 11), ("q", 0, 2)]);
    // Reads only: the rows as they were, their digest the entry's, with new reads. A retag's put carries no digest
    // (`kept_reads`); one taken from it left ep2's retagged relations unbound.
    let mut retag = put("q", 0, 0, KeptWhat::Reads);
    retag.reads = vec![("r".into(), 99)];
    write(&path, &c, vec![retag]);
    let space = KeptSpace::open(&path, &SPACE, &chain_rows(&c, &SPACE).unwrap()).unwrap();
    let view = space.view();
    let q = view.get(&FactKey { rel: "q", ident: &ID, part: 0 }).unwrap();
    assert_eq!((q.reads().collect::<Vec<_>>(), q.rows.len(), q.digest), (vec![("r", 99)], 100_000, 2));
    assert!(view.get(&FactKey { rel: "g", ident: &ID, part: 4 }).is_none(), "gone");
    assert_eq!(files(&path).len(), 3, "{:?}", files(&path));
    // Small writes append a file each, nothing moved, until the chain holds `MAX_FILES`; past that they merge the
    // newest small files only: the first file, holding `q`'s 100,000 rows, stays where it was written.
    let before = read(&path, &c);
    let first_file = chain_rows(&c, &SPACE).unwrap()[0].1.clone();
    for k in 1..=64 {
        let was = chain_rows(&c, &SPACE).unwrap();
        write(&path, &c, vec![put("s", k, 100 + k as u64, flat(&[k, k]))]);
        let now = chain_rows(&c, &SPACE).unwrap();
        assert!(now.len() <= MAX_FILES, "{} files after {k} small writes", now.len());
        if was.len() < MAX_FILES {
            assert_eq!((now.len(), &now[..was.len()]), (was.len() + 1, &was[..]), "appended, nothing merged, at small write {k}");
        }
        assert_eq!(now[0].1, first_file, "the big first file never moved, at small write {k}");
    }
    let after = read(&path, &c);
    assert_eq!(after.iter().filter(|e| e.0 != "s").cloned().collect::<Vec<_>>(), before);
    assert_eq!(after.iter().filter(|e| e.0 == "s").count(), 64);
    // A write replacing `q` appends: the old rows stay where they were written, superseded.
    let was = chain_rows(&c, &SPACE).unwrap().len();
    let big2: Vec<i64> = big.iter().map(|v| v + 1).collect();
    write(&path, &c, vec![put("q", 0, 7, flat(&big2))]);
    if was < MAX_FILES {
        assert_eq!(chain_rows(&c, &SPACE).unwrap().len(), was + 1, "a replacement appended");
    }
    // Once what newer entries replaced passes `ROLL_FLOOR` and outweighs what the chain still reads, a write merges
    // every file: one file, every live entry read the same.
    let mut digest = 7u64;
    while chain_rows(&c, &SPACE).unwrap().len() > 1 {
        digest += 1;
        assert!(digest < 12, "rolled up within four replacements of `q`");
        let next: Vec<i64> = big.iter().map(|v| v + digest as i64).collect();
        write(&path, &c, vec![put("q", 0, digest, flat(&next))]);
    }
    let merged = read(&path, &c);
    assert_eq!(merged.iter().filter(|e| e.0 != "q").cloned().collect::<Vec<_>>(), after.iter().filter(|e| e.0 != "q").cloned().collect::<Vec<_>>());
    assert_eq!(merged.iter().find(|e| e.0 == "q").unwrap().2, digest);
    assert_eq!(first.view().all().count(), 3, "a reader of the old chain reads it still");
    write(&path, &c, vec![put("t", 0, 6, flat(&[1, 1]))]);
    assert_eq!(chain_rows(&c, &SPACE).unwrap().len(), 2, "a small write after a big file is appended");
    assert_eq!(files(&path).len(), 2, "the merged files swept: {:?}", files(&path));
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// K-R6: a write whose transaction rolls back leaves the space as it was; its file goes at the next write.
#[test]
fn a_rolled_back_write_is_not_the_spaces() {
    let (path, c) = store("rollback");
    write(&path, &c, vec![put("p", 0, 1, flat(&[1, 2]))]);
    let rows = chain_rows(&c, &SPACE).unwrap();
    c.execute_batch("BEGIN IMMEDIATE").unwrap();
    write_space(&path, &c, &SPACE, vec![put("p", 0, 2, flat(&[3, 4]))], None).unwrap();
    c.execute_batch("ROLLBACK").unwrap();
    assert_eq!(chain_rows(&c, &SPACE).unwrap(), rows);
    assert_eq!(read(&path, &c)[0].2, 1);
    assert_eq!(files(&path).len(), 2, "the rolled-back write's file is there until the next write");
    write(&path, &c, vec![put("q", 0, 3, flat(&[5, 6]))]);
    assert_eq!(files(&path).len(), 2, "{:?}", files(&path));
    assert_eq!(read(&path, &c).iter().map(|(r, _, d, _)| (r.as_str(), *d)).collect::<Vec<_>>(), [("p", 1), ("q", 3)]);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// A wave's kept puts, queued through the store (`queue_kept`) under a run's waves, are gathered and written as one
/// file per space when the wave is sealed: queued as a job each, every input's puts wrote a write of its own (O125
/// step 05: 112 a run; t43 step 16). A key put twice in the wave is written once, its later put what the space keeps.
#[test]
fn a_waves_kept_puts_are_one_block_per_space() {
    let (path, _) = store("wave-queue");
    let store = crate::content_store::ContentStore::open(&path).unwrap();
    store.queue_kept(SPACE, vec![put("base", 0, 1, flat(&(0..40_000).collect::<Vec<i64>>()))]);
    store.written().unwrap();
    let before = files(&path);
    {
        let _waves = crate::content_store::write_back::run_waves();
        for (i, rel) in ["a", "b", "c", "d"].into_iter().enumerate() {
            store.queue_kept(SPACE, vec![put(rel, 0, 10 + i as u64, flat(&[i as i64, 1]))]);
        }
        store.queue_kept(SPACE, vec![put("a", 0, 20, flat(&[7, 7]))]);
    }
    store.written().unwrap();
    let c = Connection::open(&path).unwrap();
    let got: Vec<(String, u64, Vec<Vec<i64>>)> = read(&path, &c).into_iter().map(|(r, _, d, rows)| (r, d, rows)).filter(|(r, _, _)| r != "base").collect();
    assert_eq!(got, [("a".into(), 20, vec![vec![7, 7]]), ("b".into(), 11, vec![vec![1, 1]]), ("c".into(), 12, vec![vec![2, 1]]), ("d".into(), 13, vec![vec![3, 1]])]);
    // The wave's five puts in one appended file of the chain (decision 0456), where five jobs wrote five.
    let made = files(&path).into_iter().filter(|f| !before.contains(f)).count();
    assert_eq!(made, 1, "one file made in the wave: {:?} after {before:?}", files(&path));
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// Outside a run's waves a job's puts are folded as a wave's are: a key put twice in one `queue_kept` is written once,
/// its later put what the space keeps. Written as given, the writer refused the job ("put twice"), and a plan compiled
/// twice before its flush (`stats::plans`) kept nothing.
#[test]
fn a_key_put_twice_outside_a_wave_is_written_once() {
    let (path, c) = store("twice-outside");
    let store = crate::content_store::ContentStore::open(&path).unwrap();
    store.queue_kept(SPACE, vec![put("a", 0, 1, flat(&[1, 1])), put("b", 0, 2, flat(&[2, 2])), put("a", 0, 3, flat(&[3, 3]))]);
    store.written().unwrap();
    let got: Vec<(String, u64, Vec<Vec<i64>>)> = read(&path, &c).into_iter().map(|(r, _, d, rows)| (r, d, rows)).collect();
    assert_eq!(got, [("a".into(), 3, vec![vec![3, 3]]), ("b".into(), 2, vec![vec![2, 2]])]);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// A program's reader record put twice in one wave (two of its puts in a space, decision 0401 step 8) is one put
/// naming both's entries: a record only grows. Gathered as any key, the later replaced the earlier, the kept record
/// named the last put's entries only, and the warm run after asked the others again and wrote its record (the
/// corpus's `the_run_after_a_cold_one_writes_nothing`).
#[test]
fn a_waves_two_puts_of_a_programs_record_are_one_naming_both() {
    let (path, c) = store("wave-reader-puts");
    let store = crate::content_store::ContentStore::open(&path).unwrap();
    let program = [0x33u8; 32];
    let (one, two, asked) = ([1u8; 32], [2u8; 32], [3u8; 32]);
    let entry = |rel: &str, ident: [u8; 32], v: i64| KeptPut { ident, ..put(rel, 0, v as u64, flat(&[v, v])) };
    let log = std::sync::Arc::new(ReaderLog::new(program));
    {
        let _bound = rerail_prof::code_rule_dsl::logic::profile::bind(KeptReader(Some(std::sync::Arc::clone(&log))));
        let _waves = crate::content_store::write_back::run_waves();
        store.queue_kept(SPACE, vec![entry("a", one, 1)]);
        store.queue_kept(SPACE, vec![entry("b", two, 2)]);
        log.asked(&SPACE, &asked, |_| Vec::new());
        log.flush(&store);
    }
    store.written().unwrap();
    let rows = chain_rows(&c, &SPACE).unwrap();
    let kept = KeptSpace::open(&path, &SPACE, &rows).unwrap();
    let records: Vec<([u8; 32], Vec<[u8; 32]>)> = kept.view().of(READERS).map(|k| (*k.key.ident, record_idents(&k).collect())).collect();
    assert_eq!(records, [(program, vec![one, two, asked])], "the wave's record: both puts' entries and the one asked");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// A program's reader record put in two waves names both waves' entries: a record only grows (decision 0401 step 8).
/// A wave's flat rows are written to a file of their own as its gather closes (`KeptStage`); a record staged so was
/// not joined with the one its chain kept, the newest file's record hid the earlier wave's, and the warm run after
/// asked those entries again and wrote its record (the corpus's `the_run_after_a_cold_one_writes_nothing`).
#[test]
fn a_programs_record_put_in_two_waves_names_both_waves_entries() {
    let (path, c) = store("two-waves-readers");
    let store = crate::content_store::ContentStore::open(&path).unwrap();
    let program = [0x44u8; 32];
    let (one, two) = ([1u8; 32], [2u8; 32]);
    let entry = |rel: &str, ident: [u8; 32], v: i64| KeptPut { ident, ..put(rel, 0, v as u64, flat(&[v, v])) };
    let log = std::sync::Arc::new(ReaderLog::new(program));
    for (rel, ident, v) in [("a", one, 1), ("b", two, 2)] {
        let _bound = rerail_prof::code_rule_dsl::logic::profile::bind(KeptReader(Some(std::sync::Arc::clone(&log))));
        let _waves = crate::content_store::write_back::run_waves();
        store.queue_kept(SPACE, vec![entry(rel, ident, v)]);
    }
    store.written().unwrap();
    let rows = chain_rows(&c, &SPACE).unwrap();
    let kept = KeptSpace::open(&path, &SPACE, &rows).unwrap();
    let records: Vec<([u8; 32], Vec<[u8; 32]>)> = kept.view().of(READERS).map(|k| (*k.key.ident, record_idents(&k).collect())).collect();
    assert_eq!(records, [(program, vec![one, two])], "the record after two waves: each wave's entry");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// A wave's puts are gathered by space and appended as one file each: a later put of a key replaces an earlier one, a
/// retag keeps the rows the wave gave its key with its own reads, and a gone entry stays gone. Two spaces, one
/// write each.
#[test]
fn a_waves_puts_are_one_file_a_space() {
    let (path, c) = store("gather");
    const OTHER: [u8; 32] = [9; 32];
    let mut g = KeptGather::default();
    g.add(SPACE, vec![put("p", 0, 1, flat(&[1, 1])), put("q", 0, 2, flat(&[2, 2])), put("g", 0, 3, flat(&[3, 3]))]);
    g.add(OTHER, vec![put("o", 0, 4, flat(&[4, 4]))]);
    // `p` replaced; `q` retagged (its rows and digest this wave's, its reads the retag's: a retag carries no digest,
    // `retain::kept_reads`); `g` gone.
    let mut retag = put("q", 0, 0, KeptWhat::Reads);
    retag.reads = vec![("r".into(), 77)];
    g.add(SPACE, vec![put("p", 0, 11, flat(&[5, 5, 6, 6])), retag, put("g", 0, 0, KeptWhat::Gone)]);
    assert_eq!(g.spaces[&SPACE].0.len(), 3, "each key once");
    let spaces: Vec<([u8; 32], Vec<KeptPut>)> = g.spaces.into_iter().map(|(s, (p, _))| (s, p)).collect();
    c.execute_batch("BEGIN IMMEDIATE").unwrap();
    for (space, puts) in spaces {
        write_space(&path, &c, &space, puts, None).unwrap();
    }
    c.execute_batch("COMMIT").unwrap();
    let got = read(&path, &c);
    assert_eq!(
        got.iter().map(|(r, p, d, rows)| (r.as_str(), *p, *d, rows.clone())).collect::<Vec<_>>(),
        [("p", 0, 11, vec![vec![5, 5], vec![6, 6]]), ("q", 0, 2, vec![vec![2, 2]])],
        "p replaced, q retagged with this wave's rows and digest, g gone"
    );
    let space = KeptSpace::open(&path, &SPACE, &chain_rows(&c, &SPACE).unwrap()).unwrap();
    let q = space.view().get(&FactKey { rel: "q", ident: &ID, part: 0 }).map(|k| k.reads().map(|(r, d)| (r.to_owned(), d)).collect::<Vec<_>>());
    assert_eq!(q, Some(vec![("r".to_owned(), 77)]));
    assert_eq!(files(&path).len(), 1, "one file for the space's wave: {:?}", files(&path));
    assert_eq!(chain_rows(&c, &OTHER).unwrap().len(), 1, "the other space written in the same job");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// A program's puts queued in one wave each name their identities in its reader record; the wave's file holds one
/// record of them all (decision 0401 step 8). The wave's last record, alone, was the program's, and its next run asked
/// the others' entries again and wrote its record: a warm run's write.
#[test]
fn a_waves_reader_records_of_one_program_are_one() {
    let (path, c) = store("wave-readers");
    let store = crate::content_store::ContentStore::open(&path).unwrap();
    let program = [0x33u8; 32];
    let (first, second, third) = ([1u8; 32], [2u8; 32], [3u8; 32]);
    let entry = |rel: &str, ident: [u8; 32], v: i64| KeptPut { ident, ..put(rel, 0, v as u64, flat(&[v, v])) };
    {
        let log = std::sync::Arc::new(ReaderLog::new(program));
        let _bound = rerail_prof::code_rule_dsl::logic::profile::bind(KeptReader(Some(std::sync::Arc::clone(&log))));
        let _waves = crate::content_store::write_back::run_waves();
        store.queue_kept(SPACE, vec![entry("a", first, 1)]);
        store.queue_kept(SPACE, vec![entry("b", second, 2), entry("c", third, 3)]);
    }
    store.written().unwrap();
    let rows = chain_rows(&c, &SPACE).unwrap();
    let kept = KeptSpace::open(&path, &SPACE, &rows).unwrap();
    let records: Vec<([u8; 32], Vec<[u8; 32]>)> = kept.view().of(READERS).map(|k| (*k.key.ident, record_idents(&k).collect())).collect();
    assert_eq!(records, [(program, vec![first, second, third])], "one record, naming every put of the wave");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// F-R5 (decisions 0401 F5, 0439): the kept relations read through SQL are their entries. `kept_entries` gives each
/// entry's key, digest, types, reads and rows' count; `kept_facts` each entry's rows, a row the run killed not kept;
/// an entry not kept has no rows.
#[test]
fn the_kept_relations_read_through_sql_equal_their_entries() {
    let (path, c) = store("entries");
    write(&path, &c, vec![put("q", 0, 2, KeptWhat::Rows(lent_dead(&[(1, 10), (2, 20), (3, 30)], &[1]))), put("p", 4, 3, flat(&[7, 70, 8, 80]))]);
    crate::content_store::attach_atoms(&c).unwrap();
    let space = KeptSpace::open(&path, &SPACE, &chain_rows(&c, &SPACE).unwrap()).unwrap();
    let view = space.view();
    // An entry's relation, part, digest, row count and rows.
    type Entry = (String, i64, i64, i64, Vec<Vec<i64>>);
    let entries_of: Vec<Entry> = view.all().map(|k| (k.key.rel.to_owned(), k.key.part, k.digest as i64, k.rows.len() as i64, (0..k.rows.len()).map(|i| k.row(i)).collect())).collect();
    let entries: Vec<(String, i64, i64, i64, String, String)> = c
        .prepare("SELECT rel, part, digest, rows, types, reads FROM kept_entries WHERE space = ?1 ORDER BY rel, part")
        .unwrap()
        .query_map([SPACE.as_slice()], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(entries.iter().map(|e| (e.0.clone(), e.1, e.2, e.3)).collect::<Vec<_>>(), entries_of.iter().map(|v| (v.0.clone(), v.1, v.2, v.3)).collect::<Vec<_>>());
    assert_eq!((entries[1].4.as_str(), entries[1].5.as_str()), ("ii", "r:0000000000000002"), "q's types and reads");
    for (rel, part, _, _, rows) in &entries_of {
        let sql: Vec<Vec<i64>> = c
            .prepare("SELECT c0, c1 FROM kept_facts WHERE space = ?1 AND rel = ?2 AND ident = ?3 AND part = ?4")
            .unwrap()
            .query_map(rusqlite::params![SPACE.as_slice(), rel, ID.as_slice(), part], |r| Ok(vec![r.get(0)?, r.get(1)?]))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(&sql, rows, "{rel}'s rows through SQL");
    }
    assert_eq!(entries_of[1].4, [vec![1, 10], vec![3, 30]], "the killed row is not kept");
    let none: i64 = c.query_row("SELECT count(*) FROM kept_facts WHERE space = ?1 AND rel = 'nothing'", [SPACE.as_slice()], |r| r.get(0)).unwrap();
    assert_eq!(none, 0, "an entry not kept has no rows");
    let all: i64 = c.query_row("SELECT count(*) FROM kept_entries", [], |r| r.get(0)).unwrap();
    assert_eq!(all, 2, "every space's entries, unconstrained");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// K-R8a's and K-R9's store halves (decision 0456 step 5-6): an entry's levels follow its rows into canonical order;
/// an entry put as given (an input's granule, read by position) is read in its order, every row. (Their frames
/// halves went with the frames, decision 0439.)
#[test]
fn levels_follow_their_rows_and_an_entry_put_as_given_keeps_its_order() {
    let (path, c) = store("levels-given");
    let mut leveled = BlockFlat::with_levels(2, 2, false, true);
    for (r, (row, level)) in [([3, 30], 5), ([1, 10], 6)].into_iter().enumerate() {
        leveled.put(r, 0, row[0]);
        leveled.put(r, 1, row[1]);
        leveled.put_level(r, level);
    }
    let with_levels = put("p", 0, 1, KeptWhat::Picked(Box::new(leveled)));
    let granule_rows = vec![9, 2, 8, 1, 9, 2];
    write(&path, &c, vec![with_levels, put("g", 0, 0, KeptWhat::Picked(Box::new(BlockFlat::of_rows(&granule_rows, 2, true))))]);
    let space = KeptSpace::open(&path, &SPACE, &chain_rows(&c, &SPACE).unwrap()).unwrap();
    let view = space.view();
    let p = view.get(&FactKey { rel: "p", ident: &ID, part: 0 }).unwrap();
    assert_eq!((0..p.rows.len()).map(|i| p.row(i)).collect::<Vec<_>>(), [vec![1, 10], vec![3, 30]]);
    let levels = p.rows.levels().expect("its levels");
    assert_eq!((0..2).map(|i| levels.get(i)).collect::<Vec<_>>(), [6, 5], "the levels follow the entry's rows");
    let g = view.get(&FactKey { rel: "g", ident: &ID, part: 0 }).unwrap();
    assert_eq!((0..g.rows.len()).flat_map(|i| g.row(i)).collect::<Vec<_>>(), granule_rows, "a granule in its order, every row");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// K-R10 (decision 0456 step 6, 0401 F5): the kept facts are a virtual table: a space's relation's rows by `rel` and
/// `part`, newest entry only, a gone one absent; `c0 = ?` a range of the entry; columns past the arity NULL.
#[test]
fn kept_facts_are_a_virtual_table() {
    let (path, c) = store("vtab");
    write(&path, &c, vec![put("p", 0, 1, flat(&[3, 30, 1, 10, 3, 31])), put("q", 0, 2, flat(&[5, 50])), put("g", 0, 3, flat(&[7, 70]))]);
    write(&path, &c, vec![put("q", 0, 4, flat(&[6, 60])), put("g", 0, 0, KeptWhat::Gone)]);
    crate::content_store::attach_atoms(&c).unwrap();
    let rows = |sql: &str| -> Vec<Vec<Option<i64>>> {
        let mut st = c.prepare(sql).unwrap();
        st.query_map([&SPACE[..]], |r| (0..3).map(|i| r.get::<_, Option<i64>>(i)).collect()).unwrap().map(Result::unwrap).collect()
    };
    assert_eq!(rows("SELECT c0, c1, c2 FROM kept_facts WHERE space = ?1 AND rel = 'p' AND part = 0"), [[Some(1), Some(10), None], [Some(3), Some(30), None], [Some(3), Some(31), None]]);
    assert_eq!(rows("SELECT c0, c1, part FROM kept_facts WHERE space = ?1 AND rel = 'q'"), [[Some(6), Some(60), Some(0)]], "the newest entry");
    assert!(rows("SELECT c0, c1, part FROM kept_facts WHERE space = ?1 AND rel = 'g'").is_empty(), "gone");
    assert_eq!(rows("SELECT c0, c1, level FROM kept_facts WHERE space = ?1 AND rel = 'p' AND c0 = 3"), [[Some(3), Some(30), None], [Some(3), Some(31), None]]);
    assert_eq!(rows("SELECT c0, c1, id FROM kept_facts WHERE space = ?1 AND rel = 'p' AND c0 = 3"), [[Some(3), Some(30), Some(1)], [Some(3), Some(31), Some(2)]], "each row's place in its entry, where `c0 = ?` narrows it");
    let n: i64 = c.query_row("SELECT count(*) FROM kept_facts", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 4, "every space, every live entry");
    // `c0 = ?` is a range because the entry records its canonical order (an entry put as given records none).
    let space = KeptSpace::open(&path, &SPACE, &chain_rows(&c, &SPACE).unwrap()).unwrap();
    let view = space.view();
    let p = view.all().find(|k| k.key.rel == "p").unwrap();
    assert!(p.rows.leads(0) && !p.rows.leads(1), "a canonical entry leads by its first column");
    write(&path, &c, vec![put("r", 0, 5, KeptWhat::Picked(Box::new(BlockFlat::of_rows(&[2, 0, 1, 0], 2, true))))]);
    let space = KeptSpace::open(&path, &SPACE, &chain_rows(&c, &SPACE).unwrap()).unwrap();
    let view = space.view();
    let r = view.all().find(|k| k.key.rel == "r").unwrap();
    assert!(!r.rows.leads(0), "an entry put as given records no order");
    assert_eq!(rows("SELECT c0, c1, part FROM kept_facts WHERE space = ?1 AND rel = 'r' AND c0 = 1"), [[Some(1), Some(0), Some(0)]], "scanned, not a range");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// K3 (decision 0456), over decision 0384 steps 7 and 8: a continuation is kept with every row it reads down its
/// chain, its base's first, and not the rows its bases' writers put past where it forked; the run's dead bits are of
/// its ids down the chain. (Once `packed::pack_open` packed a continuation's own rows only.)
#[test]
fn a_continuation_is_kept_with_every_row_it_reads() {
    let block = Block::anon(kind::FACTS, 16 << 20).with_free_list();
    let spec = Spec { widths: vec![8, 8], sort: None, indexes: Vec::new(), min_log: 4 };
    let fill = |r: &Relation, from: u32, n: u32, tag: i64| {
        assert!(r.rows.try_reserve(&block, u64::from(r.rows.len() + n)));
        let at = r.rows.len();
        // SAFETY: rows reserved just now, written before anything reads them.
        unsafe {
            r.rows.claim_reserved(n);
            for i in 0..n {
                r.rows.put(at + i, 0, i64::from((from + i) % 10));
                r.rows.put(at + i, 1, tag + i64::from(from + i));
            }
        }
    };
    let base = Relation::try_create(&block, &spec, None).unwrap();
    fill(base, 0, 100, 1000);
    let fork = Relation::try_continue(&block, &spec, base, 100).expect("room in the base's block");
    fill(fork, 100, 50, 2000);
    // The base's writer goes on past the fork's start: rows the fork does not read.
    fill(base, 100, 30, 9000);
    let fork2 = Relation::try_continue(&block, &spec, fork, 120).expect("a continuation of a continuation");
    fill(fork2, 120, 40, 3000);
    fill(fork, 150, 5, 8000);
    let at = block.offset_of(std::ptr::from_ref(fork2));
    // The run killed a base row (3), one of the middle's (110) and one of its own (130).
    let mut dead = vec![0u64; 3];
    for id in [3u32, 110, 130] {
        dead[id as usize / 64] |= 1 << (id % 64);
    }
    let (path, c) = store("continuation");
    write(&path, &c, vec![put("p", 0, 1, KeptWhat::Rows(Box::new(Lent { block, at, dead })))]);
    let mut want: Vec<Vec<i64>> = (0..160i64)
        .filter(|id| ![3, 110, 130].contains(id))
        .map(|id| vec![id % 10, if id < 100 { 1000 } else if id < 120 { 2000 } else { 3000 } + id])
        .collect();
    want.sort();
    let got = read(&path, &c);
    assert_eq!(got.len(), 1);
    let mut rows = got[0].3.clone();
    rows.sort();
    assert_eq!(rows, want, "every live row down the chain, and none its bases' writers put past it");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// Decision 0456's open question, over a real store (`RERAIL_KEPT_STORE`): what each column of the chain would take
/// under the candidate encodings. Leading columns and the rest apart; GROUPS' group widths; sample values. Run with
/// `--ignored --nocapture`; prints its report.
#[test]
#[ignore = "reads the store RERAIL_KEPT_STORE names"]
fn chain_bytes_by_relation() {
    let path = PathBuf::from(std::env::var("RERAIL_KEPT_STORE").expect("RERAIL_KEPT_STORE: a store's file"));
    let rows = by_relation(&path).unwrap();
    let total: usize = rows.iter().map(|(_, (_, _, b))| b).sum();
    let by_what = |w: &str| rows.iter().filter(|((_, x), _)| *x == w).map(|(_, (_, _, b))| b).sum::<usize>();
    eprintln!("{total} bytes of values: rows {}, granules {}, beside {}", by_what("rows"), by_what("granule"), by_what("beside"));
    for ((rel, what), (n, r, b)) in rows.iter().take(40) {
        eprintln!("{b:>11} {:5.1}%  {what:7} {n:6} entries {r:10} rows  {rel}", *b as f64 * 100.0 / total.max(1) as f64);
    }
}

/// F-R4 (decision 0401 F4): collection writes a space's next base without the entries no live program reads. Each
/// program's reads and puts are its reader record in the space (put with the entries, or at the run's end for what it
/// only asked), and a record only grows. A space's entries only dead programs' records name go, with those records;
/// those a live program's record names, or no record names, stay, read the same; a space left with none is dropped.
#[test]
fn collection_rewrites_without_dead_entries() {
    let (path, c) = store("collect");
    let store = crate::content_store::ContentStore::open(&path).unwrap();
    let (live, dead) = ([0x11u8; 32], [0x22u8; 32]);
    let (mine, theirs, shared, asked, legacy) = ([1u8; 32], [2u8; 32], [3u8; 32], [4u8; 32], [5u8; 32]);
    let entry = |rel: &str, ident: [u8; 32], v: i64| KeptPut { ident, ..put(rel, 0, v as u64, flat(&[v, v])) };
    // A store without reader records (an older build's, a session's): its entry no record names.
    store.queue_kept(SPACE, vec![entry("l", legacy, 5)]);
    store.written().unwrap();
    // Two programs' runs, each putting its entries; the live one also asks one it did not put, the dead one puts in
    // another space too.
    let other: [u8; 32] = [9; 32];
    for (program, puts) in [(live, vec![entry("a", mine, 1), entry("s", shared, 3)]), (dead, vec![entry("b", theirs, 2), entry("s", shared, 3)])] {
        let log = std::sync::Arc::new(ReaderLog::new(program));
        let _bound = rerail_prof::code_rule_dsl::logic::profile::bind(KeptReader(Some(std::sync::Arc::clone(&log))));
        store.queue_kept(SPACE, puts);
        if program == live {
            log.asked(&SPACE, &asked, |_| Vec::new());
        } else {
            store.queue_kept(other, vec![entry("x", theirs, 7)]);
        }
        log.flush(&store);
        store.written().unwrap();
    }
    let records = |c: &Connection, space: &[u8; 32]| -> Vec<([u8; 32], Vec<[u8; 32]>)> {
        let rows = chain_rows(c, space).unwrap();
        let kept = KeptSpace::open(&path, space, &rows).unwrap();
        kept.view().of(READERS).map(|k| (*k.key.ident, record_idents(&k).collect())).collect()
    };
    assert_eq!(records(&c, &SPACE), [(live, vec![mine, shared, asked]), (dead, vec![theirs, shared])], "each program's record: what it put and asked, grown");
    // The keep decision's: one program live, one dead.
    set_plans(&c, |_| None, &[(live, true), (dead, false)]);
    let before = read(&path, &c);
    assert_eq!(store.collect_kept_facts().unwrap(), 2, "the space rewritten, the other dropped");
    let after = read(&path, &c);
    let rels: Vec<&str> = after.iter().map(|e| e.0.as_str()).collect();
    assert_eq!(rels, [READERS, "a", "l", "s"], "the dead program's entry and record gone");
    assert_eq!(after.iter().filter(|e| e.0 != READERS).cloned().collect::<Vec<_>>(), before.iter().filter(|e| e.0 != READERS && e.0 != "b").cloned().collect::<Vec<_>>(), "the rest read the same");
    assert_eq!(chain_rows(&c, &SPACE).unwrap().len(), 1, "one base");
    assert_eq!(files(&path).len(), 1, "the replaced files removed: {:?}", files(&path));
    assert!(chain_rows(&c, &other).unwrap().is_empty() && !space_dir(&path, &other).exists(), "a space only dead programs read, dropped");
    // The store's reads see the new chain.
    assert_eq!(store.kept_space(&SPACE).unwrap().unwrap().view().all().count(), 4);
    // Nothing dead is left to collect: a second pass rewrites nothing.
    assert_eq!(store.collect_kept_facts().unwrap(), 0);
    // The live program dies too: what only it read goes; what no record names stays.
    set_plans(&c, |_| Some(false), &[]);
    assert_eq!(store.collect_kept_facts().unwrap(), 1);
    assert_eq!(read(&path, &c).iter().map(|e| e.0.as_str()).collect::<Vec<_>>(), ["l"]);
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// The keep decision's marks, by a test, with `c` (the corpus runs' kept form, `corpus_runs::kept`): each recorded
/// plan as `all` says (none: as it was), then each of `plans`.
fn set_plans(c: &Connection, all: impl Fn(&[u8; 32]) -> Option<bool>, plans: &[([u8; 32], bool)]) {
    crate::content_store::corpus_runs::kept::write_at(c, |k, w| {
        for (p, live) in k.plans() {
            w.plan(p, Some(all(&p).unwrap_or(live)));
        }
        for &(p, live) in plans {
            w.plan(p, Some(live));
        }
        Ok(())
    })
    .unwrap();
}

/// t33 step 3: a partition kept under a holder (`HOLDER`, a source's SHA-256 key) lives as long as the store keeps that
/// source, as the facts memo's rows did; a partition with no holder, and the space's other partitions, stay.
#[test]
fn a_held_partition_goes_with_its_holder() {
    let (path, c) = store("holder");
    let store = crate::content_store::ContentStore::open(&path).unwrap();
    let text = b"rerail/holder-test\0anchor";
    let key = crate::content_store::HashKey::sha256(text);
    let source = store.put_source_hashed(text, key, &[]).unwrap();
    let holder = key.sha256_bytes().unwrap();
    store.queue_kept(SPACE, vec![put("held", 7, 1, flat(&[1, 1])), holder_put(7, holder, None), put("free", 8, 2, flat(&[2, 2]))]);
    store.written().unwrap();
    assert_eq!(store.collect_kept_facts().unwrap(), 0, "its holder kept: nothing to collect");
    c.execute("DELETE FROM source_objects WHERE source_id=?1", [source.raw()]).unwrap();
    assert_eq!(store.collect_kept_facts().unwrap(), 1, "the space rewritten");
    assert_eq!(read(&path, &c).iter().map(|e| e.0.as_str()).collect::<Vec<_>>(), ["free"], "the held partition and its holder gone");
    assert_eq!(store.collect_kept_facts().unwrap(), 0);
    // A partition held by a plan goes once its plan is dead, though its source stays.
    let plan = [0x33u8; 32];
    let kept = store.put_source_hashed(text, key, &[]).unwrap();
    store.queue_kept(SPACE, vec![put("planned", 9, 3, flat(&[3, 3])), holder_put(9, holder, Some(plan))]);
    store.written().unwrap();
    set_plans(&c, |_| None, &[(plan, true)]);
    assert_eq!(store.collect_kept_facts().unwrap(), 0, "its plan live, its source kept");
    set_plans(&c, |_| Some(false), &[]);
    assert_eq!(store.collect_kept_facts().unwrap(), 1);
    assert_eq!(read(&path, &c).iter().map(|e| e.0.as_str()).collect::<Vec<_>>(), ["free"], "the plan's partition gone");
    assert!(store.source_by_hash(key).unwrap() == Some(kept), "its source stays");
    // A partition held by a plan alone (`plan_holder_put`, no source) stays while its plan lives, and goes with it.
    let alone = [0x44u8; 32];
    store.queue_kept(SPACE, vec![put("alone", 10, 4, flat(&[4, 4])), crate::content_store::kept_facts::plan_holder_put(10, alone)]);
    store.written().unwrap();
    set_plans(&c, |_| None, &[(alone, true)]);
    assert_eq!(store.collect_kept_facts().unwrap(), 0, "its plan live");
    assert!(read(&path, &c).iter().any(|e| e.0 == "alone"));
    set_plans(&c, |_| None, &[(alone, false)]);
    assert_eq!(store.collect_kept_facts().unwrap(), 1);
    assert_eq!(read(&path, &c).iter().map(|e| e.0.as_str()).collect::<Vec<_>>(), ["free"], "the plan's partition gone");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// t33 step 3: a held partition is put whole (`HOLDER`): its user writes an entry without reading what it was (a run
/// writes inside its waves, decision 0104), and the writer drops the relations the partition kept that the new entry
/// has not, beside the space's other partitions, which stay.
#[test]
fn a_held_partition_is_put_whole() {
    let (path, c) = store("whole");
    let store = crate::content_store::ContentStore::open(&path).unwrap();
    let holder = [0x44u8; 32];
    store.queue_kept(SPACE, vec![put("a", 7, 1, flat(&[1, 1])), put("b", 7, 2, flat(&[2, 2])), holder_put(7, holder, None), put("b", 8, 3, flat(&[3, 3]))]);
    store.written().unwrap();
    let parts = |path: &Path, c: &Connection| read(path, c).iter().map(|e| (e.0.clone(), e.1)).collect::<Vec<_>>();
    let named = |v: &[(&str, i64)]| v.iter().map(|(r, p)| (r.to_string(), *p)).collect::<Vec<_>>();
    assert_eq!(parts(&path, &c), named(&[("\0holder", 7), ("a", 7), ("b", 7), ("b", 8)]));
    store.queue_kept(SPACE, vec![put("a", 7, 4, flat(&[4, 4])), holder_put(7, holder, None)]);
    store.written().unwrap();
    assert_eq!(parts(&path, &c), named(&[("\0holder", 7), ("a", 7), ("b", 8)]), "partition 7's `b` gone, partition 8's kept");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// A reader whose rows a merge of this process's own writer replaced since it read them (between its rows and their
/// files, in a run's waves) opens the space by the rows this process holds, which its writer updated: not from the
/// store (SQL inside the waves, refused by `RERAIL_SQL_STRICT`). Here the store's chain rows are deleted behind the
/// process, so only its own rows can open it.
#[test]
fn rows_this_processs_merge_replaced_open_by_the_rows_it_holds() {
    let (path, c) = store("own-merge");
    let store = crate::content_store::ContentStore::open(&path).unwrap();
    store.queue_kept(SPACE, vec![put("a", 0, 1, flat(&[1, 1]))]);
    store.written().unwrap();
    store.preload_kept_state().unwrap();
    let held = store.kept_row(&SPACE).unwrap().expect("held");
    let names: Vec<String> = (0..=MAX_FILES).map(|i| format!("b{i}")).collect();
    for (i, n) in names.iter().enumerate() {
        store.queue_kept(SPACE, vec![put(n, 0, 2 + i as u64, flat(&[2, 2]))]);
        store.written().unwrap();
    }
    assert!(held.iter().any(|(_, name, _)| !space_dir(&path, &SPACE).join(name).exists()), "a merge removed a file the held rows name: {held:?}");
    let now = store.kept_row(&SPACE).unwrap().expect("the rows this process holds");
    assert_ne!(now, held);
    c.execute("DELETE FROM main.facts_chain", []).unwrap();
    let (opened, kept) = store.open_kept(&SPACE, held).unwrap().expect("opened by the rows this process holds");
    assert_eq!(opened, now);
    let rels: Vec<String> = kept.view().all().map(|k| k.key.rel.to_owned()).collect();
    assert_eq!(rels, std::iter::once("a".to_owned()).chain(names).collect::<Vec<_>>(), "every entry");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// Rows this process holds of a space are kept current by its own writer alone: another writer (another shared
/// object's in this process, or another process; here a connection of its own) commits, and its next write sweeps the
/// files the held rows name. Opened by those rows, the space is the store's last commit's, and the rows held are its.
#[test]
fn rows_another_writer_replaced_open_as_the_last_commit() {
    let (path, c) = store("foreign-writer");
    let store = crate::content_store::ContentStore::open(&path).unwrap();
    write(&path, &c, vec![put("a", 0, 1, flat(&[1, 1]))]);
    store.preload_kept_state().unwrap();
    let held = store.kept_row(&SPACE).unwrap().expect("held");
    // Past `MAX_FILES` its writes merge the chain's small files, the held rows' first file among them, and the write
    // after a merge sweeps the files it merged.
    let names: Vec<String> = (0..=MAX_FILES).map(|i| format!("b{i}")).collect();
    for (i, n) in names.iter().enumerate() {
        write(&path, &c, vec![put(n, 0, 2 + i as u64, flat(&[2, 2]))]);
    }
    let now = chain_rows(&c, &SPACE).unwrap();
    assert!(held.iter().any(|(_, name, _)| !space_dir(&path, &SPACE).join(name).exists()), "the held rows name a file the foreign write swept: {held:?}");
    assert_eq!(store.kept_row(&SPACE).unwrap().as_ref(), Some(&held), "the process still holds the rows it read");
    let (opened, kept) = store.open_kept(&SPACE, held).unwrap().expect("kept");
    assert_eq!(opened, now, "opened by the last commit's rows");
    let rels: Vec<String> = kept.view().all().map(|k| k.key.rel.to_owned()).collect();
    assert_eq!(rels, std::iter::once("a".to_owned()).chain(names).collect::<Vec<_>>(), "every entry the last commit keeps");
    assert_eq!(store.kept_row(&SPACE).unwrap(), Some(now), "the rows held are the last commit's");
}

/// The same, where the reader is inside a read transaction (a virtual table's statement reads the space as its
/// statement's transaction finds it): its connection reads its snapshot's rows however often it reads them, so they
/// are read on a connection of their own. Before, two policies' runs of one phase over one store failed now and then
/// ("a space's kept facts: No such file or directory", `rule_files_pass_their_own_tests`, decision 0677's fix 2).
#[test]
fn a_reader_inside_a_transaction_whose_files_a_commit_swept_reads_the_last_commits() {
    let (path, c) = store("swept-in-transaction");
    write(&path, &c, vec![put("p", 0, 1, flat(&[1, 10])), put("q", 0, 9, flat(&big_rows()))]);
    let reader = Connection::open(&path).unwrap();
    reader.execute_batch("BEGIN").unwrap();
    let stale = chain_rows(&reader, &SPACE).unwrap();
    write(&path, &c, vec![put("q", 0, 2, flat(&[3, 30]))]);
    write(&path, &c, vec![put("r", 0, 3, flat(&[2, 20]))]);
    assert!(stale.iter().all(|(_, name, _)| !space_dir(&path, &SPACE).join(name).exists()), "the stale rows' file swept");
    assert_eq!(chain_rows(&reader, &SPACE).unwrap(), stale, "the reader's snapshot names the swept file still");
    let (rows, kept) = KeptSpace::settle(&path, &reader, &SPACE, stale).unwrap().expect("the space");
    assert_eq!(rows, chain_rows(&c, &SPACE).unwrap(), "mapped by the last commit's rows");
    let view = kept.view();
    for (rel, digest) in [("p", 1), ("q", 2), ("r", 3)] {
        assert_eq!(view.get(&FactKey { rel, ident: &ID, part: 0 }).map(|k| k.digest), Some(digest), "{rel}");
    }
    reader.execute_batch("COMMIT").unwrap();
}

/// A file staged ahead of its wave's commit (`KeptStage`) under one run's object is kept by a sweep under another
/// object on the same machine (a writer's job outside a run): its stage holds the space's `STAGING_LOCK`, which no
/// object owns. With the staged set an object's, the sweep removed it before the commit linked it, and the chain named
/// a file gone.
#[test]
fn a_file_staged_under_one_object_is_kept_by_a_sweep_under_another() {
    use rerail_prof::code_rule_dsl::logic::profile::{Shared, shared_here, within};
    let (path, _c) = store("staged-objects");
    let machine = std::sync::Arc::clone(shared_here().machine());
    let staged = {
        let _a = within(Shared::on(&machine));
        stage_space(&path, &SPACE, &[], rerail_blocks::block::Flush::Os).unwrap()
    };
    let file = space_dir(&path, &SPACE).join(&staged.name);
    assert!(file.exists());
    {
        let _b = within(Shared::on(&machine));
        sweep(&space_dir(&path, &SPACE), &Vec::new());
    }
    assert!(file.exists(), "a staged file, unlinked yet, kept by another object's sweep");
    // Once a chain row names it, its stage is over (its lock let go): a sweep that names it no more removes it.
    let rows: ChainRows = vec![(1, staged.name.clone(), staged.tag)];
    drop(staged);
    sweep(&space_dir(&path, &SPACE), &rows);
    assert!(file.exists(), "a file a row names, kept");
    sweep(&space_dir(&path, &SPACE), &Vec::new());
    assert!(!file.exists(), "a linked file no row names, swept");
}

/// Rows that pack to more than `ROLL_FLOOR`: replaced, they roll the chain up into one file.
fn big_rows() -> Vec<i64> {
    (0..400_000i64).flat_map(|i| [(i * 7919) % 400_009, (i * 104_729) % 600_011]).collect()
}

/// A reader's rows can name a file a later commit swept: read before a write merged the chain into one file, and the
/// write after removed the file they name. The space is read by the rows read again (`KeptSpace::settle`), as the
/// store's last commit names its files; a file gone from the rows the store names still is corruption. Before, a
/// reader of a store other threads wrote failed now and then ("a space's kept facts: No such file or directory",
/// `rule_files_pass_their_own_tests`).
#[test]
fn a_reader_whose_files_a_commit_swept_reads_the_last_commits() {
    let (path, c) = store("swept");
    // `q`'s rows past `ROLL_FLOOR`, then replaced: the replaced rows outweigh the rest, so the chain rolls up into one
    // file (a write merges nothing while the chain keeps within `MAX_FILES`), and the next write sweeps the one
    // `stale` names.
    write(&path, &c, vec![put("p", 0, 1, flat(&[1, 10])), put("q", 0, 9, flat(&big_rows()))]);
    let stale = chain_rows(&c, &SPACE).unwrap();
    write(&path, &c, vec![put("q", 0, 2, flat(&[3, 30]))]);
    write(&path, &c, vec![put("r", 0, 3, flat(&[2, 20]))]);
    assert!(stale.iter().all(|(_, name, _)| !space_dir(&path, &SPACE).join(name).exists()), "the stale rows' file swept");
    assert!(KeptSpace::open(&path, &SPACE, &stale).is_err(), "the stale rows name a file that is gone");
    let (rows, kept) = KeptSpace::settle(&path, &c, &SPACE, stale).unwrap().expect("the space");
    assert_eq!(rows, chain_rows(&c, &SPACE).unwrap(), "mapped by the last commit's rows");
    let view = kept.view();
    for (rel, digest) in [("p", 1), ("q", 2), ("r", 3)] {
        assert_eq!(view.get(&FactKey { rel, ident: &ID, part: 0 }).map(|k| k.digest), Some(digest), "{rel}");
    }
    // A file the store's rows name, gone: corruption, not a loop.
    std::fs::remove_file(space_dir(&path, &SPACE).join(&rows[0].1)).unwrap();
    let err = KeptSpace::read(&path, &c, &SPACE).err().expect("a file the last commit names, gone");
    assert!(err.to_string().contains("a space's kept facts"), "{err}");
}

/// A collection sweeps the files its commit replaced once that commit is (`sweep_committed`), and another writer can
/// commit between the two (another shared object's in this process: a pack's policies run over one store). Swept by
/// the rows the collection committed, the other writer's newest file went, and every reader of the space found it
/// gone from the rows the store names ("a space's kept facts: No such file or directory", the react pack's split test
/// now and then). Swept by the store's last commit, read under its write lock, it stays; the files no commit names go.
#[test]
fn a_collections_sweep_keeps_what_a_later_commit_names() {
    let (path, c) = store("later-commit");
    write(&path, &c, vec![put("a", 0, 1, flat(&[1, 1]))]);
    // The collection's commit: the rows it would sweep by.
    let collected = chain_rows(&c, &SPACE).unwrap();
    // Another writer's commit after it: its file is one the collection's rows do not name.
    write(&path, &c, vec![put("b", 0, 2, flat(&[2, 2]))]);
    let now = chain_rows(&c, &SPACE).unwrap();
    let newest = &now.last().unwrap().1;
    assert!(!collected.iter().any(|(_, name, _)| name == newest), "the later commit's file, which the collection's rows miss");
    c.execute_batch("BEGIN IMMEDIATE").unwrap();
    super::sweep_committed(&path, &c, &SPACE).unwrap();
    c.execute_batch("COMMIT").unwrap();
    let named: Vec<String> = now.iter().map(|(_, name, _)| name.clone()).collect();
    let mut on_disk: Vec<String> = std::fs::read_dir(space_dir(&path, &SPACE)).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    on_disk.sort();
    let mut want = named.clone();
    want.sort();
    assert_eq!(on_disk, want, "every file the last commit names, and no other");
    let kept = KeptSpace::read(&path, &c, &SPACE).unwrap().expect("the space");
    let rels: Vec<String> = kept.view().all().map(|k| k.key.rel.to_owned()).collect();
    assert_eq!(rels, ["a", "b"]);
    // A space whose chain is gone keeps its directory while a file is staged in it, and loses it after.
    c.execute("DELETE FROM main.facts_chain WHERE space = ?1", [&SPACE[..]]).unwrap();
    let staged = space_dir(&path, &SPACE).join("s-0000000000000001.blk");
    let held = staging_lock(&space_dir(&path, &SPACE), true).unwrap();
    held.lock_shared().unwrap();
    std::fs::write(&staged, b"staged").unwrap();
    super::sweep_committed(&path, &c, &SPACE).unwrap();
    assert!(staged.exists(), "a staged file stays, and its directory");
    drop(held);
    super::sweep_committed(&path, &c, &SPACE).unwrap();
    assert!(!space_dir(&path, &SPACE).exists(), "a space with no file left loses its directory");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// A file staged ahead of its wave (`KeptStage`) outlives every sweep of its space until its commit, whatever context
/// or process sweeps: it holds the space's `STAGING_LOCK`, a file lock, where a set kept in one context's shared object
/// let a run in another context of the same process remove it, and its commit then named a file not there.
#[test]
fn a_staged_file_outlives_another_contexts_sweep_until_its_commit() {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("store.sqlite");
    let space = space_dir(&store, &[7; 32]);
    std::fs::create_dir_all(&space).unwrap();
    let staged = space.join(format!("{STAGED_PREFIX}00000000000000aa.blk"));
    let unnamed = space.join("c1-00000000000000bb.blk");
    std::fs::write(&staged, b"staged").unwrap();
    std::fs::write(&unnamed, b"rolled back").unwrap();
    let held = staging_lock(&space, true).unwrap();
    held.lock_shared().unwrap();
    // Another context's sweep (its own open of the lock, as another run's or process's is).
    sweep(&space, &ChainRows::default());
    assert!(staged.exists(), "a staged file whose run holds the lock is kept");
    assert!(!unnamed.exists(), "an unnamed file not staged is swept as before");
    drop_space_files(&store, &[7; 32]);
    assert!(staged.exists(), "a sweep through a dropped space keeps it too");
    drop(held);
    sweep(&space, &ChainRows::default());
    assert!(!staged.exists(), "with no run staging, a staged file no chain names is a crashed run's, swept");
    assert!(space.join(STAGING_LOCK).exists(), "the lock itself is never swept");
}

/// A collection's sweep after its commit reads the chain as it is then, under the write lock (`sweep_committed`): a
/// commit another context made after the collection's is named, and its file kept. Swept by the collection's own rows,
/// it was removed.
#[test]
fn a_sweep_after_a_commit_keeps_a_later_commits_file() {
    let (path, c) = store("sweep-committed");
    write(&path, &c, vec![put("p", 0, 1, KeptWhat::Rows(lent(&[(1, 10)])))]);
    let stale = chain_rows(&c, &SPACE).unwrap();
    // Another context's commit, after the collection's: a file the stale rows do not name. Big enough to be a file of
    // its own, not merged into the newest.
    let big: Vec<i64> = (0..100_000i64).flat_map(|i| [(i * 7919) % 100_003, (i * 104_729) % 150_001]).collect();
    write(&path, &c, vec![put("q", 0, 2, flat(&big))]);
    let now = chain_rows(&c, &SPACE).unwrap();
    let later: Vec<&String> = now.iter().map(|(_, n, _)| n).filter(|n| !stale.iter().any(|(_, s, _)| s == *n)).collect();
    assert!(!later.is_empty(), "the later commit named a file of its own: {now:?} after {stale:?}");
    let junk = space_dir(&path, &SPACE).join("c99-00000000000000cc.blk");
    std::fs::write(&junk, b"rolled back").unwrap();
    c.execute_batch("BEGIN IMMEDIATE").unwrap();
    let swept = sweep_committed(&path, &c, &SPACE).unwrap();
    c.execute_batch("COMMIT").unwrap();
    assert_eq!(swept, now, "the chain as it is now");
    for name in &later {
        assert!(space_dir(&path, &SPACE).join(name).exists(), "the later commit's {name} is kept");
    }
    assert!(!junk.exists(), "a file no row names is swept");
    assert_eq!(read(&path, &c).len(), 2, "both commits' entries read");
}

/// In the writer's batch, a space written twice: the first job's write merges the space's newest file into a new one,
/// uncommitted, and the second's sweeps by the chain as its transaction reads it only where it is the space's first
/// write of the transaction (`first_write_of_space`). Swept by those rows, the merged file went while the committed
/// chain still named it, and a reader on its own connection found it gone ("corrupt content store").
#[test]
fn a_second_write_in_one_batch_keeps_the_committed_chains_files() {
    let (path, c) = store("batch-second-write");
    write(&path, &c, vec![put("p", 0, 1, KeptWhat::Rows(lent(&[(1, 10)])))]);
    let committed = chain_rows(&c, &SPACE).unwrap();
    let cs = crate::content_store::ContentStore::open(&path).unwrap();
    let readable = |rows: &ChainRows| KeptSpace::open(&path, &SPACE, rows).map(|_| ()).map_err(|e| e.to_string());
    cs.in_one_transaction(|| {
        for (rel, d) in [("q", 2), ("r", 3)] {
            let mut connection = cs.connection.lock().unwrap();
            let t = crate::content_store::connection::begin(&mut connection, rusqlite::TransactionBehavior::Immediate).unwrap();
            write_space(&path, &t, &SPACE, vec![put(rel, 0, d, KeptWhat::Rows(lent(&[(d as i64, 1)])))], None).unwrap();
            t.commit().unwrap();
            // Another connection's reader: the last commit's chain, its files all there.
            let other = Connection::open(&path).unwrap();
            assert_eq!(chain_rows(&other, &SPACE).unwrap(), committed, "the batch has not committed");
            assert_eq!(readable(&committed), Ok(()), "the committed chain's files, after the batch's write of {rel}");
        }
    })
    .unwrap();
    let now = chain_rows(&c, &SPACE).unwrap();
    assert_ne!(now, committed, "the batch committed its writes");
    assert_eq!(read(&path, &c).len(), 3, "every write's entry");
    // The next transaction's first write sweeps what the batch replaced, by the chain it committed: what stays is that
    // chain's and the write's own (the newest file it merged goes at the write after).
    let batch: Vec<String> = now.iter().map(|(_, n, _)| n.clone()).collect();
    write(&path, &c, vec![put("s", 0, 4, KeptWhat::Rows(lent(&[(4, 1)])))]);
    let named: Vec<String> = chain_rows(&c, &SPACE).unwrap().into_iter().map(|(_, n, _)| n).collect();
    for f in files(&path) {
        assert!(named.contains(&f) || batch.contains(&f), "{f}: neither the chain's nor the batch's: {named:?} {batch:?}");
    }
    for (_, f, _) in &committed {
        assert!(named.contains(f) || !space_dir(&path, &SPACE).join(f).exists(), "{f}, which the batch replaced, is swept");
    }
}

/// A forked process's rows are mapped to the parent's atoms (decision 0170): a symbol column's value, and a node path
/// column's high 32 bits (decision 0722), its steps below kept as they are.
#[test]
fn a_node_path_columns_atom_is_mapped_and_its_steps_kept() {
    struct Rows(Vec<[i64; 3]>);
    impl rerail_blocks::packed::RowsIn for Rows {
        fn n(&self) -> usize {
            self.0.len()
        }
        fn arity(&self) -> usize {
            3
        }
        fn get(&self, r: usize, c: usize) -> i64 {
            self.0[r][c]
        }
    }
    let rows = Rows(vec![[7, 5 << 32 | 0b1011, 9], [8, 5 << 32 | 0b1, 9], [7, 6 << 32 | 0x7fff_ffff, 10]]);
    let map = |ids: &mut [i64]| -> StoreResult<()> {
        ids.iter_mut().for_each(|v| *v += 100);
        Ok(())
    };
    let mapped = Mapped::of(&rows, b"spi", &map).unwrap();
    use rerail_blocks::packed::RowsIn as _;
    let got: Vec<[i64; 3]> = (0..mapped.n()).map(|r| [mapped.get(r, 0), mapped.get(r, 1), mapped.get(r, 2)]).collect();
    assert_eq!(got, [[107, 105 << 32 | 0b1011, 9], [108, 105 << 32 | 0b1, 9], [107, 106 << 32 | 0x7fff_ffff, 10]]);
}

/// Decision 0741: a kept gather weighs the rows it will pack, not only the bytes it holds (a lent relation holds 64),
/// so a run's gather closes, and its rows are staged and packed, while the run goes on; a put replaced no longer
/// weighs. Atom columns are staged where the process is not forked (its ids are the store's), and left to the
/// commit where it is (they are mapped there).
#[test]
fn a_kept_gather_weighs_the_rows_it_packs_and_stages_atoms_unforked() {
    use crate::content_store::write_back::Gather;
    let mut g = KeptGather::default();
    g.add(SPACE, vec![put("p", 0, 1, flat(&(0..2_000).collect::<Vec<i64>>())), put("q", 0, 2, flat(&[2, 2]))]);
    assert_eq!(g.packing, 1_000 * 2 * 3 + 2 * 3, "about 3 bytes a value (`expected_bytes`)");
    assert_eq!(g.weight(), g.bytes() + g.packing);
    g.add(SPACE, vec![put("p", 0, 3, flat(&[5, 5]))]);
    assert_eq!(g.packing, 2 * 3 + 2 * 3, "p's earlier rows are not packed");
    let mut sym = put("s", 0, 4, flat(&[1, 2]));
    sym.types = b"is".to_vec();
    assert!(stages(&sym, false), "an atom column staged in a process that is not forked");
    assert!(!stages(&sym, true), "an atom column left to a forked process's commit");
    assert!(stages(&put("p", 0, 5, flat(&[1, 2])), true));
}

/// A lent relation whose underlying block grew past its prefix (a later writer sharing the relation appended rows after
/// the prefix was capped) writes only `rows()` rows, matching its `laid()` length.
#[test]
fn a_lent_prefix_writes_only_its_rows() {
    struct Prefix {
        inner: Box<dyn KeptRows>,
        rows: u32,
    }
    impl KeptRows for Prefix {
        fn relation(&self) -> &Relation {
            self.inner.relation()
        }
        fn rows(&self) -> u32 {
            self.rows
        }
        fn dead(&self) -> &[u64] {
            self.inner.dead()
        }
        fn levels(&self) -> &[u32] {
            self.inner.levels()
        }
        fn laid(&self) -> rerail_blocks::order::Laid {
            self.inner.laid().slice(0, self.rows)
        }
    }
    let (path, c) = store("lent-prefix");
    let full = lent(&[(1, 10), (2, 20), (3, 30), (4, 40)]);
    let prefix = Box::new(Prefix { inner: full, rows: 2 });
    write(&path, &c, vec![put("p", 0, 1, KeptWhat::Rows(prefix))]);
    let got = read(&path, &c);
    assert_eq!(got, vec![("p".into(), 0, 1, vec![vec![1, 10], vec![2, 20]])]);
}

/// Partitions governed by a `HOLDER` entry (`kept_entry::Entries`, e.g. `rerail.memo_layer`) share per-relation
/// `ident`s across partitions. `queue_kept` must not attach `READERS` records to `HOLDER` partitions, and
/// `collect_kept_facts` must govern `HOLDER` partitions atomically by their holder so a dead program's `READERS`
/// record can never delete an optional relation (`ml_out`) out of a held partition while leaving `ml_meta` behind.
#[test]
fn holder_partitions_are_never_partially_stripped_by_readers() {
    let (path, c) = store("holder-no-readers-strip");
    let cs = crate::content_store::ContentStore::open(&path).unwrap();
    let live_prog = [0x11u8; 32];
    let dead_prog = [0x22u8; 32];
    let shared_plan = [0x33u8; 32];
    let id_meta = [0x44u8; 32];
    let id_out = [0x55u8; 32];

    // Queue two HOLDER-governed partitions under two different bound `KeptReader` programs:
    // partition 1 (live_prog) writes only `meta`; partition 2 (dead_prog) writes `meta` + `out`.
    {
        let log = std::sync::Arc::new(ReaderLog::new(live_prog));
        let _bound = rerail_prof::code_rule_dsl::logic::profile::bind(KeptReader(Some(log)));
        cs.queue_kept(
            SPACE,
            vec![
                KeptPut { ident: id_meta, ..put("meta", 1, 1, flat(&[1, 10])) },
                plan_holder_put(1, shared_plan),
            ],
        );
    }
    {
        let log = std::sync::Arc::new(ReaderLog::new(dead_prog));
        let _bound = rerail_prof::code_rule_dsl::logic::profile::bind(KeptReader(Some(log)));
        cs.queue_kept(
            SPACE,
            vec![
                KeptPut { ident: id_meta, ..put("meta", 2, 2, flat(&[2, 20])) },
                KeptPut { ident: id_out, ..put("out", 2, 3, flat(&[3, 30])) },
                plan_holder_put(2, shared_plan),
            ],
        );
    }
    cs.written().unwrap();

    // `queue_kept` must not have written any `READERS` records for the HOLDER-governed puts.
    let kept = KeptSpace::open(&path, &SPACE, &chain_rows(&c, &SPACE).unwrap()).unwrap();
    assert_eq!(kept.view().of(READERS).count(), 0, "HOLDER partitions must not emit READERS records");

    // Now simulate an existing store that already has stray `READERS` records from before this fix:
    // `live_prog` names only `id_meta`; `dead_prog` names `id_meta` + `id_out`.
    let live_reader = ReaderLog::new(live_prog).put(&SPACE, [id_meta].into_iter()).unwrap();
    let dead_reader = ReaderLog::new(dead_prog).put(&SPACE, [id_meta, id_out].into_iter()).unwrap();
    cs.queue_kept(SPACE, vec![live_reader, dead_reader]);
    cs.written().unwrap();

    // Mark `dead_prog` as dead (while `shared_plan` stays live) and collect.
    set_plans(&c, |_| None, &[(dead_prog, false), (live_prog, true), (shared_plan, true)]);
    cs.collect_kept_facts().unwrap();

    let after = KeptSpace::open(&path, &SPACE, &chain_rows(&c, &SPACE).unwrap()).unwrap();
    let view = after.view();
    assert!(view.get(&FactKey { rel: "meta", ident: &id_meta, part: 2 }).is_some(), "part 2 meta kept");
    assert!(view.get(&FactKey { rel: "out", ident: &id_out, part: 2 }).is_some(), "part 2 out must not be stripped by dead READERS");
    assert!(view.get(&FactKey { rel: READERS, ident: &dead_prog, part: 0 }).is_none(), "dead READERS record still collected");
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}
