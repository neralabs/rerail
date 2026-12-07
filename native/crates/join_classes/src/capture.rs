//! A class capture: one run of a rule's class as the device form holds it (`ClassPart` records, the blocks its
//! relations lie in, the atoms' runs), with the walk's rows and the run's CPU of the walk and of setfix's class. The
//! class lab's input (`class-lab`): a class run again over the blocks where they lie, apart from the engine, its rows
//! against the walk's.
//!
//! A capture directory holds `blocks/`, each block once, named by its bytes' hash (`<hash>-<len>.blk`, the block's
//! file as `Block::map_file` maps it), and a file a capture (`<name>.cls`), little-endian:
//!
//! ```text
//! "RRCLS\0\0\x02"
//! rule (str), chain (u32 n, n str), head (u32 n, n × (u32 kind 0 slot 1 const, i64)), made (u32 n, n u32)
//! walk_ns, class_ns (u64)
//! blocks (u32 n, n × (str file, u32 kind))
//! parts (u32 n, n × (u32 block or NONE, ClassPart's bytes))
//! atoms' runs (u32 n, n × (u32 block, first, end, from, cap; u64 bytes_cap, slots, ends, strings, table, root offsets))
//! walked (u64 n, n i64: the walk's rows, a head's width each)
//! ```
//!
//! A str is a u32 length and its bytes. Nothing holds an address: a run's spans are offsets in its block.

use crate::device::ClassPart;
use rerail_blocks::atoms::Run;
use rerail_blocks::block::Block;
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};

// Its format: 3 since an emit's record holds its head's dedup (`ClassPart::dedup`, decision 0747); 4 since it holds
// its head's codec and packed key too (`ClassPart::keyed`); 5 since a record holds its lattice, its screen and the
// blocks it reads by descriptor (`ClassPart::lattice`, `screened`, `blk`: the last set by the run, `named_blocks`).
const MAGIC: &[u8; 8] = b"RRCLS\0\0\x05";
const NONE: u32 = u32::MAX;

/// A head column: a slot's value, or a constant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeadCol {
    Slot(usize),
    Const(i64),
}

/// A capture to write, its blocks where they lie.
pub struct Record<'a> {
    pub rule: &'a str,
    pub chain: &'a [&'a str],
    pub head: &'a [HeadCol],
    /// The head's columns of made texts (their values texts, compared as texts).
    pub made: &'a [usize],
    pub walk_ns: u64,
    pub class_ns: u64,
    pub parts: &'a [ClassPart],
    /// Each part's block (the one its record's offsets are in), none for a part that reads none.
    pub part_block: &'a [Option<&'a Block>],
    pub runs: &'a [(Run, &'a Block)],
    pub walked: &'a [i64],
}

/// A capture read, its blocks mapped from their files.
pub struct Capture {
    pub name: String,
    pub rule: String,
    pub chain: Vec<String>,
    pub head: Vec<HeadCol>,
    pub made: Vec<usize>,
    pub walk_ns: u64,
    pub class_ns: u64,
    pub blocks: Vec<Block>,
    pub parts: Vec<ClassPart>,
    pub part_block: Vec<Option<usize>>,
    /// The atoms' runs, their spans in their mapped blocks.
    pub runs: Vec<Run>,
    pub walked: Vec<i64>,
}

struct W(Vec<u8>);

impl W {
    fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn str(&mut self, s: &str) {
        self.u32(s.len() as u32);
        self.0.extend_from_slice(s.as_bytes());
    }
}

struct R<'b>(&'b [u8], &'b Path);

impl R<'_> {
    fn take(&mut self, n: usize) -> io::Result<&[u8]> {
        if self.0.len() < n {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, format!("{}: cut short", self.1.display())));
        }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Ok(a)
    }
    fn u32(&mut self) -> io::Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().expect("4 bytes")))
    }
    fn u64(&mut self) -> io::Result<u64> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().expect("8 bytes")))
    }
    fn str(&mut self) -> io::Result<String> {
        let n = self.u32()? as usize;
        String::from_utf8(self.take(n)?.to_vec()).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

/// A block's bytes' name in `blocks/`: their hash and length.
fn block_name(bytes: &[u8]) -> String {
    use std::hash::BuildHasher;
    let h = foldhash::quality::FixedState::with_seed(0x0C1A_55E5).hash_one(bytes);
    format!("{h:016x}-{}.blk", bytes.len())
}

/// Writes `r` as `<dir>/<name>.cls`, each of its blocks into `<dir>/blocks/` where no file holds it yet.
pub fn write(dir: &Path, name: &str, r: &Record<'_>) -> io::Result<PathBuf> {
    if r.part_block.len() != r.parts.len() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, format!("{name}: {} parts, {} parts' blocks", r.parts.len(), r.part_block.len())));
    }
    let bdir = dir.join("blocks");
    // The user's alone, as every mapped file's folder is (decision 0574): its reader maps the blocks there.
    rerail_blocks::mapped::make_folder(&bdir)?;
    // The record's blocks, each once (by where it lies), each its file's name and kind.
    let mut blocks: Vec<(*const u8, String, u32)> = Vec::new();
    let mut place = |b: &Block| -> io::Result<u32> {
        let at = b.base_ptr().cast_const();
        if let Some(k) = blocks.iter().position(|x| x.0 == at) {
            return Ok(k as u32);
        }
        let bytes = b.bytes(0, b.used());
        let file = block_name(bytes);
        let path = bdir.join(&file);
        if !path.exists() {
            let tmp = bdir.join(format!("{file}.tmp{}", std::process::id()));
            // The user's alone (0600, decision 0574) and frozen once whole: the reader maps it as it maps any block's file.
            let mut f = rerail_blocks::mapped::open_write(&tmp, true, true)?;
            f.write_all(bytes)?;
            rerail_blocks::mapped::mark_frozen(&f)?;
            std::fs::rename(&tmp, &path)?;
        }
        blocks.push((at, file, b.header().kind));
        Ok((blocks.len() - 1) as u32)
    };
    let pb: Vec<u32> = r.part_block.iter().map(|b| b.map_or(Ok(NONE), &mut place)).collect::<io::Result<_>>()?;
    let rb: Vec<u32> = r.runs.iter().map(|(_, b)| place(b)).collect::<io::Result<_>>()?;
    let mut w = W(MAGIC.to_vec());
    w.str(r.rule);
    w.u32(r.chain.len() as u32);
    r.chain.iter().for_each(|c| w.str(c));
    w.u32(r.head.len() as u32);
    for h in r.head {
        let (k, v) = match *h {
            HeadCol::Slot(s) => (0, s as i64),
            HeadCol::Const(v) => (1, v),
        };
        w.u32(k);
        w.u64(v as u64);
    }
    w.u32(r.made.len() as u32);
    r.made.iter().for_each(|&m| w.u32(m as u32));
    w.u64(r.walk_ns);
    w.u64(r.class_ns);
    w.u32(blocks.len() as u32);
    for (_, file, kind) in &blocks {
        w.str(file);
        w.u32(*kind);
    }
    w.u32(r.parts.len() as u32);
    for (p, &b) in r.parts.iter().zip(&pb) {
        w.u32(b);
        // SAFETY: a record is integers only, every byte of it a field's (`ClassPart`'s size asserted, no padding).
        w.0.extend_from_slice(unsafe { std::slice::from_raw_parts(std::ptr::from_ref(p).cast::<u8>(), size_of::<ClassPart>()) });
    }
    w.u32(r.runs.len() as u32);
    for ((run, b), &k) in r.runs.iter().zip(&rb) {
        let off = |p: *const u8| (p as u64).wrapping_sub(b.base_ptr() as u64);
        w.u32(k);
        for v in [run.first, run.end, run.from, run.cap] {
            w.u32(v);
        }
        for v in [run.bytes_cap, run.slots, off(run.ends.cast()), off(run.strings), off(run.table.cast()), off(run.root)] {
            w.u64(v);
        }
    }
    w.u64(r.walked.len() as u64);
    r.walked.iter().for_each(|&v| w.u64(v as u64));
    let path = dir.join(format!("{name}.cls"));
    std::fs::File::create(&path)?.write_all(&w.0)?;
    Ok(path)
}

fn is_safe_block_filename(name: &str) -> bool {
    if name.is_empty() || name.contains(['/', '\\', ':', '\0']) {
        return false;
    }
    let mut comps = Path::new(name).components();
    matches!(comps.next(), Some(std::path::Component::Normal(_))) && comps.next().is_none()
}

/// The capture in `path`, its blocks mapped from its directory's `blocks/`.
pub fn read(path: &Path) -> io::Result<Capture> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)?.read_to_end(&mut bytes)?;
    let bad = |what: &str| io::Error::new(io::ErrorKind::InvalidData, format!("{}: {what}", path.display()));
    let mut r = R(&bytes, path);
    if r.take(8)? != MAGIC {
        return Err(bad("not a class capture"));
    }
    let rule = r.str()?;
    let chain_n = r.u32()? as usize;
    if chain_n.saturating_mul(4) > r.0.len() {
        return Err(bad("chain count exceeds capture size"));
    }
    let chain = (0..chain_n).map(|_| r.str()).collect::<io::Result<Vec<_>>>()?;
    let head_n = r.u32()? as usize;
    if head_n.saturating_mul(12) > r.0.len() {
        return Err(bad("head count exceeds capture size"));
    }
    let head = (0..head_n)
        .map(|_| {
            let (k, v) = (r.u32()?, r.u64()? as i64);
            Ok(if k == 0 { HeadCol::Slot(v as usize) } else { HeadCol::Const(v) })
        })
        .collect::<io::Result<Vec<_>>>()?;
    let made_n = r.u32()? as usize;
    if made_n.saturating_mul(4) > r.0.len() {
        return Err(bad("made count exceeds capture size"));
    }
    let made = (0..made_n).map(|_| r.u32().map(|m| m as usize)).collect::<io::Result<Vec<_>>>()?;
    let (walk_ns, class_ns) = (r.u64()?, r.u64()?);
    let bdir = path.parent().unwrap_or(Path::new(".")).join("blocks");
    let blocks_n = r.u32()? as usize;
    if blocks_n.saturating_mul(8) > r.0.len() {
        return Err(bad("block count exceeds capture size"));
    }
    let blocks = (0..blocks_n)
        .map(|_| {
            let (file, kind) = (r.str()?, r.u32()?);
            if !is_safe_block_filename(&file) {
                return Err(bad("unsafe block filename (path traversal refused)"));
            }
            Block::map_file(&bdir.join(&file), kind, false)
        })
        .collect::<io::Result<Vec<_>>>()?;
    let parts_n = r.u32()? as usize;
    if parts_n.saturating_mul(4 + size_of::<ClassPart>()) > r.0.len() {
        return Err(bad("part count exceeds capture size"));
    }
    let mut parts = Vec::with_capacity(parts_n);
    let mut part_block = Vec::with_capacity(parts_n);
    for _ in 0..parts_n {
        let b = r.u32()?;
        part_block.push(if b == NONE { None } else { Some(Some(b as usize).filter(|&b| b < blocks.len()).ok_or_else(|| bad("a part's block past the blocks"))?) });
        let raw = r.take(size_of::<ClassPart>())?;
        // SAFETY: integers only, every bit pattern a value; read unaligned from the file's bytes.
        parts.push(unsafe { std::ptr::read_unaligned(raw.as_ptr().cast::<ClassPart>()) });
    }
    let runs_n = r.u32()? as usize;
    if runs_n.saturating_mul(20 + 48) > r.0.len() {
        return Err(bad("run count exceeds capture size"));
    }
    let mut runs = Vec::with_capacity(runs_n);
    for _ in 0..runs_n {
        let b = blocks.get(r.u32()? as usize).ok_or_else(|| bad("a run's block past the blocks"))?;
        let (first, end, from, cap) = (r.u32()?, r.u32()?, r.u32()?, r.u32()?);
        let (bytes_cap, slots, ends, strings, table, root) = (r.u64()?, r.u64()?, r.u64()?, r.u64()?, r.u64()?, r.u64()?);
        let reserved = b.reserved();
        let check_span = |off: u64, bytes_len: u64, align: usize, label: &str| -> io::Result<usize> {
            let off_usize = usize::try_from(off).map_err(|_| bad(label))?;
            let len_usize = usize::try_from(bytes_len).map_err(|_| bad(label))?;
            let span_end = off_usize.checked_add(len_usize).ok_or_else(|| bad(label))?;
            if span_end > reserved || !off_usize.is_multiple_of(align) {
                return Err(bad(label));
            }
            Ok(off_usize)
        };
        if end < first || first < from || end.saturating_sub(from) > cap {
            return Err(bad("run id bounds invalid"));
        }
        if !slots.is_power_of_two() {
            return Err(bad("run hash table slots not a power of two"));
        }
        let root_off = check_span(root, 1, 8, "run root offset out of block bounds")?;
        let ends_bytes = (cap as u64).checked_mul(8).ok_or_else(|| bad("run ends byte length overflow"))?;
        let ends_off = check_span(ends, ends_bytes, align_of::<u64>(), "run ends span out of block bounds")?;
        let strings_off = check_span(strings, bytes_cap, 1, "run strings span out of block bounds")?;
        let table_bytes = slots.checked_mul(8).ok_or_else(|| bad("run table byte length overflow"))?;
        let table_off = check_span(table, table_bytes, align_of::<u64>(), "run table span out of block bounds")?;
        let base = b.base_ptr().cast_const();
        // SAFETY: every offset + byte span and alignment was validated against `b.reserved()` above.
        let at = |o: usize| unsafe { base.add(o) };
        runs.push(Run {
            root: at(root_off),
            first,
            end,
            from,
            ends: at(ends_off).cast(),
            strings: at(strings_off),
            cap,
            bytes_cap,
            table: at(table_off).cast(),
            slots,
        });
    }
    let walked_n = usize::try_from(r.u64()?).map_err(|_| bad("walked count overflow"))?;
    if walked_n.saturating_mul(8) > r.0.len() {
        return Err(bad("walked count exceeds capture size"));
    }
    let walked = (0..walked_n).map(|_| r.u64().map(|v| v as i64)).collect::<io::Result<Vec<_>>>()?;
    let name = path.file_stem().map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    Ok(Capture { name, rule, chain, head, made, walk_ns, class_ns, blocks, parts, part_block, runs, walked })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// A capture written where a shell's umask leaves its folder group-searchable (775) reads back: its blocks' folder
    /// and files the user's alone, as the reader's mapping requires (decision 0574); a block written once for both.
    #[test]
    fn a_capture_written_reads_back_with_its_blocks() {
        let dir = std::env::temp_dir().join(format!("rerail-capture-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o775)).unwrap();
        let b = Block::anon(7, 4096);
        b.alloc(64, 8);
        // SAFETY: integers only, every bit pattern a value.
        let part: ClassPart = unsafe { std::mem::zeroed() };
        let r = Record { rule: "r", chain: &["Scan<Wave>"], head: &[HeadCol::Slot(0), HeadCol::Const(-4)], made: &[], walk_ns: 1, class_ns: 2, parts: &[part], part_block: &[Some(&b)], runs: &[], walked: &[3, -4] };
        for name in ["one", "two"] {
            let c = read(&write(&dir, name, &r).unwrap()).unwrap();
            assert_eq!((c.blocks.len(), c.part_block.as_slice(), c.walked.as_slice()), (1, &[Some(0)][..], &[3, -4][..]));
            assert_eq!(c.head, [HeadCol::Slot(0), HeadCol::Const(-4)]);
        }
        let files: Vec<_> = std::fs::read_dir(dir.join("blocks")).unwrap().map(|e| e.unwrap().path()).collect();
        assert_eq!(files.len(), 1, "{files:?}");
        assert_eq!(std::fs::metadata(&files[0]).unwrap().permissions().mode() & 0o777, 0o400);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn capture_read_rejects_traversal_oob_runs_and_huge_counts() {
        let dir = std::env::temp_dir().join(format!("rerail-capture-harden-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        // 1. Path traversal in block filename must be rejected with InvalidData.
        let mut w = W(MAGIC.to_vec());
        w.str("rule");
        w.u32(0); // chain
        w.u32(0); // head
        w.u32(0); // made
        w.u64(0); // walk_ns
        w.u64(0); // class_ns
        w.u32(1); // 1 block
        w.str("../escape.blk");
        w.u32(7);
        let p = dir.join("trav.cls");
        std::fs::write(&p, &w.0).unwrap();
        let err = read(&p).err().expect("path traversal must fail");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData, "path traversal must return InvalidData");

        // 2. Huge count (0xFFFF_FFFF) must fail fast with InvalidData instead of OOM.
        let mut w2 = W(MAGIC.to_vec());
        w2.str("rule");
        w2.u32(u32::MAX);
        let p2 = dir.join("oom.cls");
        std::fs::write(&p2, &w2.0).unwrap();
        let err2 = read(&p2).err().expect("huge chain count must fail");
        assert_eq!(err2.kind(), io::ErrorKind::InvalidData, "huge chain count must return InvalidData");

        // 3. OOB Run offset against a real mapped block must return InvalidData instead of UB.
        let b = Block::anon(7, 4096);
        b.alloc(64, 8);
        let part: ClassPart = unsafe { std::mem::zeroed() };
        let r = Record {
            rule: "r",
            chain: &[],
            head: &[],
            made: &[],
            walk_ns: 0,
            class_ns: 0,
            parts: &[part],
            part_block: &[Some(&b)],
            runs: &[],
            walked: &[],
        };
        let valid_path = write(&dir, "base", &r).unwrap();
        let mut bytes = std::fs::read(&valid_path).unwrap();
        // Rewrite trailing runs=0, walked=0 (12 bytes) to runs=1 with OOB root offset.
        let cut = bytes.len() - 12;
        bytes.truncate(cut);
        let mut tail = W(Vec::new());
        tail.u32(1); // runs = 1
        tail.u32(0); // block idx 0
        for v in [0u32, 1, 0, 1] {
            tail.u32(v);
        }
        // bytes_cap=16, slots=4, ends=0, strings=0, table=0, root=0xFFFF_0000 (OOB!)
        for v in [16u64, 4, 0, 0, 0, 0xFFFF_0000] {
            tail.u64(v);
        }
        tail.u64(0); // walked = 0
        bytes.extend_from_slice(&tail.0);
        let p3 = dir.join("oob_run.cls");
        std::fs::write(&p3, &bytes).unwrap();
        let err3 = read(&p3).err().expect("OOB run offset must fail");
        assert_eq!(err3.kind(), io::ErrorKind::InvalidData, "OOB run offset must return InvalidData");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
