//! Frozen integer columns: written once, at freeze, in the fewest bits their values need (MLDB's
//! `RawMappedIntTable`: one small descriptor, the encoding chosen by exact size).
//!
//! - `CONST`: every value is `base`. No bytes.
//! - `PACK`: `v - base` in `bits` bits, packed into 64-bit words (frame of reference).
//! - `RUNS`: runs of equal values: each run's value (`v - base`, `bits` bits) and its first position (`rbits`).
//!   A sorted column with repeats, as a canonical order's leading column is.
//! - `LINE`: `v - (base + i * slope / 2^16)`, less `rmin`, in `bits` bits (MLDB's `Predictor`): a column that grows
//!   with its position, as ids in canonical order do.
//! - `GROUPS` (decision 0456 K2): groups of 128 values, each its own minimum (`bits` bits, less `base`) and width;
//!   a value is its group's minimum and its residual, packed at the group's width from the group's bit offset (each
//!   group's width and offset one `rbits`-bit entry). The random-access counterpart of a delta varint: a sorted id
//!   column's 128 values span a small range, and a group that crosses a document costs that group alone.
//!
//! - `DICT` (decision 0622 step 4, MLDB's table): the column's distinct values, sorted, each less `base` in `bits` bits
//!   (`runs`, `nruns` of them), and each row's index among them in `rbits` bits (`data`). A column of few values
//!   spread wide (atoms, kinds, a few documents' ids): its codes take the bits its count needs, not its range. Taken
//!   for a relation's sealed chunks only (`choose_for_reads`), where it is smaller than every other encoding.
//!
//! Reads are arithmetic on the words: the same on a GPU, where a column is read for its bandwidth and the extra
//! instructions to decode it cost nothing.

use crate::block::Block;
use crate::refs::Span;
use crate::structure;

pub const CONST: u32 = 0;
pub const PACK: u32 = 1;
pub const RUNS: u32 = 2;
pub const LINE: u32 = 3;
pub const GROUPS: u32 = 4;
pub const DICT: u32 = 5;

/// A `GROUPS` group's values, as a shift.
const GROUP_LOG: u32 = 7;
const GROUP: usize = 1 << GROUP_LOG;
/// Bits of a group's width in its entry (widths 0..=64), below its offset.
const WIDTH_BITS: u32 = 7;

/// The encodings' names, by tag.
pub const TAG_NAMES: [&str; 6] = ["const", "pack", "runs", "line", "groups", "dict"];

/// Measurement aid: every read of a column's values, counted by the kind it reads (a sealed chunk's `IntCol` tag, or
/// a chunk not sealed: 4 bytes, 4 bytes under key runs, 8 bytes) and by how (a value alone, a gather's values, a
/// range's values, a search), with each gather's size. Counted only in builds with `test-hooks` and only while `ON`
/// (the lab's `RERAIL_COUNT_READS`): one relaxed load a read otherwise.
pub mod reads {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
    pub static ON: AtomicBool = AtomicBool::new(false);
    /// The kinds: the six tags, then a chunk not sealed.
    pub const KINDS: [&str; 9] = ["const", "pack", "runs", "line", "groups", "dict", "raw 4 bytes", "raw 4 bytes + runs", "raw 8 bytes"];
    pub const RAW4: usize = 6;
    pub const RAW4_RUNS: usize = 7;
    pub const RAW8: usize = 8;
    /// How: [values read alone, gathers, values gathered, ranges, values in ranges, searches].
    pub const HOW: [&str; 6] = ["single values", "gathers", "values gathered", "ranges", "values in ranges", "searches"];
    pub const SINGLE: usize = 0;
    pub const GATHER: usize = 1;
    pub const RANGE: usize = 3;
    pub const SEARCH: usize = 5;
    /// A gather's places: 1, 2, 3–8, 9–64, 65 or more.
    pub const SIZES: [&str; 5] = ["1", "2", "3-8", "9-64", "65+"];
    static COUNTS: [[AtomicU64; 6]; 9] = [const { [const { AtomicU64::new(0) }; 6] }; 9];
    static GATHERS: [[AtomicU64; 5]; 9] = [const { [const { AtomicU64::new(0) }; 5] }; 9];

    /// `n` values of kind `kind` read `how` (`SINGLE`, `RANGE`, `SEARCH`: a search counts once).
    #[inline(always)]
    pub fn note(kind: usize, how: usize, n: usize) {
        #[cfg(feature = "test-hooks")]
        if ON.load(Relaxed) {
            if how == RANGE {
                COUNTS[kind][RANGE].fetch_add(1, Relaxed);
                COUNTS[kind][RANGE + 1].fetch_add(n as u64, Relaxed);
            } else {
                COUNTS[kind][how].fetch_add(n as u64, Relaxed);
            }
        }
        #[cfg(not(feature = "test-hooks"))]
        let _ = (kind, how, n);
    }
    /// A gather of `n` places of kind `kind`.
    #[inline(always)]
    pub fn gathered(kind: usize, n: usize) {
        #[cfg(feature = "test-hooks")]
        if ON.load(Relaxed) {
            COUNTS[kind][GATHER].fetch_add(1, Relaxed);
            COUNTS[kind][GATHER + 1].fetch_add(n as u64, Relaxed);
            let b = match n { 0..=1 => 0, 2 => 1, 3..=8 => 2, 9..=64 => 3, _ => 4 };
            GATHERS[kind][b].fetch_add(1, Relaxed);
        }
        #[cfg(not(feature = "test-hooks"))]
        let _ = (kind, n);
    }
    /// The counts since the last take (zeroed): [kind][how], and [kind][gather size].
    pub fn take() -> ([[u64; 6]; 9], [[u64; 5]; 9]) {
        let mut c = [[0; 6]; 9];
        let mut g = [[0; 5]; 9];
        for k in 0..9 {
            for h in 0..6 {
                c[k][h] = COUNTS[k][h].swap(0, Relaxed);
            }
            for b in 0..5 {
                g[k][b] = GATHERS[k][b].swap(0, Relaxed);
            }
        }
        (c, g)
    }
    /// A chunk's reads and what its values are, by the chunk's address (its `IntCol`, or its column's `ColDir` for
    /// a column's chunks not sealed): `RERAIL_COUNT_READS`' census, a lock a read (a measurement, never timed).
    #[derive(Clone, Default, Debug)]
    pub struct Per {
        pub kind: usize,
        pub how: [u64; 6],
        /// The `ColDir` of a sealed chunk (`sealed_in`); its own address for a raw column.
        pub coldir: usize,
        pub stats: Option<super::ChunkStats>,
        /// What the reads were for (`within`).
        pub what: usize,
    }
    #[cfg(feature = "test-hooks")]
    pub(crate) static PER: std::sync::Mutex<Option<std::collections::HashMap<usize, Per>>> = std::sync::Mutex::new(None);
    /// Census entries whose address was used again (a chunk freed, another sealed there): kept apart.
    #[cfg(feature = "test-hooks")]
    pub(crate) static RETIRED: std::sync::Mutex<Vec<Per>> = std::sync::Mutex::new(Vec::new());
    /// Each column's name (`ColDir` address → relation and column), given before the report (`name_col`).
    #[cfg(feature = "test-hooks")]
    static NAMES: std::sync::Mutex<Option<std::collections::HashMap<usize, (String, usize)>>> = std::sync::Mutex::new(None);
    /// Each sealed chunk's column, given as it is sealed.
    #[cfg(feature = "test-hooks")]
    static SEALED: std::sync::Mutex<Option<std::collections::HashMap<usize, usize>>> = std::sync::Mutex::new(None);

    /// A chunk sealed at `col` (its `IntCol`) in column `dir`: a census entry at that address is another chunk's.
    pub fn sealed_in(col: usize, dir: usize) {
        #[cfg(feature = "test-hooks")]
        if ON.load(Relaxed) {
            SEALED.lock().unwrap().get_or_insert_with(Default::default).insert(col, dir);
            let mut per = PER.lock().unwrap();
            let per = per.get_or_insert_with(Default::default);
            for what in 0..4 {
                if let Some(old) = per.remove(&(col ^ (what << 60))) {
                    RETIRED.lock().unwrap().push(old);
                }
            }
        }
        #[cfg(not(feature = "test-hooks"))]
        let _ = (col, dir);
    }
    #[cfg(feature = "test-hooks")]
    thread_local! {
        /// The column whose sealed chunk was last found (`ColDir::sealed`): the chunk's column, for its census.
        static VIA: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        /// What the reads are for (`within`): 0 the joins' own, 1 a dedup check of a held row.
        static FOR: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }
    /// Reads until the guard drops counted as for `what` (2: an order built, 3: a wave settled), as `within`.
    pub fn tag(what: usize) -> Tag {
        #[cfg(feature = "test-hooks")]
        if ON.load(Relaxed) {
            return Tag(Some(FOR.replace(what)));
        }
        let _ = what;
        Tag(None)
    }
    /// `tag`'s guard: the reads' purpose before it, put back as it drops.
    pub struct Tag(Option<usize>);
    impl Drop for Tag {
        fn drop(&mut self) {
            #[cfg(feature = "test-hooks")]
            if let Some(old) = self.0 {
                FOR.set(old);
            }
        }
    }
    /// Reads inside `f` are counted as for `what` (1: a dedup check), apart from the others of their chunk.
    #[inline(always)]
    pub fn within<T>(what: usize, f: impl FnOnce() -> T) -> T {
        #[cfg(feature = "test-hooks")]
        if ON.load(Relaxed) {
            let old = FOR.replace(what);
            let r = f();
            FOR.set(old);
            return r;
        }
        let _ = what;
        f()
    }
    /// A sealed chunk of column `dir` found, to be read.
    #[inline(always)]
    pub fn via(dir: usize) {
        #[cfg(feature = "test-hooks")]
        if ON.load(Relaxed) {
            VIA.set(dir);
        }
        #[cfg(not(feature = "test-hooks"))]
        let _ = dir;
    }
    /// Column `dir` is column `c` of `rel`.
    pub fn name_col(dir: usize, rel: &str, c: usize) {
        #[cfg(feature = "test-hooks")]
        NAMES.lock().unwrap().get_or_insert_with(Default::default).insert(dir, (rel.to_string(), c));
        #[cfg(not(feature = "test-hooks"))]
        let _ = (dir, rel, c);
    }
    /// `n` values of the chunk at `at` (kind `kind`) read `how`; `stats` makes its stats at its first read.
    #[inline(always)]
    pub fn note_at(at: usize, kind: usize, how: usize, n: usize, stats: impl FnOnce() -> Option<super::ChunkStats>) {
        #[cfg(feature = "test-hooks")]
        if ON.load(Relaxed) {
            note(kind, how, n);
            note_per(at, kind, how, n, stats);
        }
        #[cfg(not(feature = "test-hooks"))]
        let _ = (at, kind, how, n, stats);
    }
    /// A gather of `n` places of the chunk at `at`.
    #[inline(always)]
    pub fn gathered_at(at: usize, kind: usize, n: usize, stats: impl FnOnce() -> Option<super::ChunkStats>) {
        #[cfg(feature = "test-hooks")]
        if ON.load(Relaxed) {
            gathered(kind, n);
            note_per(at, kind, GATHER, n, stats);
        }
        #[cfg(not(feature = "test-hooks"))]
        let _ = (at, kind, n, stats);
    }
    #[cfg(feature = "test-hooks")]
    #[inline(never)]
    fn note_per(at: usize, kind: usize, how: usize, n: usize, stats: impl FnOnce() -> Option<super::ChunkStats>) {
        let what = FOR.get();
        let kind_traced = if kind >= RAW4 { true } else { std::env::var("RERAIL_COUNT_READS_TRACE_KINDS").is_ok_and(|v| v.split(',').any(|x| x.trim() == kind.to_string())) };
        if kind_traced && std::env::var("RERAIL_COUNT_READS_TRACE").is_ok_and(|v| v.split(',').any(|x| x.trim() == what.to_string())) {
            trace_sample(what * 16 + kind, n);
        }
        let mut per = PER.lock().unwrap();
        let e = per.get_or_insert_with(Default::default).entry(at ^ (what << 60)).or_insert_with(|| {
            // A sealed chunk's column: the one it was just found through, else the one it was sealed in.
            let coldir = if stats_is_sealed(kind) { VIA.get() } else { 0 };
            let coldir = if coldir != 0 { coldir } else { SEALED.lock().unwrap().as_ref().and_then(|m| m.get(&at).copied()).unwrap_or(at) };
            Per { kind, how: [0; 6], coldir, stats: stats(), what }
        });
        match how {
            GATHER => {
                e.how[GATHER] += 1;
                e.how[GATHER + 1] += n as u64;
            }
            RANGE => {
                e.how[RANGE] += 1;
                e.how[RANGE + 1] += n as u64;
            }
            _ => e.how[how] += n as u64,
        }
    }
    #[cfg(feature = "test-hooks")]
    fn stats_is_sealed(kind: usize) -> bool {
        kind < RAW4
    }
    /// One in 2,000 untagged raw reads: its call chain's setfix frames, counted (`report_traces`).
    #[cfg(feature = "test-hooks")]
    static TRACES: std::sync::Mutex<Option<(u64, std::collections::HashMap<String, u64>)>> = std::sync::Mutex::new(None);
    #[cfg(feature = "test-hooks")]
    fn trace_sample(what: usize, n: usize) {
        let mut t = TRACES.lock().unwrap();
        let t = t.get_or_insert_with(Default::default);
        t.0 += n as u64;
        if t.0 < 2000 {
            return;
        }
        t.0 = 0;
        let bt = std::backtrace::Backtrace::force_capture().to_string();
        let frames: Vec<String> = bt.lines().map(str::trim).filter(|l| l.contains(": ") && !l.starts_with("at ")).filter_map(|l| l.split_once(": ").map(|(_, f)| f.to_string()))
            .filter(|f| f.contains("setfix") || f.contains("facts::rows"))
            .map(|f| { let mut d = 0; f.chars().filter(|&c| { if c == '<' { d += 1 } let keep = d == 0; if c == '>' { d -= 1 } keep && c != '>' }).collect::<String>() })
            .map(|f| f.replace("rerail_setfix::code_rule_dsl::logic::native::setfix::", "").replace("rerail_facts_base::code_rule_dsl::facts::", ""))
            .filter(|f| !f.starts_with("{{closure}}") || true)
            .take(6).collect();
        *t.1.entry(format!("[{} {}] {}", what / 16, KINDS[what % 16], frames.join(" <- "))).or_insert(0) += 2000;
    }
    /// The sampled call chains of untagged raw reads, most first (cleared).
    pub fn report_traces() -> String {
        #[cfg(feature = "test-hooks")]
        {
            let (_, m) = TRACES.lock().unwrap().take().unwrap_or_default();
            let mut v: Vec<_> = m.into_iter().collect();
            v.sort_by_key(|x| std::cmp::Reverse(x.1));
            v.iter().take(30).map(|(f, n)| format!("      trace ~{n}: {f}\n")).collect()
        }
        #[cfg(not(feature = "test-hooks"))]
        {
            String::new()
        }
    }
    /// The census since the last take, a line a relation's column and kind: its chunks, values, bytes, reads, and
    /// its values' shape (each chunk's, weighted by its reads). Cleared.
    pub fn report_census() -> String {
        #[cfg(feature = "test-hooks")]
        {
            let mut all: Vec<Per> = PER.lock().unwrap().take().unwrap_or_default().into_values().collect();
            all.extend(std::mem::take(&mut *RETIRED.lock().unwrap()));
            let names = NAMES.lock().unwrap().take().unwrap_or_default();
            SEALED.lock().unwrap().take();
            #[derive(Default)]
            struct Agg { chunks: u64, values: u64, bytes: u64, raw_bytes: u64, how: [u64; 6], w: [f64; 9], wsum: f64 }
            let mut by: std::collections::BTreeMap<(String, usize, usize, usize), Agg> = Default::default();
            for p in &all {
                let (rel, c) = names.get(&p.coldir).cloned().unwrap_or_else(|| ("(unnamed: freed before the run's end)".to_string(), 99));
                let a = by.entry((rel, c, p.kind, p.what)).or_default();
                a.chunks += 1;
                for h in 0..6 {
                    a.how[h] += p.how[h];
                }
                if let Some(st) = &p.stats {
                    a.values += st.n as u64;
                    a.bytes += st.bytes as u64;
                    a.raw_bytes += st.raw_bytes as u64;
                    let reads = (p.how[SINGLE] + p.how[GATHER + 1] + p.how[RANGE + 1]).max(1) as f64;
                    let f = [st.bits as f64, st.group_width, st.distinct as f64, st.range_bits as f64, st.sorted as u8 as f64, st.mean_step, st.pack_bits as f64, st.dict_bits as f64, st.n as f64];
                    for (x, y) in a.w.iter_mut().zip(f) {
                        *x += y * reads;
                    }
                    a.wsum += reads;
                }
            }
            let mut rows: Vec<_> = by.into_iter().collect();
            let total = |a: &Agg| a.how[SINGLE] + a.how[GATHER + 1] + a.how[RANGE + 1];
            rows.sort_by_key(|(_, a)| std::cmp::Reverse(total(a)));
            let mut out = String::from("      census: relation col kind | chunks values bytes(raw) | singles gathers gathered ranges ranged searches | per chunk (by reads): n bits group_width distinct range_bits sorted mean_step pack_bits dict_bits\n");
            for ((rel, c, k, what), a) in rows {
                let rel = match what { 1 => format!("{rel} [dedup]"), 2 => format!("{rel} [order built]"), 3 => format!("{rel} [settle]"), _ => rel };
                let w = |i: usize| if a.wsum > 0.0 { a.w[i] / a.wsum } else { f64::NAN };
                out.push_str(&format!("      census: {rel} {c} {} | {} {} {}({}) | {} {} {} {} {} {} | {:.0} {:.1} {:.1} {:.0} {:.1} {:.2} {:.1} {:.1} {:.1}\n",
                    KINDS[k], a.chunks, a.values, a.bytes, a.raw_bytes, a.how[SINGLE], a.how[GATHER], a.how[GATHER + 1], a.how[RANGE], a.how[RANGE + 1], a.how[SEARCH],
                    w(8), w(0), w(1), w(2), w(3), w(4), w(5), w(6), w(7)));
            }
            out
        }
        #[cfg(not(feature = "test-hooks"))]
        String::new()
    }

    /// The counts as a table, a kind a line (kinds read at all).
    pub fn report() -> String {
        let (c, g) = take();
        let mut out = String::new();
        for k in 0..9 {
            if c[k].iter().all(|&x| x == 0) {
                continue;
            }
            out.push_str(&format!("      {:<20}", KINDS[k]));
            for h in 0..6 {
                out.push_str(&format!(" {} {:>11}", HOW[h], c[k][h]));
            }
            out.push_str(" | gathers of");
            for b in 0..5 {
                out.push_str(&format!(" {}: {}", SIZES[b], g[k][b]));
            }
            out.push('\n');
        }
        out
    }
}

/// What a sealed chunk's values are (`reads`' census): its size and encoding, and the shape of its values.
#[derive(Clone, Debug, Default)]
pub struct ChunkStats {
    pub n: usize,
    pub bytes: usize,
    /// The bytes its values held raw, 8 a value (a 4-byte column's half that).
    pub raw_bytes: usize,
    pub bits: u32,
    /// `GROUPS`: its groups' mean width.
    pub group_width: f64,
    pub distinct: usize,
    /// Bits its values' range takes (`max - min`).
    pub range_bits: u32,
    /// Its values non-decreasing.
    pub sorted: bool,
    /// The mean of |v[i+1] - v[i]|.
    pub mean_step: f64,
    /// Bits a value packed (`PACK`) and as a dictionary's code (`DICT`) would take.
    pub pack_bits: u32,
    pub dict_bits: u32,
}

impl IntCol {
    /// Its `ChunkStats` (its values decoded once).
    pub fn chunk_stats(&self) -> ChunkStats {
        let mut v = Vec::with_capacity(self.len());
        self.for_each(|x| v.push(x));
        let n = v.len();
        let (lo, hi) = (v.iter().copied().min().unwrap_or(0), v.iter().copied().max().unwrap_or(0));
        let range_bits = 64 - (hi.wrapping_sub(lo) as u64).leading_zeros();
        let sorted = v.windows(2).all(|w| w[0] <= w[1]);
        let mean_step = if n > 1 { v.windows(2).map(|w| (w[1] as f64 - w[0] as f64).abs()).sum::<f64>() / (n - 1) as f64 } else { 0.0 };
        let mut d = v.clone();
        d.sort_unstable();
        d.dedup();
        let distinct = d.len();
        let dict_bits = 64 - ((distinct.max(1) - 1) as u64).leading_zeros();
        let group_width = if self.tag == GROUPS {
            let dec = self.dec();
            let groups = n.div_ceil(GROUP);
            (0..groups).map(|k| (rd_bit(dec.runs, dec.entries + k * dec.rbits as usize, dec.rmask) & ((1 << WIDTH_BITS) - 1)) as f64).sum::<f64>() / groups.max(1) as f64
        } else {
            f64::NAN
        };
        ChunkStats { n, bytes: std::mem::size_of::<IntCol>() + 8 * (self.data.len() + self.runs.len()), raw_bytes: 8 * n, bits: self.bits, group_width, distinct, range_bits, sorted, mean_step, pack_bits: range_bits.max(1), dict_bits }
    }
}

structure! {
    pub struct IntCol {
        pub tag: u32,
        /// Bits a value (or a run's value, or a residual) takes.
        pub bits: u32,
        pub n: u32,
        /// `RUNS`: bits a run's first position takes, and the run count.
        pub rbits: u32,
        pub nruns: u32,
        pub pad: u32,
        pub base: i64,
        /// `LINE`: the slope, in 1/65,536ths a row, and the residuals' minimum.
        pub slope: i64,
        pub rmin: i64,
        /// Packed values (one spare word at the end, so a read never branches on a word boundary).
        pub data: Span<u64>,
        /// `RUNS`: packed first positions.
        pub runs: Span<u64>,
    }
}

fn bits_for(range: u64) -> u32 {
    64 - range.leading_zeros()
}

#[inline]
fn read(words: &[u64], i: usize, bits: u32) -> u64 {
    if bits == 0 {
        return 0;
    }
    let bit = i * bits as usize;
    let (w, sh) = (bit >> 6, bit & 63);
    let two = words[w] as u128 | (words[w + 1] as u128) << 64;
    let mask = if bits == 64 { u64::MAX } else { (1u64 << bits) - 1 };
    (two >> sh) as u64 & mask
}

/// Words `n` values of `bits` bits take, and the spare one.
fn words(n: usize, bits: u32) -> usize {
    (n * bits as usize).div_ceil(64) + 1
}

/// Values a piece of a parallel pass holds. A multiple of 64, so a piece's values pack into whole words of its own.
pub(crate) const PIECE: usize = 1 << 16;

/// The pieces of `0..n`, each `PIECE` values (the last the rest), run by `f` in parallel when there are several.
pub(crate) fn over_pieces<T: Send>(n: usize, f: impl Fn(std::ops::Range<usize>) -> T + Sync) -> Vec<T> {
    let k = n.div_ceil(PIECE).max(1);
    if k == 1 {
        return vec![f(0..n)];
    }
    use rayon::prelude::*;
    rerail_context::on_cores(|| (0..k).into_par_iter().map(|p| f(p * PIECE..((p + 1) * PIECE).min(n))).collect())
}

/// Packs `vals` (each under `2^bits`) into `out`, which is zero and `words(vals.len(), bits)` long.
pub fn pack_into(out: &mut [u64], vals: &[u64], bits: u32) {
    // SAFETY: `u64` and `i64` have one layout; the packer reads `v - 0` modulo 2^64, the same bits.
    let v = unsafe { std::slice::from_raw_parts(vals.as_ptr().cast::<i64>(), vals.len()) };
    pack_resid(out, v, Line { base: 0, slope: 0, rmin: 0 }, bits);
}

/// What a column's packed values are taken from: `v[i] - base - floor(i * slope / 2^16) - rmin`, modulo 2^64
/// (exact, as each is under `2^bits`). PACK is the line of slope 0.
#[derive(Clone, Copy)]
struct Line {
    base: i64,
    slope: i64,
    rmin: i64,
}

/// A column's values as the encoder reads them, in place (decision 0353 step 8): `len` values, value `i` by `at`.
/// A slice is one; a relation's column read where it lies, in an order, is another (`packed::ColRead`).
pub trait Vals: Sync {
    fn len(&self) -> usize;
    fn at(&self, i: usize) -> i64;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// The values from `from` on into `out` (`out.len()` of them): a pass's chunk read in one call, so values read
    /// where they lie through a reader (`packed::Part`) cost a call a chunk, not one a value.
    #[inline]
    fn read(&self, from: usize, out: &mut [i64]) {
        for (j, o) in out.iter_mut().enumerate() {
            *o = self.at(from + j);
        }
    }
}

/// Values a pass reads at a time (`each_in`).
pub(crate) const CHUNK: usize = 256;

/// `v`'s values at `r`, in order, read a chunk at a time (`Vals::read`): `f(i, value)` each.
#[inline]
pub(crate) fn each_in<V: Vals + ?Sized>(v: &V, r: std::ops::Range<usize>, mut f: impl FnMut(usize, i64)) {
    let mut buf = [0i64; CHUNK];
    let mut i = r.start;
    while i < r.end {
        let k = (r.end - i).min(CHUNK);
        v.read(i, &mut buf[..k]);
        for (j, &x) in buf[..k].iter().enumerate() {
            f(i + j, x);
        }
        i += k;
    }
}

impl Vals for [i64] {
    #[inline]
    fn len(&self) -> usize {
        <[i64]>::len(self)
    }
    #[inline]
    fn at(&self, i: usize) -> i64 {
        self[i]
    }
    #[inline]
    fn read(&self, from: usize, out: &mut [i64]) {
        out.copy_from_slice(&self[from..from + out.len()]);
    }
}

impl Vals for Vec<i64> {
    #[inline]
    fn len(&self) -> usize {
        Vec::len(self)
    }
    #[inline]
    fn at(&self, i: usize) -> i64 {
        self[i]
    }
    #[inline]
    fn read(&self, from: usize, out: &mut [i64]) {
        out.copy_from_slice(&self[from..from + out.len()]);
    }
}

impl<V: Vals + ?Sized> Vals for &V {
    #[inline]
    fn len(&self) -> usize {
        (**self).len()
    }
    #[inline]
    fn at(&self, i: usize) -> i64 {
        (**self).at(i)
    }
    #[inline]
    fn read(&self, from: usize, out: &mut [i64]) {
        (**self).read(from, out)
    }
}

/// Packs `v`'s values less `line` into `out` (zero, `words(v.len(), bits)` long), the residuals computed as they
/// are packed (no pass to a temporary). A piece of `PIECE` values is `PIECE * bits / 64` whole words, so pieces
/// are packed in parallel and share no word.
fn pack_resid<V: Vals + ?Sized>(out: &mut [u64], v: &V, line: Line, bits: u32) {
    if bits == 0 {
        return;
    }
    // A line of slope 0 is its base and minimum together: the packer with no line to subtract.
    let line = if line.slope == 0 { Line { base: line.base.wrapping_add(line.rmin), slope: 0, rmin: 0 } } else { line };
    let n = v.len();
    let full = n / PIECE;
    if full < 2 {
        return pack_piece(out, v, 0..n, line, bits);
    }
    use rayon::prelude::*;
    let per = PIECE * bits as usize / 64;
    let (head, rest) = out.split_at_mut(full * per);
    rerail_context::on_cores(|| {
        rayon::join(
            || head.par_chunks_mut(per).enumerate().for_each(|(k, o)| pack_piece(o, v, k * PIECE..(k + 1) * PIECE, line, bits)),
            || pack_piece(rest, v, full * PIECE..n, line, bits),
        )
    });
}

/// Packs `v`'s values at `r` (`r.start` a multiple of 64) into `out` from its first bit: a packer per width, and
/// per whether there is a line to subtract.
fn pack_piece<V: Vals + ?Sized>(out: &mut [u64], v: &V, r: std::ops::Range<usize>, line: Line, bits: u32) {
    macro_rules! widths {
        ($($b:literal)*) => {
            match (bits, line.slope != 0) {
                $(($b, false) => pack_fixed::<$b, false, V>(out, v, r, line),
                  ($b, true) => pack_fixed::<$b, true, V>(out, v, r, line),)*
                _ => unreachable!("{bits} bits"),
            }
        };
    }
    widths!(1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32
            33 34 35 36 37 38 39 40 41 42 43 44 45 46 47 48 49 50 51 52 53 54 55 56 57 58 59 60 61 62 63 64);
}

/// 64 values of `B` bits make `B` whole words, so a group of 64 is packed by a loop whose shifts and word
/// boundaries are constants once unrolled; the tail goes value by value.
#[inline(never)]
fn pack_fixed<const B: usize, const L: bool, V: Vals + ?Sized>(out: &mut [u64], v: &V, r: std::ops::Range<usize>, line: Line) {
    let from = r.start;
    // The line at the next value, `(from + j) * slope`, kept as a sum (the values go in order).
    let mut acc = from as i128 * line.slope as i128;
    let mut res = |x: i64| -> u64 {
        let x = x.wrapping_sub(line.base);
        if L {
            let t = (acc >> 16) as i64;
            acc += line.slope as i128;
            x.wrapping_sub(t).wrapping_sub(line.rmin) as u64
        } else {
            x as u64
        }
    };
    let n = r.len();
    let groups = n / 64;
    let mut buf = [0i64; 64];
    for g in 0..groups {
        let o: &mut [u64] = &mut out[g * B..g * B + B];
        v.read(from + g * 64, &mut buf);
        for (j, &x) in buf.iter().enumerate() {
            let x = res(x);
            let bit = j * B;
            let (w, sh) = (bit / 64, bit % 64);
            o[w] |= x << sh;
            if sh + B > 64 {
                o[w + 1] |= x >> (64 - sh);
            }
        }
    }
    let tail = &mut buf[..n - groups * 64];
    v.read(from + groups * 64, tail);
    for (i, &x) in (groups * 64..n).zip(tail.iter()) {
        let x = res(x);
        let bit = i * B;
        let (w, sh) = (bit / 64, bit % 64);
        out[w] |= x << sh;
        if sh + B > 64 {
            out[w + 1] |= x >> (64 - sh);
        }
    }
}

/// Appends values of `bits` bits to zeroed words from a bit position, a word stored once it is full. Words are
/// ORed in atomically, so writers starting at other positions in the same words (a parallel pass's pieces, whose
/// first and last words they may share) never lose bits.
struct BitW<'a> {
    out: &'a [std::sync::atomic::AtomicU64],
    w: usize,
    fill: u32,
    acc: u64,
    bits: u32,
}

impl BitW<'_> {
    fn new(out: &[std::sync::atomic::AtomicU64], bit: usize, bits: u32) -> BitW<'_> {
        BitW { out, w: bit / 64, fill: (bit % 64) as u32, acc: 0, bits }
    }

    #[inline]
    fn push(&mut self, x: u64) {
        use std::sync::atomic::Ordering::Relaxed;
        self.acc |= x << self.fill;
        let end = self.fill + self.bits;
        if end >= 64 {
            self.out[self.w].fetch_or(self.acc, Relaxed);
            self.w += 1;
            self.acc = if self.fill == 0 { 0 } else { x >> (64 - self.fill) };
            self.fill = end - 64;
        } else {
            self.fill = end;
        }
    }

    fn flush(self) {
        if self.fill > 0 {
            self.out[self.w].fetch_or(self.acc, std::sync::atomic::Ordering::Relaxed);
        }
    }
}

/// `words` as atomics, for writers that may share a word.
fn atomics(words: &mut [u64]) -> &[std::sync::atomic::AtomicU64] {
    // SAFETY: `AtomicU64` has `u64`'s size and alignment, and the borrow is exclusive.
    unsafe { &*(words as *mut [u64] as *const [std::sync::atomic::AtomicU64]) }
}

/// A column's encoding, chosen by exact size before anything is packed: so a block can be made exactly the size
/// of what it will hold, and each column packed straight into it.
#[derive(Clone, Copy, Debug)]
pub struct Choice {
    pub tag: u32,
    pub bits: u32,
    pub rbits: u32,
    pub nruns: u32,
    pub base: i64,
    pub slope: i64,
    pub rmin: i64,
    pub n: usize,
    pub data_words: usize,
    pub runs_words: usize,
}

impl Choice {
    /// The bytes it takes in a block, besides its descriptor.
    pub fn bytes(&self) -> usize {
        if self.tag == CONST { 0 } else { (self.data_words + self.runs_words) * 8 }
    }
}

/// A column chosen and packed, not yet placed: its descriptor's fields and its words.
pub struct Encoded {
    pub tag: u32,
    pub bits: u32,
    pub rbits: u32,
    pub nruns: u32,
    pub base: i64,
    pub slope: i64,
    pub rmin: i64,
    pub n: usize,
    pub data: Vec<u64>,
    pub runs: Vec<u64>,
}

impl Encoded {
    /// The bytes it takes in a block, besides its descriptor.
    pub fn bytes(&self) -> usize {
        if self.tag == CONST { 0 } else { (self.data.len() + self.runs.len()) * 8 }
    }
}

/// `v[i]`'s residual from the line through the first value at `slope`: `v[i] - (v[0] + i * slope / 2^16)`.
#[inline]
fn resid<V: Vals + ?Sized>(v: &V, slope: i64, i: usize) -> i128 {
    v.at(i) as i128 - (v.at(0) as i128 + ((i as i128 * slope as i128) >> 16))
}

/// The line's residuals over `v`: the words they pack in, their bits and their minimum, or `usize::MAX` words
/// when the line cannot beat `bits` a value. `sample` is the residuals' range at every 64th row (taken in the
/// range's read): it is within the full one, so when it already needs `bits`, the full pass is skipped. The pass
/// runs in pieces in parallel, in `i64` when `slope * n` and the values (`lo..=hi`) cannot overflow it
/// (vectorized), else in `i128`.
fn line_fit<V: Vals + ?Sized>(v: &V, slope: i64, bits: u32, lo: i64, hi: i64, sample: (i128, i128)) -> (usize, u32, i64) {
    let n = v.len();
    let no = (usize::MAX, 64, 0);
    let resid = |i: usize| resid(v, slope, i);
    let (slo, shi) = sample;
    if shi - slo > u64::MAX as i128 || bits_for((shi - slo) as u64) >= bits {
        return no;
    }
    let small = (slope as i128).abs() * n as i128 <= (1i128 << 62) && lo > -(1 << 61) && hi < 1 << 61;
    let parts = over_pieces(n, |r| {
        if small {
            let (v0, slope) = (v.at(0), slope);
            let (mut lo, mut hi, mut t) = (i64::MAX, i64::MIN, r.start as i64 * slope);
            each_in(v, r, |_, x| {
                let d = x - (v0 + (t >> 16));
                lo = lo.min(d);
                hi = hi.max(d);
                t += slope;
            });
            (lo as i128, hi as i128)
        } else {
            r.map(resid).fold((i128::MAX, i128::MIN), |(a, b), d| (a.min(d), b.max(d)))
        }
    });
    let (rlo, rhi) = parts.into_iter().fold((i128::MAX, i128::MIN), |(a, b), (c, d)| (a.min(c), b.max(d)));
    let range = rhi - rlo;
    if range > u64::MAX as i128 || rlo < i64::MIN as i128 {
        return no;
    }
    let lbits = bits_for(range as u64);
    (words(n, lbits), lbits, rlo as i64)
}

/// The least and greatest of `v`'s values at `r` (not empty).
#[inline]
fn range_of<V: Vals + ?Sized>(v: &V, r: std::ops::Range<usize>) -> (i64, i64) {
    let (mut a, mut b) = (i64::MAX, i64::MIN);
    each_in(v, r, |_, x| (a, b) = (a.min(x), b.max(x)));
    (a, b)
}

/// The groups of `GROUP` values in `r` (`r.start` a multiple of `GROUP`), each its range of positions.
fn groups_of(r: std::ops::Range<usize>) -> impl Iterator<Item = std::ops::Range<usize>> {
    let end = r.end;
    r.step_by(GROUP).map(move |g| g..(g + GROUP).min(end))
}

/// The runs that start in `r`: a position whose value differs from the one before it, and position 0.
fn runs_in<V: Vals + ?Sized>(v: &V, r: std::ops::Range<usize>) -> usize {
    if r.is_empty() {
        return 0;
    }
    let mut before = if r.start == 0 { None } else { Some(v.at(r.start - 1)) };
    let mut runs = 0;
    each_in(v, r, |_, x| {
        runs += usize::from(before != Some(x));
        before = Some(x);
    });
    runs
}

/// The smallest encoding of `v`: one pass for the range and the runs, one for the line's residuals (when a sample
/// says the line may win), each in pieces in parallel.
pub fn choose<V: Vals + ?Sized>(v: &V) -> Choice {
    choose_with(v, usize::MAX, false)
}

/// The runs past which `choose_for_reads` takes no `RUNS`: a read's search of their starts is then 5 steps at most.
pub const RUNS_FOR_READS: usize = 32;

/// `choose` for a column read at random, by position (a relation's sealed chunk, decision 0622): every read a few
/// words. `RUNS` only with few runs, its read a search of their starts; `GROUPS` holds long runs about as small, its
/// read three words. `DICT` where it is smaller than all of them, its read two words.
pub fn choose_for_reads<V: Vals + ?Sized>(v: &V) -> Choice {
    choose_with(v, RUNS_FOR_READS, true)
}

/// The most distinct values a `DICT` of `n` values `bits` wide (their range's) may have and still take fewer words
/// than `best`: over each code width `cb` below `bits`, the values its codes can name and the dictionary's words can
/// hold. 0 where none would.
fn dict_limit(n: usize, bits: u32, best: usize) -> usize {
    (1..bits.min(32))
        .filter(|&cb| words(n, cb) < best)
        .map(|cb| (1usize << cb).min((best - words(n, cb) - 1) * 64 / bits as usize))
        .max()
        .unwrap_or(0)
}

/// `v`'s distinct values, sorted, where there are `limit` or fewer (`None` past it: the count stops there).
/// `v`'s distinct values while there are at most `limit` of them, in an open table of frame `fr` (`Distinct`).
fn distinct_upto<'f, V: Vals + ?Sized>(fr: &'f crate::frame::Frame, v: &V, limit: usize) -> Option<Distinct<'f>> {
    if limit < 2 {
        return None;
    }
    let cap = (2 * limit + 2).next_power_of_two();
    let mut d = Distinct { slots: fr.zeroed(cap), full: fr.zeroed(cap), values: fr.vec_with(limit + 1), mask: cap - 1 };
    let mut i = 0;
    let mut buf = [0i64; CHUNK];
    while i < v.len() {
        let k = (v.len() - i).min(CHUNK);
        v.read(i, &mut buf[..k]);
        for &x in &buf[..k] {
            if d.insert(x) && d.values.len() > limit {
                return None;
            }
        }
        i += k;
    }
    Some(d)
}

/// A column's distinct values, each once, in an open table of a frame: each slot a value's place in `values` (as
/// found), `full` marking a slot taken.
struct Distinct<'f> {
    slots: &'f mut [u32],
    full: &'f mut [u8],
    values: crate::frame::FrameVec<'f, i64>,
    mask: usize,
}
impl Distinct<'_> {
    fn hash(x: i64) -> usize {
        ((x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32) as usize
    }
    /// Whether `x` is new.
    fn insert(&mut self, x: i64) -> bool {
        let mut i = Self::hash(x) & self.mask;
        while self.full[i] != 0 {
            if self.values[self.slots[i] as usize] == x {
                return false;
            }
            i = (i + 1) & self.mask;
        }
        self.full[i] = 1;
        self.slots[i] = self.values.len() as u32;
        self.values.push(x);
        true
    }
    fn len(&self) -> usize {
        self.values.len()
    }
    /// The values sorted, each slot then its value's rank among them (`code`).
    fn sort(&mut self, fr: &crate::frame::Frame) {
        let mut order = fr.collect(0..self.values.len() as u32);
        order.sort_unstable_by_key(|&k| self.values[k as usize]);
        let rank = fr.zeroed::<u32>(order.len());
        for (r, &k) in order.iter().enumerate() {
            rank[k as usize] = r as u32;
        }
        for (s, &f) in self.slots.iter_mut().zip(self.full.iter()) {
            if f != 0 {
                *s = rank[*s as usize];
            }
        }
        self.values.sort_unstable();
    }
    /// Once sorted, its codes: plain slices, read by the pieces in parallel.
    fn codes(&self) -> Codes<'_> {
        Codes { slots: self.slots, values: &self.values, mask: self.mask }
    }
}

/// A sorted `Distinct`'s table, read: each value's rank among the values.
#[derive(Clone, Copy)]
struct Codes<'a> {
    slots: &'a [u32],
    values: &'a [i64],
    mask: usize,
}
impl Codes<'_> {
    fn code(&self, x: i64) -> u64 {
        let mut i = Distinct::hash(x) & self.mask;
        while self.values[self.slots[i] as usize] != x {
            i = (i + 1) & self.mask;
        }
        u64::from(self.slots[i])
    }
}

fn choose_with<V: Vals + ?Sized>(v: &V, max_runs: usize, dict: bool) -> Choice {
    let n = v.len();
    let none = Choice { tag: CONST, bits: 0, rbits: 0, nruns: 0, base: 0, slope: 0, rmin: 0, n, data_words: 1, runs_words: 0 };
    if n == 0 {
        return none;
    }
    // The line through the first and last values (LINE's slope), known before any pass.
    let slope = if n > 1 { (((v.at(n - 1) as i128 - v.at(0) as i128) << 16) / (n as i128 - 1)) as i64 } else { 0 };
    // The range and the run count in one branch-free pass a piece (vectorized), and the line's residuals at
    // every 64th row (LINE's sample) in the same read.
    // The range a group at a time (a piece is whole groups): `GROUPS`' widths, summed, and its minima's range come
    // from the same read.
    let parts = over_pieces(n, |r| {
        let (mut a, mut b, mut gbits, mut ghi) = (i64::MAX, i64::MIN, 0usize, i64::MIN);
        for g in groups_of(r.clone()) {
            let len = g.len();
            let (x, y) = range_of(v, g);
            (a, b, ghi) = (a.min(x), b.max(y), ghi.max(x));
            gbits += len * bits_for((y as i128 - x as i128) as u64) as usize;
        }
        let runs = runs_in(v, r.clone());
        let sample = (r.start.div_ceil(64) * 64..r.end).step_by(64).map(|i| resid(v, slope, i)).fold((i128::MAX, i128::MIN), |(a, b), d| (a.min(d), b.max(d)));
        (a, b, runs, sample, gbits, ghi)
    });
    let (lo, hi, nruns, sample, gbits, ghi) = parts.into_iter().fold(
        (i64::MAX, i64::MIN, 0, (i128::MAX, i128::MIN), 0, i64::MIN),
        |(a, b, r, s, g, h), (c, d, t, u, gb, gh)| (a.min(c), b.max(d), r + t, (s.0.min(u.0), s.1.max(u.1)), g + gb, h.max(gh)),
    );
    if lo == hi {
        return Choice { base: lo, ..none };
    }
    let bits = bits_for((hi as i128 - lo as i128) as u64);
    let pack_words = words(n, bits);
    let rbits = bits_for(n as u64);
    let runs = (words(nruns, bits), words(nruns, rbits));
    let (line_words, lbits, rlo) = line_fit(v, slope, bits, lo, hi, sample);
    // `GROUPS`: the residuals (two spare words: a group of width 0 at the end reads at the last bit), each group's
    // minimum less the column's (`lo`, the least of them), and each group's entry (width, offset).
    let ngroups = n.div_ceil(GROUP);
    let (gb, eb) = (bits_for((ghi as i128 - lo as i128) as u64), WIDTH_BITS + bits_for(gbits as u64));
    let groups = (gbits / 64 + 2, words(ngroups, gb) + words(ngroups, eb));
    // A column sealed for reads (`choose_for_reads`) takes `GROUPS` (three loads a value, two dependent: about three
    // times `PACK`'s read) only where it takes under half `PACK`'s words: its reads weighed against its size.
    let groups = if max_runs == RUNS_FOR_READS && (groups.0 + groups.1) * 2 > pack_words { (usize::MAX / 4, usize::MAX / 4) } else { groups };
    let runs = if nruns > max_runs { (usize::MAX / 4, usize::MAX / 4) } else { runs };
    let best = pack_words.min(runs.0 + runs.1).min(line_words).min(groups.0 + groups.1);
    // `DICT`, counted only up to the values past which it could not be smaller than `best`.
    // The count alone, its values in a frame of their own.
    let distinct = if dict { crate::frame::op(|fr| distinct_upto(fr, v, dict_limit(n, bits, best)).map(|d| d.len())) } else { None };
    if let Some(d) = distinct {
        let cb = bits_for(d as u64 - 1);
        let (dw, vw) = (words(n, cb), words(d, bits));
        if dw + vw < best {
            return Choice { tag: DICT, bits, rbits: cb, nruns: d as u32, base: lo, slope: 0, rmin: 0, n, data_words: dw, runs_words: vw };
        }
    }
    if best == groups.0 + groups.1 && best < pack_words.min(runs.0 + runs.1).min(line_words) {
        return Choice { tag: GROUPS, bits: gb, rbits: eb, nruns: ngroups as u32, base: lo, slope: 0, rmin: 0, n, data_words: groups.0, runs_words: groups.1 };
    }
    if best == runs.0 + runs.1 {
        return Choice { tag: RUNS, bits, rbits, nruns: nruns as u32, base: lo, slope: 0, rmin: 0, n, data_words: runs.0, runs_words: runs.1 };
    }
    if best == line_words && line_words < pack_words {
        return Choice { tag: LINE, bits: lbits, rbits: 0, nruns: 0, base: v.at(0), slope, rmin: rlo, n, data_words: line_words, runs_words: 0 };
    }
    Choice { tag: PACK, bits, rbits: 0, nruns: 0, base: lo, slope: 0, rmin: 0, n, data_words: pack_words, runs_words: 0 }
}

/// What `choose` reads of a column, gathered a value at a time in one pass (`push`), for a reader that reads several
/// forms of one column at once (`packed`'s candidates: whole, split, less column 0's), each value read once
/// (decision 0353 step 8: the values are read where they lie). A pass runs in pieces (`over_pieces`), each started
/// with the value before it (`piece`), and the pieces are joined in order (`join`). `choice` is `choose`'s.
#[derive(Clone, Copy, Debug)]
pub struct Stats {
    first: i64,
    slope: i64,
    lo: i64,
    hi: i64,
    runs: usize,
    prev: Option<i64>,
    /// The groups' summed widths, and the greatest of their minima.
    gbits: usize,
    ghi: i64,
    /// The open group's range and size.
    glo: i64,
    gmax: i64,
    gn: usize,
    /// The residuals' range from the line through the first value at `slope`.
    rlo: i128,
    rhi: i128,
}

impl Stats {
    /// The statistics of a piece from position `start` of a column of `n` values whose first and last are `first`
    /// and `last`; `before`: the value at `start - 1` (none at 0).
    pub fn piece(first: i64, last: i64, n: usize, before: Option<i64>) -> Stats {
        let slope = if n > 1 { (((last as i128 - first as i128) << 16) / (n as i128 - 1)) as i64 } else { 0 };
        Stats { first, slope, lo: i64::MAX, hi: i64::MIN, runs: 0, prev: before, gbits: 0, ghi: i64::MIN, glo: i64::MAX, gmax: i64::MIN, gn: 0, rlo: i128::MAX, rhi: i128::MIN }
    }

    /// Value `x` at position `i`, the next after those pushed (a piece starts at a group's start).
    #[inline]
    pub fn push(&mut self, i: usize, x: i64) {
        (self.lo, self.hi) = (self.lo.min(x), self.hi.max(x));
        if self.prev != Some(x) {
            self.runs += 1;
        }
        self.prev = Some(x);
        (self.glo, self.gmax, self.gn) = (self.glo.min(x), self.gmax.max(x), self.gn + 1);
        if self.gn == GROUP {
            self.close_group();
        }
        let d = x as i128 - (self.first as i128 + ((i as i128 * self.slope as i128) >> 16));
        (self.rlo, self.rhi) = (self.rlo.min(d), self.rhi.max(d));
    }

    fn close_group(&mut self) {
        if self.gn > 0 {
            self.gbits += self.gn * bits_for((self.gmax as i128 - self.glo as i128) as u64) as usize;
            self.ghi = self.ghi.max(self.glo);
            (self.glo, self.gmax, self.gn) = (i64::MAX, i64::MIN, 0);
        }
    }

    /// This piece's statistics and the next one's, joined (a piece holds whole groups but the last).
    pub fn join(mut self, mut o: Stats) -> Stats {
        self.close_group();
        o.close_group();
        Stats {
            lo: self.lo.min(o.lo),
            hi: self.hi.max(o.hi),
            runs: self.runs + o.runs,
            prev: o.prev.or(self.prev),
            gbits: self.gbits + o.gbits,
            ghi: self.ghi.max(o.ghi),
            rlo: self.rlo.min(o.rlo),
            rhi: self.rhi.max(o.rhi),
            ..self
        }
    }

    /// The least and greatest value pushed.
    pub fn range(&self) -> (i64, i64) {
        (self.lo, self.hi)
    }

    /// The encoding `choose` takes for the `n` values pushed.
    pub fn choice(mut self, n: usize) -> Choice {
        self.close_group();
        let none = Choice { tag: CONST, bits: 0, rbits: 0, nruns: 0, base: 0, slope: 0, rmin: 0, n, data_words: 1, runs_words: 0 };
        if n == 0 {
            return none;
        }
        let (lo, hi, nruns, gbits, ghi, slope) = (self.lo, self.hi, self.runs, self.gbits, self.ghi, self.slope);
        if lo == hi {
            return Choice { base: lo, ..none };
        }
        let bits = bits_for((hi as i128 - lo as i128) as u64);
        let pack_words = words(n, bits);
        let rbits = bits_for(n as u64);
        let runs = (words(nruns, bits), words(nruns, rbits));
        let range = self.rhi - self.rlo;
        let (line_words, lbits, rlo) = if range > u64::MAX as i128 || self.rlo < i64::MIN as i128 {
            (usize::MAX, 64, 0)
        } else {
            let lbits = bits_for(range as u64);
            (words(n, lbits), lbits, self.rlo as i64)
        };
        let ngroups = n.div_ceil(GROUP);
        let (gb, eb) = (bits_for((ghi as i128 - lo as i128) as u64), WIDTH_BITS + bits_for(gbits as u64));
        let groups = (gbits / 64 + 2, words(ngroups, gb) + words(ngroups, eb));
        let best = pack_words.min(runs.0 + runs.1).min(line_words).min(groups.0 + groups.1);
        if best == groups.0 + groups.1 && best < pack_words.min(runs.0 + runs.1).min(line_words) {
            return Choice { tag: GROUPS, bits: gb, rbits: eb, nruns: ngroups as u32, base: lo, slope: 0, rmin: 0, n, data_words: groups.0, runs_words: groups.1 };
        }
        if best == runs.0 + runs.1 {
            return Choice { tag: RUNS, bits, rbits, nruns: nruns as u32, base: lo, slope: 0, rmin: 0, n, data_words: runs.0, runs_words: runs.1 };
        }
        if best == line_words && line_words < pack_words {
            return Choice { tag: LINE, bits: lbits, rbits: 0, nruns: 0, base: self.first, slope, rmin: rlo, n, data_words: line_words, runs_words: 0 };
        }
        Choice { tag: PACK, bits, rbits: 0, nruns: 0, base: lo, slope: 0, rmin: 0, n, data_words: pack_words, runs_words: 0 }
    }
}

/// Packs `v` as `c` chose into `data` and `runs` (zero, `c.data_words` and `c.runs_words` long), in pieces in
/// parallel. RUNS counts each piece's runs, so each piece knows its first run, then writes its runs from there.
pub fn write<V: Vals + ?Sized>(c: &Choice, v: &V, data: &mut [u64], runs: &mut [u64]) {
    match c.tag {
        CONST => {}
        PACK => pack_resid(data, v, Line { base: c.base, slope: 0, rmin: 0 }, c.bits),
        LINE => pack_resid(data, v, Line { base: c.base, slope: c.slope, rmin: c.rmin }, c.bits),
        GROUPS => write_groups(c, v, data, runs),
        DICT => write_dict(c, v, data, runs),
        _ => {
            let counts = over_pieces(v.len(), |r| runs_in(v, r));
            let (d, s) = (atomics(data), atomics(runs));
            let mut first = Vec::with_capacity(counts.len());
            let mut at = 0;
            for k in counts {
                first.push(at);
                at += k;
            }
            over_pieces(v.len(), |r| {
                let k = first[r.start / PIECE];
                let (mut wv, mut ws) = (BitW::new(d, k * c.bits as usize, c.bits), BitW::new(s, k * c.rbits as usize, c.rbits));
                let mut push = |i: usize, x: i64| {
                    wv.push(x.wrapping_sub(c.base) as u64);
                    ws.push(i as u64);
                };
                let mut before = if r.start == 0 { None } else { Some(v.at(r.start - 1)) };
                each_in(v, r, |i, x| {
                    if before != Some(x) {
                        push(i, x);
                    }
                    before = Some(x);
                });
                wv.flush();
                ws.flush();
            });
        }
    }
}

/// `DICT`'s words: the distinct values, sorted, less `base` into `runs`; then in pieces in parallel each row's index
/// among them into `data` (a piece is `PIECE` values, so its codes start on a word of their own).
fn write_dict<V: Vals + ?Sized>(c: &Choice, v: &V, data: &mut [u64], runs: &mut [u64]) {
    crate::frame::op(|fr| {
        let mut d = distinct_upto(fr, v, c.nruns as usize).expect("as chosen");
        d.sort(fr);
        let vals = fr.collect(d.values.iter().map(|&x| x.wrapping_sub(c.base) as u64));
        pack_into(runs, &vals, c.bits);
        let out = atomics(data);
        let d = d.codes();
        over_pieces(v.len(), |r| {
            let mut w = BitW::new(out, r.start * c.rbits as usize, c.rbits);
            each_in(v, r, |_, x| w.push(d.code(x)));
            w.flush();
        });
    });
}

/// `GROUPS`' words: each group's minimum and width (a pass in pieces), their offsets (a prefix sum), then in pieces
/// in parallel each group's residuals into `data` and its minimum and entry into `runs`.
fn write_groups<V: Vals + ?Sized>(c: &Choice, v: &V, data: &mut [u64], runs: &mut [u64]) {
    let n = v.len();
    let gs: Vec<(i64, u32)> = over_pieces(n, |r| {
        groups_of(r)
            .map(|g| {
                let (x, y) = range_of(v, g);
                (x, bits_for((y as i128 - x as i128) as u64))
            })
            .collect::<Vec<_>>()
    })
    .concat();
    let mut offs = Vec::with_capacity(gs.len());
    let mut at = 0usize;
    for (k, &(_, w)) in gs.iter().enumerate() {
        offs.push(at);
        at += w as usize * GROUP.min(n - k * GROUP);
    }
    let (d, s) = (atomics(data), atomics(runs));
    let entries = words(gs.len(), c.bits) * 64;
    over_pieces(n, |r| {
        let (k0, k1) = (r.start >> GROUP_LOG, r.end.div_ceil(GROUP));
        let mut mins = BitW::new(s, k0 * c.bits as usize, c.bits);
        let mut ents = BitW::new(s, entries + k0 * c.rbits as usize, c.rbits);
        for k in k0..k1 {
            let (gmin, w) = gs[k];
            if c.bits > 0 {
                mins.push(gmin.wrapping_sub(c.base) as u64);
            }
            ents.push((offs[k] as u64) << WIDTH_BITS | w as u64);
            if w > 0 {
                let mut out = BitW::new(d, offs[k], w);
                each_in(v, k * GROUP..((k + 1) * GROUP).min(n), |_, x| out.push(x.wrapping_sub(gmin) as u64));
                out.flush();
            }
        }
        mins.flush();
        ents.flush();
    });
}

/// The smallest of the encodings for `v`, packed.
pub fn encode(v: &[i64]) -> Encoded {
    let c = choose(v);
    let (mut data, mut runs) = (vec![0u64; c.data_words], vec![0u64; c.runs_words]);
    write(&c, v, &mut data, &mut runs);
    Encoded { tag: c.tag, bits: c.bits, rbits: c.rbits, nruns: c.nruns, base: c.base, slope: c.slope, rmin: c.rmin, n: c.n, data, runs }
}

impl IntCol {
    /// Writes `e` into `block` at `this`.
    ///
    /// # Safety
    /// `this` is zeroed memory in `block`, which is open.
    pub unsafe fn place(this: *mut IntCol, block: &Block, e: &Encoded) {
        unsafe {
            (*this).tag = e.tag;
            (*this).bits = e.bits;
            (*this).n = e.n as u32;
            (*this).rbits = e.rbits;
            (*this).nruns = e.nruns;
            (*this).base = e.base;
            (*this).slope = e.slope;
            (*this).rmin = e.rmin;
            if e.tag != CONST {
                let d: *mut u64 = block.alloc_t(e.data.len());
                std::ptr::copy_nonoverlapping(e.data.as_ptr(), d, e.data.len());
                Span::set(&raw mut (*this).data, d, e.data.len());
            }
            if !e.runs.is_empty() {
                let r: *mut u64 = block.alloc_t(e.runs.len());
                std::ptr::copy_nonoverlapping(e.runs.as_ptr(), r, e.runs.len());
                Span::set(&raw mut (*this).runs, r, e.runs.len());
            }
        }
    }

    /// Writes `c`'s descriptor into `block` at `this` and allocates its words there, zero: the slices `write`
    /// packs the column into. Laid out first, columns can then be written in parallel.
    ///
    /// # Safety
    /// `this` is zeroed memory in `block`, which is open; the slices are written by one writer each.
    #[allow(clippy::mut_from_ref)]
    pub unsafe fn lay_out<'b>(this: *mut IntCol, block: &'b Block, c: &Choice) -> (&'b mut [u64], &'b mut [u64]) {
        unsafe {
            (*this).tag = c.tag;
            (*this).bits = c.bits;
            (*this).n = c.n as u32;
            (*this).rbits = c.rbits;
            (*this).nruns = c.nruns;
            (*this).base = c.base;
            (*this).slope = c.slope;
            (*this).rmin = c.rmin;
            if c.tag == CONST {
                return (&mut [], &mut []);
            }
            let d: *mut u64 = block.alloc_t(c.data_words);
            Span::set(&raw mut (*this).data, d, c.data_words);
            let data = std::slice::from_raw_parts_mut(d, c.data_words);
            if c.runs_words == 0 {
                return (data, &mut []);
            }
            let r: *mut u64 = block.alloc_t(c.runs_words);
            Span::set(&raw mut (*this).runs, r, c.runs_words);
            (data, std::slice::from_raw_parts_mut(r, c.runs_words))
        }
    }

    /// Writes `c`'s descriptor at `this` with its words at `words` (`c.data_words`, then `c.runs_words`, zeroed),
    /// the slices `write` packs the column into: a descriptor and its words in one piece of a block, given back as
    /// one (a relation's sealed chunk, decision 0622).
    ///
    /// # Safety
    /// `this` and `words` are zeroed memory in one block, `words` holding `c.data_words + c.runs_words` words.
    #[allow(clippy::mut_from_ref)]
    pub unsafe fn lay_out_at<'b>(this: *mut IntCol, words: *mut u64, c: &Choice) -> (&'b mut [u64], &'b mut [u64]) {
        unsafe {
            (*this).tag = c.tag;
            (*this).bits = c.bits;
            (*this).n = c.n as u32;
            (*this).rbits = c.rbits;
            (*this).nruns = c.nruns;
            (*this).base = c.base;
            (*this).slope = c.slope;
            (*this).rmin = c.rmin;
            if c.tag == CONST {
                return (&mut [], &mut []);
            }
            Span::set(&raw mut (*this).data, words, c.data_words);
            let data = std::slice::from_raw_parts_mut(words, c.data_words);
            if c.runs_words == 0 {
                return (data, &mut []);
            }
            let r = words.add(c.data_words);
            Span::set(&raw mut (*this).runs, r, c.runs_words);
            (data, std::slice::from_raw_parts_mut(r, c.runs_words))
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.n as usize
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// The column resolved for reads: its fields and words loaded once.
    #[inline]
    pub fn dec(&self) -> Dec<'_> {
        let mask = |b: u32| if b == 0 { 0 } else if b == 64 { u64::MAX } else { (1u64 << b) - 1 };
        Dec {
            tag: self.tag,
            bits: self.bits,
            mask: mask(self.bits),
            rbits: self.rbits,
            rmask: mask(self.rbits),
            n: self.n as usize,
            nruns: self.nruns as usize,
            entries: if self.tag == GROUPS { words(self.nruns as usize, self.bits) * 64 } else { 0 },
            base: self.base,
            slope: self.slope,
            rmin: self.rmin,
            data: self.data.as_slice(),
            runs: self.runs.as_slice(),
        }
    }

    #[inline]
    fn run_start(&self, k: usize) -> usize {
        read(self.runs.as_slice(), k, self.rbits) as usize
    }

    /// Values at places `at` into `out` (as `get` reads each), its kind matched once for them all.
    #[inline]
    pub fn gather(&self, at: &[u32], out: &mut [i64]) {
        debug_assert_eq!(at.len(), out.len());
        reads::gathered_at(self as *const _ as usize, self.tag as usize, at.len(), || Some(self.chunk_stats()));
        match self.tag {
            CONST => out.fill(self.base),
            PACK => {
                let (d, bits, mask) = (self.data.as_slice(), self.bits, u64::MAX >> (64 - self.bits));
                if let Some(lo) = contiguous(at) {
                    unpack(d, lo as usize, bits, mask, self.base, out);
                    return;
                }
                for (o, &i) in out.iter_mut().zip(at) {
                    *o = self.base.wrapping_add(rd(d, i as usize, bits, mask) as i64);
                }
            }
            // A few places (a probe's candidates scattered over a relation's chunks come one or two to a chunk): each
            // read from the descriptor's fields (`get`), no `Dec` made for them.
            _ if at.len() <= 2 => out.iter_mut().zip(at).for_each(|(o, &i)| *o = self.get_any(i as usize)),
            _ => self.dec().gather(at, out),
        }
    }

    /// Value `i`, read from the descriptor's fields: no `Dec` made (a sealed chunk's read, decision 0622, is one of
    /// these per row read at random).
    #[inline(always)]
    pub fn get(&self, i: usize) -> i64 {
        reads::note_at(self as *const _ as usize, self.tag as usize, reads::SINGLE, 1, || Some(self.chunk_stats()));
        match self.tag {
            CONST => self.base,
            // PACK takes at least one bit.
            PACK => self.base.wrapping_add(rd(self.data.as_slice(), i, self.bits, u64::MAX >> (64 - self.bits)) as i64),
            _ => self.get_coded(i),
        }
    }

    /// `get` of the kinds past a plain packing, out of line: a reader's loop over a packed column keeps its one load
    /// and shift inlined, not a call a value (the joins' `IntCol::get`, 1.75% of their time, was the call itself).
    #[inline(never)]
    fn get_coded(&self, i: usize) -> i64 {
        self.get_any(i)
    }

    /// Values `lo..lo + out.len()` into `out`, in order, its kind resolved once for them all: a plain packing
    /// unpacked (`unpack`), the others decoded as a window (`Dec::fill`), not a `get` (and its call and its
    /// descriptor's fields) a value.
    #[inline]
    pub fn read_range(&self, lo: usize, out: &mut [i64]) {
        reads::note_at(self as *const _ as usize, self.tag as usize, reads::RANGE, out.len(), || Some(self.chunk_stats()));
        match self.tag {
            CONST => out.fill(self.base),
            PACK => unpack(self.data.as_slice(), lo, self.bits, u64::MAX >> (64 - self.bits), self.base, out),
            _ => self.dec().fill(lo, out),
        }
    }

    /// `get` of any kind, inlined where it is called (a gather's few places, `gather`).
    #[inline(always)]
    fn get_any(&self, i: usize) -> i64 {
        match self.tag {
            CONST => self.base,
            PACK => self.base.wrapping_add(rd(self.data.as_slice(), i, self.bits, u64::MAX >> (64 - self.bits)) as i64),
            LINE => {
                let r = if self.bits == 0 { 0 } else { rd(self.data.as_slice(), i, self.bits, mask_of(self.bits)) };
                let t = ((i as i128 * self.slope as i128) >> 16) as i64;
                self.base.wrapping_add(t).wrapping_add(self.rmin).wrapping_add(r as i64)
            }
            GROUPS => {
                let (runs, k) = (self.runs.as_slice(), i >> GROUP_LOG);
                let entries = words(self.nruns as usize, self.bits) * 64;
                let min = rd_bit(runs, k * self.bits as usize, mask_of(self.bits));
                let e = rd_bit(runs, entries + k * self.rbits as usize, mask_of(self.rbits));
                let w = (e & ((1 << WIDTH_BITS) - 1)) as u32;
                let r = rd_bit(self.data.as_slice(), (e >> WIDTH_BITS) as usize + (i & (GROUP - 1)) * w as usize, mask_of(w));
                self.base.wrapping_add(min as i64).wrapping_add(r as i64)
            }
            DICT => {
                let k = rd(self.data.as_slice(), i, self.rbits, mask_of(self.rbits));
                self.base.wrapping_add(rd(self.runs.as_slice(), k as usize, self.bits, mask_of(self.bits)) as i64)
            }
            _ => self.dec().get(i),
        }
    }

    /// Every value in order, decoded as it goes (a run's value once per run, not a search per row).
    pub fn for_each(&self, mut f: impl FnMut(i64)) {
        let n = self.len();
        match self.tag {
            CONST => (0..n).for_each(|_| f(self.base)),
            RUNS => {
                let d = self.data.as_slice();
                for k in 0..self.nruns as usize {
                    let end = if k + 1 < self.nruns as usize { self.run_start(k + 1) } else { n };
                    let v = self.base.wrapping_add(read(d, k, self.bits) as i64);
                    for _ in self.run_start(k)..end {
                        f(v);
                    }
                }
            }
            // Resolved once (`dec`), not per value as `get` resolves a grouped or lined column.
            _ => {
                let d = self.dec();
                (0..n).for_each(|i| f(d.get(i)))
            }
        }
    }

    /// The first position in `lo..hi` whose value is not less than `key`, the column sorted over that range.
    pub fn lower_bound(&self, lo: usize, hi: usize, key: i64) -> usize {
        reads::note_at(self as *const _ as usize, self.tag as usize, reads::SEARCH, 1, || Some(self.chunk_stats()));
        self.dec().lower_bound(lo, hi, key)
    }

    /// `lo..hi`'s positions whose value is `key`, the column sorted over that range.
    pub fn equal_range(&self, lo: usize, hi: usize, key: i64) -> (usize, usize) {
        reads::note_at(self as *const _ as usize, self.tag as usize, reads::SEARCH, 1, || Some(self.chunk_stats()));
        self.dec().equal_range(lo, hi, key)
    }

    pub fn bytes(&self) -> usize {
        (self.data.len() + self.runs.len()) * 8
    }

    pub fn tag_name(&self) -> &'static str {
        TAG_NAMES[self.tag as usize]
    }
}

/// The first of `at` when `at` is consecutive places (`at[j] == at[0] + j`): checked eight at a time, one compare of
/// all eight (a probe's candidates and a scan's rows mostly are).
#[inline(always)]
fn contiguous(at: &[u32]) -> Option<u32> {
    let (&lo, n) = (at.first()?, at.len());
    if n < 4 || at[n - 1].wrapping_sub(lo) as usize != n - 1 {
        return None;
    }
    let mut j = 0;
    while j + 8 <= n {
        let b: &[u32; 8] = at[j..j + 8].try_into().expect("eight places");
        let mut ok = true;
        for (x, &v) in b.iter().enumerate() {
            ok &= v.wrapping_sub(lo) as usize == j + x;
        }
        if !ok {
            return None;
        }
        j += 8;
    }
    at[j..].iter().enumerate().all(|(x, &v)| v.wrapping_sub(lo) as usize == j + x).then_some(lo)
}

/// Packed values `lo..lo + out.len()` (each `bits` wide, plus `base`) into `out`, in order: the bit position stepped,
/// not multiplied a value, two words read a value as `rd` reads them.
#[inline(always)]
fn unpack(words: &[u64], lo: usize, bits: u32, mask: u64, base: i64, out: &mut [i64]) {
    let mut bit = lo * bits as usize;
    for o in out.iter_mut() {
        let (w, sh) = (bit >> 6, (bit & 63) as u32);
        debug_assert!(w + 1 < words.len());
        // SAFETY: as `rd`'s: a column's words end with a spare one.
        let (a, b) = unsafe { (*words.get_unchecked(w), *words.get_unchecked(w + 1)) };
        *o = base.wrapping_add((((a >> sh) | ((b << 1) << (63 - sh))) & mask) as i64);
        bit += bits as usize;
    }
}

/// Value `i` of `bits` bits (`mask` its mask, `bits > 0`) from packed words: two loads and two shifts, no branch.
#[inline(always)]
fn rd(words: &[u64], i: usize, bits: u32, mask: u64) -> u64 {
    let bit = i * bits as usize;
    let (w, sh) = (bit >> 6, (bit & 63) as u32);
    debug_assert!(w + 1 < words.len());
    // SAFETY: a column's words end with a spare one (`words`), so `w + 1` is in bounds for every value it holds.
    let (a, b) = unsafe { (*words.get_unchecked(w), *words.get_unchecked(w + 1)) };
    // `b << 1 << (63 - sh)` is `b << (64 - sh)` without a shift by 64 when `sh` is 0.
    ((a >> sh) | ((b << 1) << (63 - sh))) & mask
}

/// The value of `mask`'s bits at bit `bit` of packed words: `rd` from a bit position.
#[inline(always)]
fn rd_bit(words: &[u64], bit: usize, mask: u64) -> u64 {
    let (w, sh) = (bit >> 6, (bit & 63) as u32);
    debug_assert!(w + 1 < words.len());
    // SAFETY: `GROUPS`' words end with two spare ones, so a read at its last bit (a group of width 0 there) is in
    // bounds; its entries' words end with the spare one `words` gives.
    let (a, b) = unsafe { (*words.get_unchecked(w), *words.get_unchecked(w + 1)) };
    ((a >> sh) | ((b << 1) << (63 - sh))) & mask
}

/// The mask of `w` bits, `w` up to 64: no branch.
#[inline(always)]
fn mask_of(w: u32) -> u64 {
    ((1u128 << w) - 1) as u64
}

/// The first position in `lo..hi` whose value (`f`, non-decreasing) is not less than `key`. One guess by
/// interpolation between the ends, a gallop from it to bracket the answer, then a binary search of the bracket.
/// A sorted column of a packed block is near linear (keys, run values, leading columns, starts), so the guess
/// lands within a few positions and a search reads about six values where a binary one reads `log2 n`. A
/// skewed column costs at most about twice the binary search.
#[inline]
fn search(mut lo: usize, mut hi: usize, key: i64, f: impl Fn(usize) -> i64) -> usize {
    if hi - lo > 8 {
        let (a, b) = (f(lo), f(hi - 1));
        if key <= a {
            return lo;
        }
        if key > b {
            return hi;
        }
        // f(lo) < key <= f(hi - 1): the answer is in lo + 1..=hi - 1.
        let g = lo + ((key as i128 - a as i128) * (hi - 1 - lo) as i128 / (b as i128 - a as i128)) as usize;
        (lo, hi) = (lo + 1, hi - 1);
        let g = g.clamp(lo, hi);
        let mut step = 1;
        if f(g) < key {
            lo = g + 1;
            let mut p = g;
            while p + step < hi {
                let q = p + step;
                if f(q) < key {
                    (lo, p, step) = (q + 1, q, step << 1);
                } else {
                    hi = q;
                    break;
                }
            }
        } else {
            hi = g;
            let mut p = g;
            while p - lo >= step {
                let q = p - step;
                if f(q) >= key {
                    (hi, p, step) = (q, q, step << 1);
                } else {
                    lo = q + 1;
                    break;
                }
            }
        }
    }
    while lo < hi {
        let m = (lo + hi) / 2;
        if f(m) < key { lo = m + 1 } else { hi = m }
    }
    lo
}

/// The end of `key`'s positions from `a` (whose value is `key`) in `a..hi`: a gallop, then a binary search.
#[inline]
fn upper_from(a: usize, hi: usize, key: i64, f: impl Fn(usize) -> i64) -> usize {
    let (mut lo, mut end, mut p, mut step) = (a + 1, hi, a, 1);
    while p + step < hi {
        let q = p + step;
        if f(q) == key {
            (lo, p, step) = (q + 1, q, step << 1);
        } else {
            end = q;
            break;
        }
    }
    while lo < end {
        let m = (lo + end) / 2;
        if f(m) == key { lo = m + 1 } else { end = m }
    }
    lo
}

/// An `IntCol` resolved for reads: its descriptor's fields and its words' slices loaded once, so a probe's reads
/// are arithmetic on registers (a descriptor's spans are atomics, which a compiler does not merge).
#[derive(Clone, Copy)]
pub struct Dec<'a> {
    tag: u32,
    bits: u32,
    mask: u64,
    rbits: u32,
    rmask: u64,
    n: usize,
    nruns: usize,
    /// `GROUPS`: the bit where the groups' entries start in `runs`, past their minima.
    entries: usize,
    base: i64,
    slope: i64,
    rmin: i64,
    data: &'a [u64],
    runs: &'a [u64],
}

impl Dec<'_> {
    #[inline]
    pub fn len(&self) -> usize {
        self.n
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// Packed value `k` (a value of `PACK`, a run's value of `RUNS`).
    #[inline(always)]
    fn val(&self, k: usize) -> i64 {
        self.base.wrapping_add(rd(self.data, k, self.bits, self.mask) as i64)
    }

    /// `LINE`'s value `i`: the line, its residuals' minimum and the residual, exact modulo 2^64.
    #[inline(always)]
    fn on_line(&self, i: usize) -> i64 {
        let r = if self.bits == 0 { 0 } else { rd(self.data, i, self.bits, self.mask) };
        let t = ((i as i128 * self.slope as i128) >> 16) as i64;
        self.base.wrapping_add(t).wrapping_add(self.rmin).wrapping_add(r as i64)
    }

    /// `GROUPS`' value `i`: its group's minimum, then its residual at the group's width from the group's offset.
    #[inline(always)]
    fn grp(&self, i: usize) -> i64 {
        let k = i >> GROUP_LOG;
        let min = rd_bit(self.runs, k * self.bits as usize, self.mask);
        let e = rd_bit(self.runs, self.entries + k * self.rbits as usize, self.rmask);
        let w = (e & ((1 << WIDTH_BITS) - 1)) as u32;
        let r = rd_bit(self.data, (e >> WIDTH_BITS) as usize + (i & (GROUP - 1)) * w as usize, mask_of(w));
        self.base.wrapping_add(min as i64).wrapping_add(r as i64)
    }

    /// `DICT`'s value `i`: its index among the sorted distinct values, then that value.
    #[inline(always)]
    fn dct(&self, i: usize) -> i64 {
        let k = rd(self.data, i, self.rbits, self.rmask) as usize;
        self.base.wrapping_add(rd(self.runs, k, self.bits, self.mask) as i64)
    }

    /// Run `k`'s first position (`n` past the last run).
    #[inline(always)]
    fn start(&self, k: usize) -> usize {
        if k >= self.nruns { self.n } else { rd(self.runs, k, self.rbits, self.rmask) as usize }
    }

    /// The run holding position `i`.
    #[inline]
    fn run_of(&self, i: usize) -> usize {
        let (mut lo, mut hi) = (0usize, self.nruns);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if self.start(mid) <= i { lo = mid } else { hi = mid }
        }
        lo
    }

    /// The runs `lo..hi` covers.
    #[inline]
    fn runs_over(&self, lo: usize, hi: usize) -> (usize, usize) {
        let a = if lo == 0 { 0 } else { self.run_of(lo) };
        let b = if hi >= self.n { self.nruns } else { self.run_of(hi - 1) + 1 };
        (a, b)
    }

    #[inline]
    pub fn get(&self, i: usize) -> i64 {
        match self.tag {
            CONST => self.base,
            PACK => self.val(i),
            RUNS => self.val(self.run_of(i)),
            GROUPS => self.grp(i),
            DICT => self.dct(i),
            _ => self.on_line(i),
        }
    }

    /// Values at places `at` into `out`, its kind matched once for them all. A run (`RUNS`) or group (`GROUPS`) read
    /// is kept while the places stay in it, as a probe's candidates do (ascending, often in one run or group): its
    /// search or its entry's words read once for them, not per value.
    pub fn gather(&self, at: &[u32], out: &mut [i64]) {
        match self.tag {
            CONST => out.fill(self.base),
            PACK => match contiguous(at) {
                Some(lo) => unpack(self.data, lo as usize, self.bits, self.mask, self.base, out),
                None => out.iter_mut().zip(at).for_each(|(o, &i)| *o = self.val(i as usize)),
            },
            RUNS => {
                let (mut lo, mut hi, mut v) = (1usize, 0usize, 0i64);
                for (o, &i) in out.iter_mut().zip(at) {
                    let i = i as usize;
                    if !(lo..hi).contains(&i) {
                        let k = self.run_of(i);
                        (lo, hi, v) = (self.start(k), self.start(k + 1), self.val(k));
                    }
                    *o = v;
                }
            }
            GROUPS => {
                let (mut g, mut min, mut off, mut w) = (usize::MAX, 0i64, 0usize, 0u32);
                for (o, &i) in out.iter_mut().zip(at) {
                    let i = i as usize;
                    if i >> GROUP_LOG != g {
                        g = i >> GROUP_LOG;
                        min = self.base.wrapping_add(rd_bit(self.runs, g * self.bits as usize, self.mask) as i64);
                        let e = rd_bit(self.runs, self.entries + g * self.rbits as usize, self.rmask);
                        (off, w) = ((e >> WIDTH_BITS) as usize, (e & ((1 << WIDTH_BITS) - 1)) as u32);
                    }
                    *o = min.wrapping_add(rd_bit(self.data, off + (i & (GROUP - 1)) * w as usize, mask_of(w)) as i64);
                }
            }
            DICT => out.iter_mut().zip(at).for_each(|(o, &i)| *o = self.dct(i as usize)),
            _ => out.iter_mut().zip(at).for_each(|(o, &i)| *o = self.on_line(i as usize)),
        }
    }

    /// Values `lo..lo + out.len()` into `out`, in order: a run's value once per run, its first run found by one
    /// search (`get` searches for each value's).
    pub fn fill(&self, lo: usize, out: &mut [i64]) {
        match self.tag {
            CONST => out.fill(self.base),
            PACK => unpack(self.data, lo, self.bits, self.mask, self.base, out),
            RUNS => {
                let (mut k, mut i) = (if lo == 0 { 0 } else { self.run_of(lo) }, 0);
                while i < out.len() {
                    let end = self.start(k + 1).min(lo + out.len()) - lo;
                    out[i..end].fill(self.val(k));
                    (i, k) = (end, k + 1);
                }
            }
            GROUPS => out.iter_mut().enumerate().for_each(|(j, o)| *o = self.grp(lo + j)),
            DICT => out.iter_mut().enumerate().for_each(|(j, o)| *o = self.dct(lo + j)),
            _ => out.iter_mut().enumerate().for_each(|(j, o)| *o = self.on_line(lo + j)),
        }
    }

    /// The first position in `lo..hi` whose value is not less than `key`, the column sorted over that range.
    #[inline]
    pub fn lower_bound(&self, lo: usize, hi: usize, key: i64) -> usize {
        if lo >= hi {
            return lo;
        }
        match self.tag {
            CONST => if self.base < key { hi } else { lo },
            PACK => search(lo, hi, key, |i| self.val(i)),
            RUNS => {
                // A run at a time: the search reads the runs' values, not the rows.
                let (a, b) = self.runs_over(lo, hi);
                self.start(search(a, b, key, |k| self.val(k))).clamp(lo, hi)
            }
            GROUPS => search(lo, hi, key, |i| self.grp(i)),
            DICT => search(lo, hi, key, |i| self.dct(i)),
            _ => search(lo, hi, key, |i| self.on_line(i)),
        }
    }

    /// `lo..hi`'s positions whose value is `key`, the column sorted over that range: one search, and the end
    /// found from the start (a run's end, or a gallop over a key's few rows).
    #[inline]
    pub fn equal_range(&self, lo: usize, hi: usize, key: i64) -> (usize, usize) {
        if lo >= hi {
            return (lo, lo);
        }
        match self.tag {
            CONST => {
                let p = self.lower_bound(lo, hi, key);
                if self.base == key { (lo, hi) } else { (p, p) }
            }
            PACK => {
                let a = search(lo, hi, key, |i| self.val(i));
                if a == hi || self.val(a) != key { (a, a) } else { (a, upper_from(a, hi, key, |i| self.val(i))) }
            }
            RUNS => {
                let (ra, rb) = self.runs_over(lo, hi);
                let r = search(ra, rb, key, |k| self.val(k));
                let at = self.start(r).clamp(lo, hi);
                if r == rb || self.val(r) != key { (at, at) } else { (at, self.start(r + 1).min(hi)) }
            }
            GROUPS => {
                let a = search(lo, hi, key, |i| self.grp(i));
                if a == hi || self.grp(a) != key { (a, a) } else { (a, upper_from(a, hi, key, |i| self.grp(i))) }
            }
            DICT => {
                let a = search(lo, hi, key, |i| self.dct(i));
                if a == hi || self.dct(a) != key { (a, a) } else { (a, upper_from(a, hi, key, |i| self.dct(i))) }
            }
            _ => {
                let a = search(lo, hi, key, |i| self.on_line(i));
                if a == hi || self.on_line(a) != key { (a, a) } else { (a, upper_from(a, hi, key, |i| self.on_line(i))) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Measurement (`--ignored`, the profiling profile): what a read of each kind costs, in ns a value, over 256
    /// sealed chunks of 4,096 values (1 M values, past the caches) read at random: a value alone (`get`), gathers of
    /// 1, 2 and 8 places of a chunk (`gather`), and ranges of 256 (`read_range`); the plain 4- and 8-byte arrays a
    /// chunk not sealed is, read the same ways, beside them.
    #[test]
    #[ignore]
    fn read_costs() {
        const CHUNKS: usize = 256;
        const N: usize = 4096;
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut rnd = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let spread = [-(1i64 << 40), 7, 1 << 50, 3, i64::MAX - 5];
        // A data shape: its name, and its value `i` of chunk `c`.
        type Make<'a> = (&'a str, Box<dyn FnMut(usize, usize) -> i64>);
        let mut make: Vec<Make<'_>> = Vec::new();
        make.push(("const", Box::new(|_, _| 7)));
        make.push(("small values", Box::new({ let mut r = rnd; move |_, _| (r() % (1 << 20)) as i64 })));
        make.push(("long runs", Box::new(|c, i| (c * 1000 + i / 64) as i64)));
        make.push(("a line", Box::new({ let mut r = rnd; move |c, i| (c * 50_000 + i * 3) as i64 + (r() % 16) as i64 })));
        make.push(("groups", Box::new({ let mut r = rnd; let mut g = 0i64; move |_, i| { if i % 64 == 0 { g = (r() % (1 << 40)) as i64 } g + (r() % 256) as i64 } })));
        make.push(("few spread", Box::new({ let mut r = rnd; move |_, _| spread[(r() % 5) as usize] })));
        make.push(("ids, sorted", Box::new(|c, i| (c * N + i) as i64 * 2)));
        let probes: Vec<(usize, usize)> = (0..1 << 20).map(|_| ((rnd() % CHUNKS as u64) as usize, (rnd() % N as u64) as usize)).collect();
        let time = |f: &mut dyn FnMut() -> i64, values: usize| -> f64 {
            let mut best = f64::MAX;
            let mut sink = 0i64;
            for _ in 0..3 {
                let t = std::time::Instant::now();
                sink = sink.wrapping_add(f());
                best = best.min(t.elapsed().as_nanos() as f64 / values as f64);
            }
            std::hint::black_box(sink);
            best
        };
        println!("{:<14} {:<7} {:>8} {:>9} {:>9} {:>9} {:>10}   (ns a value)", "data", "kind", "get", "gather 1", "gather 2", "gather 8", "range 256");
        for (name, make_val) in make.iter_mut() {
            let block = crate::block::Block::anon(crate::block::kind::FACTS, 256 << 20);
            let mut cols: Vec<&IntCol> = Vec::new();
            let mut raw8: Vec<Vec<i64>> = Vec::new();
            let mut tags = std::collections::BTreeMap::new();
            for c in 0..CHUNKS {
                let v: Vec<i64> = (0..N).map(|i| make_val(c, i)).collect();
                let ch = choose_for_reads(&v[..]);
                let p: *mut IntCol = block.alloc_t(1);
                let words: *mut u64 = block.alloc_t(ch.data_words + ch.runs_words);
                let (data, runs) = unsafe { IntCol::lay_out_at(p, words, &ch) };
                write(&ch, &v, data, runs);
                let col = unsafe { &*p };
                *tags.entry(col.tag_name()).or_insert(0) += 1;
                cols.push(col);
                raw8.push(v);
            }
            let kind = tags.iter().map(|(t, n)| if *n == CHUNKS { t.to_string() } else { format!("{t}:{n}") }).collect::<Vec<_>>().join(",");
            let get = time(&mut || probes.iter().map(|&(c, i)| cols[c].get(i)).fold(0, i64::wrapping_add), probes.len());
            let mut g = [0f64; 3];
            for (gi, m) in [1usize, 2, 8].into_iter().enumerate() {
                g[gi] = time(&mut || {
                    let mut s = 0i64;
                    let mut out = [0i64; 8];
                    for (q, &(c, i)) in probes.iter().step_by(m).enumerate() {
                        let at: [u32; 8] = std::array::from_fn(|j| ((i + j * 37 + q) % N) as u32);
                        cols[c].gather(&at[..m], &mut out[..m]);
                        s = s.wrapping_add(out[0]);
                    }
                    s
                }, probes.len());
            }
            let range = time(&mut || {
                let mut s = 0i64;
                let mut out = [0i64; 256];
                for &(c, i) in probes.iter().step_by(256) {
                    cols[c].read_range(i.min(N - 256), &mut out);
                    s = s.wrapping_add(out[255]);
                }
                s
            }, probes.len());
            println!("{name:<14} {kind:<7} {get:>8.2} {:>9.2} {:>9.2} {:>9.2} {range:>10.2}", g[0], g[1], g[2]);
            // A key test on a `DICT` column (`== x`) in codes: `x`'s code found in the chunk's dictionary
            // once (a binary search; none there, no row matches), then each row's code compared, not decoded.
            if kind == "dict" {
                let decs: Vec<Dec<'_>> = cols.iter().map(|c| c.dec()).collect();
                let xs: Vec<i64> = probes.iter().take(4096).map(|&(c, i)| cols[c].get(i)).collect();
                let code_of = |c: usize, x: i64| -> Option<u64> {
                    let d = &decs[c];
                    let (mut lo, mut hi) = (0usize, d.nruns);
                    let want = x.wrapping_sub(d.base) as u64;
                    while lo < hi {
                        let mid = (lo + hi) / 2;
                        if rd(d.runs, mid, d.bits, d.mask) < want { lo = mid + 1 } else { hi = mid }
                    }
                    (lo < d.nruns && rd(d.runs, lo, d.bits, d.mask) == want).then_some(lo as u64)
                };
                // Each probe tests 8 rows of its chunk against one value (a probe's candidates): by value, by code.
                let by_val = time(&mut || {
                    let mut s = 0i64;
                    for (q, &(c, i)) in probes.iter().step_by(8).enumerate() {
                        let x = xs[q & 4095];
                        for j in 0..8 { s += i64::from(cols[c].get((i + j * 37 + q) % N) == x); }
                    }
                    s
                }, probes.len());
                let by_code = time(&mut || {
                    let mut s = 0i64;
                    for (q, &(c, i)) in probes.iter().step_by(8).enumerate() {
                        let Some(code) = code_of(c, xs[q & 4095]) else { continue };
                        let d = &decs[c];
                        for j in 0..8 { s += i64::from(rd(d.data, (i + j * 37 + q) % N, d.rbits, d.rmask) == code); }
                    }
                    s
                }, probes.len());
                println!("{:<14} {:<7} {by_val:>8.2} {:>9} {:>9} {by_code:>9.2}   (8 rows tested a value: by value, by code)", "same, == x", "tests", "", "");
            }
            // `GROUPS` read through one 64-bit entry a group (width, offset, minimum in one word), the
            // residuals where they lie: a get's two loads, the second dependent, against three.
            if kind == "groups" {
                let decs: Vec<Dec<'_>> = cols.iter().map(|c| c.dec()).collect();
                let ob = bits_for((N * 64) as u64);
                let entries: Vec<Vec<[u64; 2]>> = decs.iter().map(|d| (0..N.div_ceil(GROUP)).map(|k| {
                    let min = rd_bit(d.runs, k * d.bits as usize, d.mask);
                    let e = rd_bit(d.runs, d.entries + k * d.rbits as usize, d.rmask);
                    let (w, off) = (e & ((1 << WIDTH_BITS) - 1), e >> WIDTH_BITS);
                    // Minima wider than a word's room (this data's span 40 bits) in a pair: one 16-byte entry.
                    [min, w | off << WIDTH_BITS]
                }).collect()).collect();
                let _ = ob;
                let get64 = |c: usize, i: usize| {
                    let [min, e] = entries[c][i >> GROUP_LOG];
                    let w = (e & ((1 << WIDTH_BITS) - 1)) as u32;
                    let off = (e >> WIDTH_BITS) as usize;
                    let r = rd_bit(decs[c].data, off + (i & (GROUP - 1)) * w as usize, mask_of(w));
                    decs[c].base.wrapping_add(min as i64).wrapping_add(r as i64)
                };
                for &(c, i) in probes.iter().take(4096) {
                    assert_eq!(get64(c, i), cols[c].get(i));
                }
                let g64 = time(&mut || probes.iter().map(|&(c, i)| get64(c, i)).fold(0, i64::wrapping_add), probes.len());
                let g8 = time(&mut || {
                    let mut s = 0i64;
                    for (q, &(c, i)) in probes.iter().step_by(8).enumerate() {
                        for j in 0..8 {
                            s = s.wrapping_add(get64(c, (i + j * 37 + q) % N));
                        }
                    }
                    s
                }, probes.len());
                println!("{:<14} {:<7} {g64:>8.2} {:>9} {:>9} {g8:>9.2}", "same, 64-bit", "entries", "", "");
            }
            if *name == "small values" {
                let raw4: Vec<Vec<u32>> = raw8.iter().map(|v| v.iter().map(|&x| x as u32).collect()).collect();
                let r8 = time(&mut || probes.iter().map(|&(c, i)| raw8[c][i]).fold(0, i64::wrapping_add), probes.len());
                let r4 = time(&mut || probes.iter().map(|&(c, i)| i64::from(raw4[c][i])).fold(0, i64::wrapping_add), probes.len());
                println!("{:<14} {:<7} {r8:>8.2}", "same, raw", "8 bytes");
                println!("{:<14} {:<7} {r4:>8.2}", "same, raw", "4 bytes");
            }
        }
    }

    /// `Stats`, one pass a piece over a column, takes `choose`'s encoding for every kind of column (constant, runs,
    /// a line, groups, packed, values near the ends of `i64`), across pieces (decision 0353 step 8).
    #[test]
    fn one_pass_statistics_choose_as_choose_does() {
        let n = PIECE * 2 + 777;
        let mut x = 0x9e37_79b9_7f4a_7c15u64;
        let mut rnd = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let cols: Vec<Vec<i64>> = vec![
            vec![7; n],
            (0..n as i64).map(|i| i / 1000).collect(),
            (0..n as i64).map(|i| 3 * i + 5).collect(),
            (0..n as i64).map(|i| 3 * i + (rnd() % 4) as i64).collect(),
            (0..n as i64).map(|i| (i / GROUP as i64) << 30 | (rnd() % 8) as i64).collect(),
            (0..n).map(|_| rnd() as i64 >> 20).collect(),
            (0..n).map(|_| rnd() as i64).collect(),
            vec![1, 2],
            vec![5],
        ];
        for v in &cols {
            let n = v.len();
            let parts = over_pieces(n, |r| {
                let mut st = Stats::piece(v[0], v[n - 1], n, (r.start > 0).then(|| v[r.start - 1]));
                for i in r {
                    st.push(i, v[i]);
                }
                st
            });
            let got = parts.into_iter().reduce(Stats::join).unwrap().choice(n);
            assert_eq!(format!("{got:?}"), format!("{:?}", choose(&v[..])), "a column of {n} from {}", v[0]);
        }
    }

    #[test]
    fn packing_reads_back_at_every_width() {
        for bits in 1..=64u32 {
            let mask = if bits == 64 { u64::MAX } else { (1u64 << bits) - 1 };
            let mut x = 0x2545_F491_4F6C_DD1Du64 ^ bits as u64;
            for n in [0usize, 1, 63, 64, 65, 200] {
                let vals: Vec<u64> = (0..n)
                    .map(|_| {
                        x ^= x << 13;
                        x ^= x >> 7;
                        x ^= x << 17;
                        x & mask
                    })
                    .collect();
                let mut w = vec![0u64; words(n, bits)];
                pack_into(&mut w, &vals, bits);
                for (i, &v) in vals.iter().enumerate() {
                    assert_eq!(read(&w, i, bits), v, "{bits} bits, value {i} of {n}");
                }
            }
        }
    }

    #[test]
    fn each_encoding_reads_back() {
        let cases: Vec<Vec<i64>> = vec![
            vec![5; 100],
            (0..1000).map(|i| (i * 7919) % 1000 - 300).collect(),
            (0..1000).map(|i| i / 37).collect(),
            (0..1000).map(|i| 1_000_000 + i * 3 + i % 5).collect(),
            vec![i64::MIN, i64::MAX, 0],
        ];
        let tags: Vec<u32> = cases.iter().map(|v| encode(v).tag).collect();
        assert_eq!(&tags[..4], &[CONST, PACK, RUNS, LINE]);
        for v in &cases {
            let e = encode(v);
            let block = crate::block::Block::anon(crate::block::kind::FACTS, 1 << 20);
            let p: *mut IntCol = block.alloc_t(1);
            unsafe { IntCol::place(p, &block, &e) };
            let c = unsafe { &*p };
            let got: Vec<i64> = (0..v.len()).map(|i| c.get(i)).collect();
            assert_eq!(&got, v, "{}", c.tag_name());
            let mut each = Vec::new();
            c.for_each(|x| each.push(x));
            assert_eq!(&each, v);
            // A window of values at once, from any place (`Dec::fill`).
            let d = c.dec();
            for (lo, m) in [(0, v.len()), (1, v.len() - 1), (v.len() / 3, v.len() / 3), (v.len() - 1, 1)] {
                let mut out = vec![0i64; m];
                d.fill(lo, &mut out);
                assert_eq!(&out[..], &v[lo..lo + m], "{} from {lo}", c.tag_name());
                out.fill(0);
                c.read_range(lo, &mut out);
                assert_eq!(&out[..], &v[lo..lo + m], "{} read as a range from {lo}", c.tag_name());
            }
            gathers_back(c, v);
        }
    }

    /// Places read a batch at a time (`IntCol::gather`) as `get` reads each: scattered, ascending with repeats (a
    /// probe's candidates, which stay in a run or group), descending, and none.
    fn gathers_back(c: &IntCol, v: &[i64]) {
        let n = v.len() as u32;
        let scattered: Vec<u32> = (0..700u32).map(|i| i.wrapping_mul(2_654_435_761) % n).collect();
        let ascending: Vec<u32> = (0..700u32).map(|i| (i / 3) * 7 % n).collect();
        let descending: Vec<u32> = (0..n).rev().step_by(3).collect();
        // Consecutive places (`contiguous`, read by `unpack`), from the start and from inside; and consecutive but one,
        // past the eighth and in the tail, which reads each place.
        let run = |lo: u32, m: u32| -> Vec<u32> { (lo..(lo + m).min(n)).collect() };
        let mut broken = run(n / 5, 40);
        if broken.len() > 37 {
            broken[13] = broken[13].wrapping_add(1) % n;
            broken[37] = 0;
        }
        for at in [scattered, ascending, descending, vec![n - 1, 0, n - 1], Vec::new(), run(0, n), run(1, 4), run(n / 3, 19), broken] {
            let mut out = vec![0i64; at.len()];
            c.gather(&at, &mut out);
            for (&i, &g) in at.iter().zip(&out) {
                assert_eq!(g, v[i as usize], "{} place {i}, gathered", c.tag_name());
            }
        }
    }

    /// Decision 0622 step 4: a column of few values spread wide is a `DICT` for reads at random (`choose_for_reads`),
    /// smaller than every other encoding, and reads back by position, in order, and by search where sorted; across
    /// pieces packed in parallel, and at a code width of one bit. `choose` (the packed store's) takes none. A column
    /// of many values, or of few close together, is not one.
    #[test]
    fn a_column_of_few_values_spread_wide_is_a_dictionary() {
        let spread = [-(1i64 << 40), 7, 1 << 50, 3, i64::MAX - 5];
        let cases: Vec<Vec<i64>> = vec![
            (0..3 * PIECE as i64 + 11).map(|i| spread[(i * 2_654_435_761 % 5) as usize]).collect(),
            (0..1000i64).map(|i| if i % 3 == 0 { 1 << 45 } else { -9 }).collect(),
        ];
        for v in &cases {
            let c = choose_for_reads(v);
            assert_eq!(c.tag, DICT, "{c:?}");
            let others = choose(v);
            assert!(c.bytes() < others.bytes() && others.tag != DICT, "{c:?} against {others:?}");
            let block = crate::block::Block::anon(crate::block::kind::FACTS, 8 << 20);
            let p: *mut IntCol = block.alloc_t(1);
            let words: *mut u64 = block.alloc_t(c.data_words + c.runs_words);
            let (data, runs) = unsafe { IntCol::lay_out_at(p, words, &c) };
            write(&c, v, data, runs);
            let col = unsafe { &*p };
            assert!((0..v.len()).all(|i| col.get(i) == v[i] && col.dec().get(i) == v[i]), "a value read back");
            // A window at once (`Dec::fill`, the packer's ranged read): a dictionary's codes, not read as a line.
            for (lo, m) in [(0, v.len()), (1, v.len() - 1), (v.len() / 3, v.len() / 3), (v.len() - 1, 1)] {
                let mut out = vec![0i64; m];
                col.dec().fill(lo, &mut out);
                assert_eq!(&out[..], &v[lo..lo + m], "a window from {lo}");
            }
            let mut each = Vec::new();
            col.for_each(|x| each.push(x));
            assert_eq!(&each, v);
        }
        // Sorted, it is a few runs, and `RUNS` is smaller: the same values written in the unsorted column's `DICT`
        // (the same values and count, so the same widths) are searched by their values.
        let c = choose_for_reads(&cases[0]);
        let mut sorted = cases[0].clone();
        sorted.sort_unstable();
        assert_ne!(choose_for_reads(&sorted).tag, DICT);
        let block = crate::block::Block::anon(crate::block::kind::FACTS, 8 << 20);
        let p: *mut IntCol = block.alloc_t(1);
        let words: *mut u64 = block.alloc_t(c.data_words + c.runs_words);
        let (data, runs) = unsafe { IntCol::lay_out_at(p, words, &c) };
        write(&c, &sorted, data, runs);
        let col = unsafe { &*p };
        for key in spread.iter().copied().chain([0, i64::MIN]) {
            let want = (sorted.partition_point(|&x| x < key), sorted.partition_point(|&x| x <= key));
            assert_eq!(col.equal_range(0, sorted.len(), key), want, "{key}");
            assert_eq!(col.lower_bound(0, sorted.len(), key), want.0, "{key}");
        }
        // Many values, or few within a small range: not a dictionary.
        assert_ne!(choose_for_reads(&(0..5000i64).map(|i| i * 2_654_435_761 % 100_000).collect::<Vec<_>>()).tag, DICT);
        assert_ne!(choose_for_reads(&(0..5000i64).map(|i| i % 4).collect::<Vec<_>>()).tag, DICT);
    }

    #[test]
    fn parallel_pieces_pack_as_one_thread_does() {
        let n = 5 * PIECE + 77;
        let mut x = 0x2545_F491_4F6C_DD1Du64;
        let mut rnd = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let cases: Vec<Vec<i64>> = vec![
            (0..n).map(|_| (rnd() % 100_000) as i64 - 5).collect(),
            (0..n as i64).map(|i| i / 37).collect(),
            (0..n as i64).map(|i| -7_000_000 + i * 3 + (rnd() % 5) as i64).collect(),
            (0..n).map(|_| 1_000 + (rnd() % 2) as i64).collect(),
            (0..n).map(|_| rnd() as i64).collect(),
        ];
        let one = rayon::ThreadPoolBuilder::new().num_threads(1).build().unwrap();
        let many = rayon::ThreadPoolBuilder::new().num_threads(4).build().unwrap();
        for v in &cases {
            let (a, b) = (one.install(|| encode(v)), many.install(|| encode(v)));
            assert_eq!((a.tag, a.bits, a.nruns), (b.tag, b.bits, b.nruns));
            assert!(a.data == b.data && a.runs == b.runs, "{} words differ", a.tag);
            let block = crate::block::Block::anon(crate::block::kind::FACTS, 8 << 20);
            let p: *mut IntCol = block.alloc_t(1);
            unsafe { IntCol::place(p, &block, &b) };
            let c = unsafe { &*p };
            assert!((0..n).all(|i| c.get(i) == v[i]), "{} reads back", c.tag_name());
        }
        let tags: Vec<u32> = cases.iter().map(|v| encode(v).tag).collect();
        assert_eq!(&tags[..3], &[PACK, RUNS, LINE]);
    }

    /// K-R1 (decision 0456): `GROUPS` reads back every value, is chosen for node ids clustered by document (sorted,
    /// and in a run's order), and searches as a scan does.
    #[test]
    fn groups_reads_every_value() {
        let mut x = 0x2545_F491_4F6C_DD1Du64;
        let mut rnd = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        // Node ids of 300 documents, each 40..2,000 nodes with gaps: `document << 32 | slot << 18 | index`.
        let mut sorted = Vec::new();
        for d in 0..300i64 {
            let mut low = 0i64;
            for _ in 0..40 + rnd() % 1960 {
                low += 1 + (rnd() % 3) as i64;
                sorted.push((d + 17) << 32 | low);
            }
        }
        // The same ids in a run's order: grouped by document, shuffled within each.
        let mut clustered = sorted.clone();
        for c in clustered.chunk_by_mut(|a, b| a >> 32 == b >> 32) {
            for i in (1..c.len()).rev() {
                c.swap(i, (rnd() as usize) % (i + 1));
            }
        }
        let n = sorted.len();
        let random: Vec<i64> = (0..3 * PIECE + 5).map(|_| rnd() as i64).collect();
        let edge: Vec<i64> = (0..1000).map(|i| if i % 128 < 64 { i64::MIN + i } else { i64::MAX - i }).collect();
        // Sorted: a group's 128 ids span about 256 (9 bits, and its entry); shuffled within a document, about the
        // document's size (up to 12 bits). An 8-byte cell is 64.
        for (v, most) in [(&sorted, 12), (&clustered, 15)] {
            let e = encode(v);
            assert_eq!(e.tag, GROUPS, "ids clustered by document");
            assert!(e.bytes() * 8 < most * v.len(), "{} bits a value", e.bytes() * 8 / v.len());
        }
        for v in [&sorted, &clustered, &random, &edge] {
            let c = choose(v);
            let mut data = vec![0u64; groups_words(v).0];
            let mut runs = vec![0u64; groups_words(v).1];
            let g = Choice { tag: GROUPS, data_words: data.len(), runs_words: runs.len(), ..groups_choice(v) };
            write(&g, v, &mut data, &mut runs);
            let block = crate::block::Block::anon(crate::block::kind::FACTS, 64 << 20);
            let p: *mut IntCol = block.alloc_t(1);
            let e = Encoded { tag: g.tag, bits: g.bits, rbits: g.rbits, nruns: g.nruns, base: g.base, slope: 0, rmin: 0, n: g.n, data, runs };
            unsafe { IntCol::place(p, &block, &e) };
            let col = unsafe { &*p };
            assert!((0..v.len()).all(|i| col.get(i) == v[i]), "groups reads back ({} chose {})", v.len(), TAG_NAMES[c.tag as usize]);
            gathers_back(col, v);
        }
        let block = crate::block::Block::anon(crate::block::kind::FACTS, 16 << 20);
        let p: *mut IntCol = block.alloc_t(1);
        unsafe { IntCol::place(p, &block, &encode(&sorted)) };
        let d = unsafe { &*p }.dec();
        for _ in 0..2000 {
            let (a, b) = ((rnd() as usize) % (n + 1), (rnd() as usize) % (n + 1));
            let (lo, hi) = (a.min(b), a.max(b));
            let key = if rnd() % 2 == 0 && lo < hi { sorted[lo + (rnd() as usize) % (hi - lo)] } else { sorted[(rnd() as usize) % n] + 1 };
            let want = lo + sorted[lo..hi].partition_point(|&y| y < key);
            let end = lo + sorted[lo..hi].partition_point(|&y| y <= key);
            assert_eq!(d.equal_range(lo, hi, key), (want, end), "{lo}..{hi} {key}");
        }
    }

    /// `GROUPS`' choice for `v`, whichever encoding `choose` takes.
    fn groups_choice(v: &[i64]) -> Choice {
        let (lo, ghi) = v.chunks(GROUP).map(|g| range_of(g, 0..g.len())).fold((i64::MAX, i64::MIN), |(a, b), (x, _)| (a.min(x), b.max(x)));
        let gbits: usize = v.chunks(GROUP).map(|g| { let (x, y) = range_of(g, 0..g.len()); g.len() * bits_for((y as i128 - x as i128) as u64) as usize }).sum();
        let ng = v.len().div_ceil(GROUP);
        let (gb, eb) = (bits_for((ghi as i128 - lo as i128) as u64), WIDTH_BITS + bits_for(gbits as u64));
        Choice { tag: GROUPS, bits: gb, rbits: eb, nruns: ng as u32, base: lo, slope: 0, rmin: 0, n: v.len(), data_words: gbits / 64 + 2, runs_words: words(ng, gb) + words(ng, eb) }
    }

    fn groups_words(v: &[i64]) -> (usize, usize) {
        let c = groups_choice(v);
        (c.data_words, c.runs_words)
    }

    #[test]
    fn searches_agree_with_a_scan() {
        let mut x = 0x9E37_79B9_7F4A_7C15u64;
        let mut rnd = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        // Sorted columns of each encoding, near linear and skewed, with ranges inside them.
        let mut skew: Vec<i64> = (0..3000).map(|i: i64| i * i * i / 1000 + (rnd() % 3) as i64).collect();
        skew.sort();
        let cases: Vec<Vec<i64>> = vec![
            vec![7; 50],
            (0..3000).collect(),
            (0..3000).map(|i| i / 7).collect(),
            (0..3000).map(|i| 5 * i + (rnd() % 4) as i64).collect(),
            skew,
            (0..3000).map(|i| if i < 2990 { 0 } else { 1 << 40 }).collect(),
        ];
        for v in &cases {
            let e = encode(v);
            let block = crate::block::Block::anon(crate::block::kind::FACTS, 1 << 20);
            let p: *mut IntCol = block.alloc_t(1);
            unsafe { IntCol::place(p, &block, &e) };
            let d = unsafe { &*p }.dec();
            let n = v.len();
            for _ in 0..400 {
                let (a, b) = ((rnd() as usize) % (n + 1), (rnd() as usize) % (n + 1));
                let (lo, hi) = (a.min(b), a.max(b));
                let key = match rnd() % 3 {
                    0 if lo < hi => v[lo + (rnd() as usize) % (hi - lo)],
                    1 => v[(rnd() as usize) % n] + 1,
                    _ => v[0] - 2 + (rnd() % ((v[n - 1] - v[0]) as u64 + 4)) as i64,
                };
                let want = lo + v[lo..hi].partition_point(|&y| y < key);
                let end = lo + v[lo..hi].partition_point(|&y| y <= key);
                assert_eq!(d.lower_bound(lo, hi, key), want, "{} {lo}..{hi} {key}", e.tag);
                assert_eq!(d.equal_range(lo, hi, key), (want, end), "{} {lo}..{hi} {key}", e.tag);
            }
        }
    }
}
