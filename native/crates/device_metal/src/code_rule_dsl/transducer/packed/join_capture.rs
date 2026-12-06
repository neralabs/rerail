//! Join captures (the join lab's, its design's §3): a launch of the join program written as what it reads, so the
//! lab replays it apart from the engine. `RERAIL_JOIN_CAPTURE=<dir>` turns it on (read once a batch); a launch is
//! captured where one of the shapes its runs encoded (`Label`) does more work there than in any launch captured
//! before (by default: the rows of the inputs its stages read), or as `_ONLY=` (a text its labels hold) and `_MIN=`
//! (the least work) select. A capture past the size budget (`_MB=`, 2048 by default) is refused, and the profile
//! names it.
//!
//! What it writes, under `<dir>`:
//! - `blocks/<digest>.blk`: each anonymous block the launch reaches, its bytes up to its used length with its header
//!   frozen (`Block::map_file` maps it back), written once however many launches reach it. A block mapped from a file
//!   (the tape store's, the atoms') is not copied: the capture names its path.
//! - `w/<id>/wave.txt`: the launch: its program's format, the device that ran it (`cpu`, `metal`), its arguments, its chain's count offsets, the nine buffers
//!   `join_run` binds and its blocks' row (`blkd`), and each region it reaches (`region <name> <role> <base> <device base> <len> <kind> <source>`),
//!   its labels.
//! - `w/<id>/<name>.zst`: a region of the program's own (its descriptors, items, phases, control words, counts, the
//!   text arena) or a lease (memory a ledger holds with no block's header), as it was at the launch: its written
//!   pages' runs (`rerail_blocks::mem::written_runs`; a reservation of gigabytes is mostly never touched), each as its
//!   offset and length (u64s) then its bytes, zstd; the pages between read as fresh memory does. `<name>.after.zst`
//!   as the launch left it, and each written block's bytes after it as `blocks/<digest>.blk` (`after <name>
//!   <source>`).
//! - In `wave.txt`, each block it binds (decision 0749): `block <slot> <region> <offset>`, its region whole from its
//!   first byte and the bound buffer's offset in it; and `codes <slot> <digest>` for the binary's codes' directory. A
//!   replay binds each to the same slot: the program's references name blocks by descriptor and offset, so no word is
//!   bound again.
//! - `run.txt`: the run the captures are of (its working directory, arguments and `RERAIL_` settings), and
//!   `strata.txt`: what each stratum a captured launch ran made, by its identity across runs (a label's last word):
//!   the scalar replay runs the run again with the scalar joins and compares its strata's (`setfix::replay`).

use rerail_device::device::Buffer;
use std::collections::HashMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};

/// A run encoded into a batch: its shape (`rerail_join_shapes`), its rule, the work it does (its inputs' rows).
#[derive(Clone, Debug)]
pub(in crate::code_rule_dsl) struct Label {
    pub(in crate::code_rule_dsl) shape: String,
    pub(in crate::code_rule_dsl) rule: String,
    pub(in crate::code_rule_dsl) work: u64,
    /// Its stratum's identity across runs (`setfix::replay`): the scalar replay's link to the stratum.
    pub(in crate::code_rule_dsl) stratum: u64,
    /// Its stage records in this launch (a witness's write one of them): the lab finds them by their slots, a stage's
    /// rows out its next one's in.
    pub(in crate::code_rule_dsl) records: usize,
}

/// Where captures go, and what selects them (`RERAIL_JOIN_CAPTURE`, `_ONLY`, `_MIN`, `_MB`): read once a batch.
#[derive(Clone, Debug)]
pub(in crate::code_rule_dsl) struct Config {
    dir: PathBuf,
    /// The launches captured: those with a label whose shape or rule holds one of its comma-separated names.
    only: Option<String>,
    min: u64,
    budget: u64,
}

impl Config {
    pub(in crate::code_rule_dsl) fn from_env() -> Option<Config> {
        let set = crate::code_rule_dsl::logic::profile::bound::<CaptureDir>().0;
        let dir = match set {
            Some(d) => d,
            None => PathBuf::from(std::env::var_os("RERAIL_JOIN_CAPTURE").filter(|d| !d.is_empty())?),
        };
        let num = |k: &str, d: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        Some(Config { dir, only: std::env::var("RERAIL_JOIN_CAPTURE_ONLY").ok().filter(|s| !s.is_empty()), min: num("RERAIL_JOIN_CAPTURE_MIN", 0), budget: num("RERAIL_JOIN_CAPTURE_MB", 2048) << 20 })
    }
}

/// The process's captures so far, each directory's its own (runs capture beside each other, each bound to its own:
/// `capture_to`): each shape's best launch (its work, its capture), the launches each capture is best for, the
/// blocks written, the bytes written. Held machine-wide, a test's blocks were taken as written in the directory of
/// the test capturing beside it, whose regions then had no bytes.
#[derive(Default)]
struct Chosen(std::sync::Mutex<HashMap<PathBuf, ChosenState>>);

#[derive(Default)]
struct ChosenState {
    best: HashMap<String, (u64, u64)>,
    holds: HashMap<u64, usize>,
    blocks: std::collections::HashSet<u64>,
    bytes: u64,
    next: u64,
}

/// Where a run's captures go (`capture_to`), bound in its context: `RERAIL_JOIN_CAPTURE` where none is.
#[derive(Clone, Default)]
struct CaptureDir(Option<PathBuf>);

/// The caller's join launches captured under `dir` from its next batch on (`RERAIL_JOIN_CAPTURE`'s, set by a caller),
/// while the guard lives: bound in its run's context (its thread and the jobs taken there), not the machine's, which
/// every run of the process shares. Set on the machine, a test's capture took every launch of the tests beside it,
/// and kept taking them after it ended: their launches half written as it read them ("No such file or directory"),
/// later ones refused (`BackendFailure`), a crash on Linux's CPU device.
#[must_use = "the capture lasts while its guard lives"]
pub fn capture_to(dir: PathBuf) -> crate::code_rule_dsl::logic::profile::Bound {
    crate::code_rule_dsl::logic::native::setfix::replay::capture_to(dir.clone());
    // A capture of its own: none of the shapes, blocks or bytes of one before it in this directory taken as written.
    chosen().0.lock().unwrap_or_else(|e| e.into_inner()).insert(dir.clone(), ChosenState::default());
    crate::code_rule_dsl::logic::profile::bind(CaptureDir(Some(dir)))
}

/// One region a launch reaches: its role, its memory, and where its bytes are kept.
struct Region {
    name: String,
    role: &'static str,
    base: usize,
    len: usize,
    kind: u32,
    /// Its bytes' source: a block file (`blocks/<digest>.blk`), a mapped file (`file:<path>`), or its own runs
    /// (`<name>.zst`).
    source: String,
    /// Whether the launch may write it: its bytes after it are kept too.
    written: bool,
    /// Its bytes all mapped and all its user's (a pooled lease's asked bytes): kept whole, not as its written pages,
    /// which the system finds by whole pages (a lease that begins inside a page another holds is not found there).
    whole: bool,
    /// The region whose memory it is part of, and its offset there (`within <name> <parent> <offset>`): a buffer of
    /// the program's own that is a range of a block (a pooled region's lease, decision 0749). A replay lays the block
    /// out whole, as the kernels reach it, and this range in it.
    within: Option<(usize, usize)>,
}

impl Region {
    /// Its bytes kept as runs of its written pages (`<name>.zst`): a buffer of the program's own, or a lease.
    fn sparse(&self) -> bool {
        self.source.ends_with(".zst")
    }

    /// Its written pages' runs, as (offset, bytes).
    fn runs(&self) -> Vec<(usize, usize)> {
        if self.whole {
            return vec![(0, self.len)];
        }
        rerail_blocks::mem::written_runs(self.base, self.len)
    }

    /// Its bytes `at..at + n`.
    fn bytes(&self, at: usize, n: usize) -> &[u8] {
        // SAFETY: a run of the region's written pages, read while no work of the launch runs (before its submission,
        // after its completion).
        unsafe { std::slice::from_raw_parts((self.base + at) as *const u8, n) }
    }
}

/// A launch being captured: its directory, its regions; finished once the launch is done (`after`).
pub(in crate::code_rule_dsl) struct Pending {
    dir: PathBuf,
    root: PathBuf,
    regions: Vec<Region>,
}

/// The program's own buffers a launch binds, in `join_run`'s order, and the rest it reaches.
pub(in crate::code_rule_dsl) struct Reached<'a> {
    /// The program's own buffers, each with the bytes a pooled lease was asked for (`Held::asked`).
    pub(in crate::code_rule_dsl) binds: [(&'static str, &'a Buffer, Option<usize>); 10],
    /// The blocks it binds (decision 0749), by slot: each one's buffer, its descriptor and the buffer's offset in it.
    pub(in crate::code_rule_dsl) blocks: Vec<(&'a Buffer, u32, u64)>,
    /// Its top, with the bytes its pooled lease was asked for (`Held::asked`).
    pub(in crate::code_rule_dsl) top: Option<(&'a Buffer, Option<usize>)>,
    /// Its own buffers, each with the bytes a pooled lease was asked for (`Held::asked`): past them, its last user's.
    pub(in crate::code_rule_dsl) holds: Vec<(&'a Buffer, Option<usize>)>,
    pub(in crate::code_rule_dsl) text: Option<&'a Buffer>,
    pub(in crate::code_rule_dsl) table: Option<&'a Buffer>,
    /// Blocks and leases its jobs reach by address, each with whether it is written.
    pub(in crate::code_rule_dsl) uses: Vec<(&'a Buffer, bool)>,
    pub(in crate::code_rule_dsl) format: u32,
    pub(in crate::code_rule_dsl) args: [u32; 4],
    pub(in crate::code_rule_dsl) offsets: Vec<u64>,
}

fn digest(bytes: &[u8]) -> u64 {
    let mut h = rustc_hash::FxHasher::default();
    std::hash::Hasher::write(&mut h, bytes);
    std::hash::Hasher::finish(&h) ^ (bytes.len() as u64).rotate_left(32)
}

/// A region's written runs as `path` (each its offset and length, then its bytes; zstd): the bytes written.
fn write_runs(path: &Path, r: &Region, runs: &[(usize, usize)]) -> std::io::Result<u64> {
    let mut z = zstd::stream::write::Encoder::new(std::fs::File::create(path)?, 3)?;
    for &(at, n) in runs {
        z.write_all(&(at as u64).to_le_bytes())?;
        z.write_all(&(n as u64).to_le_bytes())?;
        z.write_all(r.bytes(at, n))?;
    }
    z.finish()?;
    Ok(std::fs::metadata(path)?.len())
}

/// The machine's state, locked.
fn chosen() -> std::sync::Arc<Chosen> {
    crate::code_rule_dsl::logic::profile::machine::<Chosen>()
}

/// Whether to capture a launch of `labels`, and its number: past the selection, the size budget refuses it.
fn choose(cfg: &Config, labels: &[Label]) -> Option<u64> {
    if let Some(only) = &cfg.only
        && !only.split(',').filter(|o| !o.is_empty()).any(|o| labels.iter().any(|l| l.shape.contains(o) || l.rule.contains(o)))
    {
        return None;
    }
    let chosen = chosen();
    let mut all = chosen.0.lock().unwrap_or_else(|e| e.into_inner());
    let st = all.entry(cfg.dir.clone()).or_default();
    if st.bytes >= cfg.budget {
        crate::code_rule_dsl::logic::profile::decision("a join capture refused: past its size budget (RERAIL_JOIN_CAPTURE_MB)", || format!("{} MB written", st.bytes >> 20));
        return None;
    }
    // Each shape once a count of stage records, at its most work in this launch (two runs of a launch may share a
    // shape): a run again from a later stage (an overflow's, an arena's, `complete`) has fewer records, so the stages
    // its first launch did not finish are captured too. Of launches of equal work, the last: one that parks gives way
    // to the one after it that finishes.
    let mut most: HashMap<String, u64> = HashMap::new();
    for l in labels.iter().filter(|l| l.work >= cfg.min) {
        let w = most.entry(format!("{} {}", l.shape, l.records)).or_default();
        *w = (*w).max(l.work);
    }
    let wins: Vec<(String, u64)> = most.into_iter().filter(|(s, w)| st.best.get(s).is_none_or(|b| *w >= b.0)).collect();
    if wins.is_empty() {
        return None;
    }
    let id = st.next;
    st.next += 1;
    let mut gone = Vec::new();
    for (shape, work) in wins {
        if let Some((_, old)) = st.best.insert(shape, (work, id)) {
            let n = st.holds.get_mut(&old).expect("a capture's count");
            *n -= 1;
            if *n == 0 {
                gone.push(old);
            }
        }
        *st.holds.entry(id).or_default() += 1;
    }
    for old in gone {
        st.holds.remove(&old);
        // No shape's best now: its launch goes (its blocks stay, shared).
        let _ = std::fs::remove_dir_all(wave_dir(cfg, old));
    }
    Some(id)
}

/// A capture's directory: the process's, so processes writing one directory keep apart.
fn wave_dir(cfg: &Config, id: u64) -> PathBuf {
    cfg.dir.join("w").join(format!("{}-{id:06}", std::process::id()))
}

/// Captures the launch `reach` reaches, its runs `labels`, where the selection takes it: its regions written as it is
/// about to run. `None`: not captured (or its writing failed, which the profile names).
pub(in crate::code_rule_dsl) fn before(cfg: &Config, labels: &[Label], reach: &Reached<'_>) -> Option<Pending> {
    let id = choose(cfg, labels)?;
    match write_before(cfg, id, labels, reach).and_then(|p| write_run(cfg).map(|()| p)) {
        Ok(p) => {
            // The strata its runs are of, whose records the scalar replay compares with its own (`setfix::replay`).
            crate::code_rule_dsl::logic::native::setfix::replay::captured(&cfg.dir, labels.iter().map(|l| l.stratum));
            Some(p)
        }
        Err(e) => {
            crate::code_rule_dsl::logic::profile::decision("a join capture not written", || format!("{e}"));
            let _ = std::fs::remove_dir_all(wave_dir(cfg, id));
            None
        }
    }
}

/// The run the captures are of, as the scalar replay runs it again (`<dir>/run.txt`, once a process): its working
/// directory, its arguments and its `RERAIL_` settings but the captures' own.
fn write_run(cfg: &Config) -> std::io::Result<()> {
    let path = cfg.dir.join("run.txt");
    if path.exists() {
        return Ok(());
    }
    let mut text = format!("cwd {}\n", std::env::current_dir()?.display());
    for a in std::env::args() {
        text.push_str(&format!("arg {a}\n"));
    }
    let mut vars: Vec<(String, String)> = std::env::vars().filter(|(k, _)| k.starts_with("RERAIL_") && !k.starts_with("RERAIL_JOIN_CAPTURE")).collect();
    vars.sort();
    for (k, v) in vars {
        text.push_str(&format!("env {k}={v}\n"));
    }
    std::fs::write(path, text)
}

/// An atoms directory's entry's bytes, and its run's reference's offset in it (`rerail_blocks::atoms::DirEntry`).

/// The block or lease `p` holds as region `r<n>`: a lease's written pages as its own runs,
/// a block mapped from a file by its path, any other block's used bytes as a block file (counted in `written`).
fn place(cfg: &Config, p: &rerail_blocks::ledger::Placed, w: bool, n: usize, written: &mut u64) -> std::io::Result<Region> {
    let name = format!("r{n}");
    if p.kind == 0 {
        return Ok(Region { source: format!("{name}.zst"), name, role: "lease", base: p.start, len: p.end - p.start, kind: 0, written: w, whole: false, within: None });
    }
    // Its used bytes: its top, or past it where it was laid out by its own writes, not bumped (an atoms block's
    // directory and atoms: its top its header's), to its last written page.
    let written_to = if p.path.is_none() { rerail_blocks::mem::written_runs(p.start, p.end - p.start).last().map_or(0, |&(at, n)| at + n) } else { 0 };
    let len = if p.top > 0 { p.top.max(written_to).min(p.end - p.start) } else { p.end - p.start };
    let source = match &p.path {
        Some(path) => format!("file:{}", path.display()),
        None => {
            within_budget(cfg, *written, len as u64)?;
            // SAFETY: the block's used bytes, before the launch.
            let bytes = unsafe { std::slice::from_raw_parts(p.start as *const u8, len) };
            let (source, n) = write_block(cfg, bytes)?;
            *written += n;
            source
        }
    };
    Ok(Region { name, role: "block", base: p.start, len, kind: p.kind, source, written: w, whole: false, within: None })
}

/// A buffer of the program's own as a region (`<name>.zst`), once. A pooled lease's, its `asked` bytes, kept whole
/// (all mapped; past them its last user's bytes, which no launch of this program reads); another's, its written pages.
fn own(regions: &mut Vec<Region>, name: String, role: &'static str, b: &Buffer, asked: Option<usize>) {
    let (base, len) = (b.contents() as usize, asked.map_or(b.length() as usize, |n| n.min(b.length() as usize)));
    if len == 0 || regions.iter().any(|r| r.base == base && r.len == len) {
        return;
    }
    // A range of a block's buffer (a pooled region's lease): the block first, whole, as the kernels reach it.
    let all = b.whole();
    let within = (b.offset() != 0 || b.length() != all.length()).then(|| {
        let wbase = all.contents() as usize;
        let p = regions.iter().position(|r| r.base == wbase && r.within.is_none()).unwrap_or_else(|| {
            let n = format!("r{}", regions.len());
            regions.push(Region { source: format!("{n}.zst"), name: n, role: "lease", base: wbase, len: all.length() as usize, kind: 0, written: true, whole: false, within: None });
            regions.len() - 1
        });
        (p, b.offset() as usize)
    });
    regions.push(Region { source: format!("{name}.zst"), name, role, base, len, kind: 0, written: true, whole: asked.is_some(), within });
}

/// The word at byte `o` of region `r`.
fn word(r: &Region, o: usize) -> usize {
    u64::from_ne_bytes(r.bytes(o, 8).try_into().expect("8 bytes")) as usize
}

fn write_before(cfg: &Config, id: u64, labels: &[Label], reach: &Reached<'_>) -> std::io::Result<Pending> {
    let dir = wave_dir(cfg, id);
    rerail_blocks::mapped::make_folder(&dir)?;
    rerail_blocks::mapped::make_folder(&cfg.dir.join("blocks"))?;
    let mut regions: Vec<Region> = Vec::new();
    for (role, b, asked) in reach.binds {
        own(&mut regions, role.to_owned(), role, b, asked);
    }
    if let Some((t, asked)) = reach.top {
        own(&mut regions, "top".into(), "top", t, asked);
    }
    for (i, &(h, asked)) in reach.holds.iter().enumerate() {
        own(&mut regions, format!("hold{i}"), "hold", h, asked);
    }
    if let Some(t) = reach.text {
        own(&mut regions, "text".into(), "text", t, None);
    }
    if let Some(t) = reach.table {
        own(&mut regions, "table".into(), "table", t, None);
    }
    // The blocks it binds (decision 0749), each whole from its first byte, as the kernels reach it: a region of the
    // program's own already (a lease's region), or the block the ledger places there. Its references name them by
    // descriptor and offset, the same in a replay, so no word is bound again. The binary's codes' directory is named
    // (`codes`), and a replay binds its own.
    let cd = rerail_tape_format::codes_dir::bytes();
    let mut written = 0u64;
    let mut unresolved = 0u64;
    let mut slots: Vec<(usize, usize, u64)> = Vec::new();
    let mut codes: Vec<usize> = Vec::new();
    // The slots it could not write: each its descriptor and why (`unresolved_in`).
    let mut unwritten: Vec<(usize, u32, String)> = Vec::new();
    for (k, &(b, d, off)) in reach.blocks.iter().enumerate() {
        let c = b.contents() as usize;
        // A device's own memory (a sparse buffer's private storage, the arena on Metal): the host cannot read it, and
        // its region is the program's own buffer's (`counts`), the same buffer.
        if c == 0 {
            let role = reach.binds.iter().find(|(_, o, _)| super::metal_join::same(o, b)).map(|(r, _, _)| *r);
            match role.and_then(|role| regions.iter().position(|r| r.within.is_none() && r.name == role)) {
                Some(i) => slots.push((k, i, off)),
                None => {
                    unresolved += 1;
                    unwritten.push((k, d, format!("device-only:{}", b.length())));
                }
            }
            continue;
        }
        let start = c - off as usize;
        if (cd.as_ptr() as usize..cd.as_ptr() as usize + cd.len()).contains(&start) {
            codes.push(k);
            continue;
        }
        let i = match regions.iter().position(|r| r.within.is_none() && r.base == start) {
            Some(i) => i,
            None => {
                let Some(p) = rerail_blocks::ledger::placed_outer(start).filter(|p| p.start == start) else {
                    unresolved += 1;
                    let at = rerail_blocks::ledger::placed_outer(start).map(|p| (p.start, p.end, p.kind));
                    unwritten.push((k, d, format!("at:{start:#x}+{off}:{at:x?}")));
                    continue;
                };
                regions.push(place(cfg, &p, false, regions.len(), &mut written)?);
                regions.len() - 1
            }
        };
        slots.push((k, i, off));
    }
    // What its jobs write: each region holding one written.
    for (b, w) in &reach.uses {
        let a = b.contents() as usize;
        if let Some(r) = regions.iter_mut().find(|r| r.within.is_none() && r.base <= a && a < r.base + r.len) {
            r.written |= *w;
        }
    }
    // The sparse regions' runs.
    for r in regions.iter().filter(|r| r.sparse()) {
        let runs = r.runs();
        within_budget(cfg, written, runs.iter().map(|&(_, n)| n as u64).sum())?;
        written += write_runs(&dir.join(&r.source), r, &runs)?;
    }
    // Words of a region of its own that point inside a region of its own or a lease (at most 64 MB: not a
    // reservation, whose range a pair of 32-bit values may fall in), at the host's address: an address its encoding
    // wrote (decision 0749: none is ever written to device memory), which a replay would read or write in the engine's
    // memory. A capture holds none. Its encoding writes its own buffers alone: a lease or a block a job reaches is
    // another's, written as far as its owner wrote it, and past that its last user's bytes (a lease is not zeroed),
    // which no launch reads.
    let mut unbound = 0u64;
    // Each region's, by the region it points into: its count and its first offsets (`unbound_in`).
    let mut unbound_in: Vec<(usize, usize, u64, Vec<(usize, usize)>)> = Vec::new();
    // Not the program's items or phases: their records are u32 words alone (`[u32; 4]`), never an address, but a pair
    // of them may fall in a region at a multiple of 2^32 (a reservation's piece: a hold at 120 << 32, which an item's
    // phase and segment 120 read as one word fell in).
    for (i, r) in regions.iter().enumerate().filter(|(_, r)| r.sparse() && !matches!(r.role, "lease" | "text" | "counts" | "block" | "items" | "phases")) {
        for (at, n) in r.runs() {
            for o in (at.next_multiple_of(8)..(at + n) / 8 * 8).step_by(8) {
                let a = word(r, o);
                if a < 1 << 32 {
                    continue;
                }
                // In a pooled region (decision 0749), only a lease's bytes: its header and the room no lease holds are
                // a block's (a pair of 32-bit values falls there: a size op's `op` and register 9).
                // Nor one at a multiple of 4 GB (the M3 maps blocks at `0xd_0000_0000`): a pair of 32-bit values, the
                // high one its base's top half, falls in it as an address would, and the two cannot be told apart.
                if let Some(t) = regions.iter().position(|t| t.base != 0 && t.base % (1 << 32) != 0 && t.len <= 64 << 20 && t.sparse() && t.base <= a && a < t.base + t.len)
                    && !(regions[t].role == "lease" && rerail_blocks::ledger::placed_at(a).is_some_and(|p| p.kind != 0))
                {
                    unbound += 1;
                    match unbound_in.iter_mut().find(|u| (u.0, u.1) == (i, t)) {
                        Some(u) => {
                            u.2 += 1;
                            if u.3.len() < 4 {
                                u.3.push((o, a));
                            }
                        }
                        None => unbound_in.push((i, t, 1, vec![(o, a)])),
                    }
                }
            }
        }
    }
    let mut w = std::io::BufWriter::new(std::fs::File::create(dir.join("wave.txt"))?);
    writeln!(w, "capture {id}")?;
    writeln!(w, "format {}", reach.format)?;
    // The device that ran it: its own working memory is laid out for it (the lab holds another engine's to its
    // outputs only).
    let device = rerail_accel_gpu::gpu::join::device().map_or("cpu", |d| if d.is_cpu() { "cpu" } else { "metal" });
    writeln!(w, "device {device}")?;
    // Whether its groups shared plain data within a dispatch (`UKL_SHARE`): where they did not, a phase's finisher
    // ran in a dispatch of its own (`UKL_CHAIN_LATER`), so its chain took more dispatches than a sharing engine's.
    writeln!(w, "shares {}", u8::from(rerail_accel::gpu::shared::join_shares_within_dispatch()))?;
    writeln!(w, "args {}", reach.args.map(|a| a.to_string()).join(" "))?;
    writeln!(w, "offsets {}", reach.offsets.iter().map(u64::to_string).collect::<Vec<_>>().join(" "))?;
    writeln!(w, "binds {}", reach.binds.map(|(r, _, _)| r).join(" "))?;
    writeln!(w, "unresolved {unresolved}")?;
    writeln!(w, "unbound {unbound}")?;
    for k in &codes {
        writeln!(w, "codes {k} {:016x}", digest(cd))?;
    }
    for (k, d, why) in &unwritten {
        writeln!(w, "unresolved_in {k} {d} {why}")?;
    }
    for &(k, i, off) in &slots {
        writeln!(w, "block {k} {} {off}", regions[i].name)?;
    }
    for (i, t, n, some) in &unbound_in {
        let some: Vec<String> = some.iter().map(|(o, a)| format!("{o}:{a:#x}")).collect();
        writeln!(w, "unbound_in {} {} {n} {}", regions[*i].name, regions[*t].name, some.join(" "))?;
    }
    for l in labels {
        writeln!(w, "label {} {} {} {:016x} {}", l.shape, l.rule.replace(' ', "_"), l.work, l.stratum, l.records)?;
    }
    for r in &regions {
        writeln!(w, "region {} {} {:#x} {} {} {}", r.name, r.role, r.base, r.len, r.kind, r.source)?;
    }
    for r in &regions {
        if let Some((p, at)) = r.within {
            writeln!(w, "within {} {} {at}", r.name, regions[p].name)?;
        }
    }
    w.flush()?;
    chosen().0.lock().unwrap_or_else(|e| e.into_inner()).entry(cfg.dir.clone()).or_default().bytes += written;
    Ok(Pending { dir, root: cfg.dir.clone(), regions })
}

/// Whether `more` bytes fit the capture's budget past what its launches wrote and this one has (`written`): else
/// an error, which abandons the launch's capture (its directory removed), the budget never passed by a before-image.
fn within_budget(cfg: &Config, written: u64, more: u64) -> std::io::Result<()> {
    let done = chosen().0.lock().unwrap_or_else(|e| e.into_inner()).get(&cfg.dir).map_or(0, |st| st.bytes);
    if done + written + more > cfg.budget {
        return Err(std::io::Error::other(format!("past the capture's budget of {} MB: {} MB written, {} MB more", cfg.budget >> 20, (done + written) >> 20, more >> 20)));
    }
    Ok(())
}

/// A block's used bytes as a block file (`blocks/<digest>.blk`), its header frozen at its length
/// (`rerail_blocks::block::freeze_copy`), once a directory: its source (`blocks/<digest>.blk`) and the bytes written
/// (0 where it was there). The bytes are read once, the digest the copy's: a block another thread writes meanwhile
/// is named by what was written.
fn write_block(cfg: &Config, bytes: &[u8]) -> std::io::Result<(String, u64)> {
    // A capture's frozen image of a block, for the lab alone
    let mut copy = bytes.to_vec();
    let d = digest(&copy);
    let source = format!("blocks/{d:016x}.blk");
    if !chosen().0.lock().unwrap_or_else(|e| e.into_inner()).entry(cfg.dir.clone()).or_default().blocks.insert(d) {
        return Ok((source, 0));
    }
    let path = cfg.dir.join(&source);
    if path.exists() {
        return Ok((source, 0));
    }
    rerail_blocks::block::freeze_copy(&mut copy);
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&tmp, &copy)?;
    std::fs::rename(&tmp, &path)?;
    Ok((source, copy.len() as u64))
}

impl Pending {
    /// The launch done: each region it may have written, as it left it.
    pub(in crate::code_rule_dsl) fn after(self) {
        if let Err(e) = self.write_after() {
            crate::code_rule_dsl::logic::profile::decision("a join capture's outputs not written", || format!("{e}"));
        }
    }

    fn write_after(&self) -> std::io::Result<()> {
        let mut w = std::fs::OpenOptions::new().append(true).open(self.dir.join("wave.txt"))?;
        // Its after-images, written whatever the budget (its before-images are), counted in it: a launch after is
        // refused past it.
        let cfg = Config { dir: self.root.clone(), only: None, min: 0, budget: u64::MAX };
        let mut written = 0u64;
        for r in self.regions.iter().filter(|r| r.written) {
            let source = if r.sparse() {
                let s = format!("{}.after.zst", r.name);
                written += write_runs(&self.dir.join(&s), r, &r.runs())?;
                s
            } else if r.source.starts_with("file:") {
                // A mapped file's block, written in place: its bytes after are the file's.
                continue;
            } else {
                // SAFETY: the block's used bytes, its launch done.
                let bytes = unsafe { std::slice::from_raw_parts(r.base as *const u8, r.len) };
                let (source, n) = write_block(&cfg, bytes)?;
                written += n;
                source
            };
            writeln!(w, "after {} {}", r.name, source)?;
        }
        writeln!(w, "done")?;
        chosen().0.lock().unwrap_or_else(|e| e.into_inner()).entry(self.root.clone()).or_default().bytes += written;
        Ok(())
    }
}
