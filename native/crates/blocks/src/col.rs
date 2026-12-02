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
//!   for a relation's sealed chunks only (`for_reads`), where it is smaller than every other encoding.
//!
//! Reads are arithmetic on the words: the same on a GPU, where a column is read for its bandwidth and the extra
//! instructions to decode it cost nothing.

//! The encoder (the choice by exact size, the packers) is the floor's (`rerail_delta_core::flat::encode`), with no
//! heap; this module is its parallel driver (`Par`, the engine's cores) and the writers that place a column in a block.
use crate::block::Block;
// The format and its reads: the floor's one definition (`rerail_delta_core::col`).
pub use rerail_delta_core::col::{CONST, DICT, Dec, GROUPS, IntCol, LINE, PACK, RUNS, TAG_NAMES};
// The encoder: the floor's (*Flat Views and Lifecycles* step 4).
pub use rerail_delta_core::flat::encode::{CHUNK, Choice, Line, RUNS_FOR_READS, Stats, Vals, each_in};
use rerail_delta_core::flat::encode::{self as enc, Pieces, Serial};
use rerail_delta_core::col::{GROUP, WIDTH_BITS, rd_bit};

/// Measurement aid: every read of a column's values, counted by the kind it reads (a sealed chunk's `IntCol` tag, or
/// a chunk not sealed: 4 bytes, 4 bytes under key runs, 8 bytes) and by how (a value alone, a gather's values, a
/// range's values, a search), with each gather's size. Counted only in builds with `test-hooks` and only while `ON`
/// (the lab's `RERAIL_COUNT_READS`): one relaxed load a read otherwise.
pub mod reads {
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
    pub static ON: AtomicBool = AtomicBool::new(false);
    /// The census switched on or off: `ON`, and the floor's hook (`rerail_delta_core::col::census`) that tells it the
    /// columns' reads, which are the floor's (`IntCol`'s and `ColDir`'s).
    pub fn count(on: bool) {
        ON.store(on, Relaxed);
        rerail_delta_core::col::census::set(on.then_some(sealed as rerail_delta_core::col::census::Hook));
    }
    /// A read, as the floor's hook tells it.
    fn sealed(r: rerail_delta_core::col::census::Read<'_>) {
        use rerail_delta_core::col::census::Read;
        match r {
            Read::Sealed(c, how, n) => {
                let (at, kind) = (c as *const super::IntCol as usize, c.tag as usize);
                if how == GATHER {
                    gathered_at(at, kind, n, || Some(super::chunk_stats(c)));
                } else {
                    note_at(at, kind, how, n, || Some(super::chunk_stats(c)));
                }
            }
            Read::Raw(at, kind, how, n) => note_at(at, kind, how, n, || None),
            Read::Via(dir) => via(dir),
        }
    }
    /// The kinds: the six tags, then a chunk not sealed.
    pub const KINDS: [&str; 9] = ["const", "pack", "runs", "line", "groups", "dict", "raw 4 bytes", "raw 4 bytes + runs", "raw 8 bytes"];
    pub use rerail_delta_core::col::census::{RAW4, RAW4_RUNS, RAW8};
    /// How: [values read alone, gathers, values gathered, ranges, values in ranges, searches].
    pub const HOW: [&str; 6] = ["single values", "gathers", "values gathered", "ranges", "values in ranges", "searches"];
    pub use rerail_delta_core::col::census::{GATHER, RANGE, SEARCH, SINGLE};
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

/// Chunk `c`'s `ChunkStats` (its values decoded once).
pub fn chunk_stats(c: &IntCol) -> ChunkStats {
    let mut v = Vec::with_capacity(c.len());
    c.for_each(|x| v.push(x));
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
    let group_width = if c.tag == GROUPS {
        let dec = c.dec();
        let groups = n.div_ceil(GROUP);
        (0..groups).map(|k| (rd_bit(dec.runs, dec.entries + k * dec.rbits as usize, dec.rmask) & ((1 << WIDTH_BITS) - 1)) as f64).sum::<f64>() / groups.max(1) as f64
    } else {
        f64::NAN
    };
    ChunkStats { n, bytes: std::mem::size_of::<IntCol>() + 8 * (c.data.len() + c.runs.len()), raw_bytes: 8 * n, bits: c.bits, group_width, distinct, range_bits, sorted, mean_step, pack_bits: range_bits.max(1), dict_bits }
}


/// Values a piece of a parallel pass holds. A multiple of 64, so a piece's values pack into whole words of its own.
pub(crate) const PIECE: usize = enc::PIECE;

/// The pieces of `0..n`, each `PIECE` values (the last the rest), run by `f` in parallel when there are several and
/// `par`; one after another when not (a caller whose own items are the parallel work: a twin's, decision 0736).
pub(crate) fn over_pieces<T: Send>(par: bool, n: usize, f: impl Fn(std::ops::Range<usize>) -> T + Sync) -> Vec<T> {
    let k = n.div_ceil(PIECE).max(1);
    if k == 1 {
        return vec![f(0..n)];
    }
    if !par {
        return (0..k).map(|p| f(p * PIECE..((p + 1) * PIECE).min(n))).collect();
    }
    use rayon::prelude::*;
    rerail_context::on_cores(|| (0..k).into_par_iter().map(|p| f(p * PIECE..((p + 1) * PIECE).min(n))).collect())
}

/// The host's driver of a pass: its pieces in parallel on the engine's cores, joined in order.
pub(crate) struct Par;

impl Pieces for Par {
    fn fold<T: Send>(&self, n: usize, f: impl Fn(std::ops::Range<usize>) -> T + Sync, join: impl Fn(T, T) -> T) -> T {
        // One piece: run here, nothing collected.
        if n <= PIECE {
            return f(0..n);
        }
        over_pieces(true, n, f).into_iter().reduce(join).expect("a pass has a piece")
    }

    /// Every piece counted at once, their counts summed in order, then every piece written at once from its sum.
    fn scan(&self, n: usize, count: impl Fn(std::ops::Range<usize>) -> usize + Sync, each: impl Fn(std::ops::Range<usize>, usize) -> usize + Sync) {
        if enc::pieces(n) == 1 {
            each(0..n, 0);
            return;
        }
        let counts = over_pieces(true, n, count); // copy: not block data (the host's sums of its pieces' counts)
        let first: Vec<usize> = counts.iter().scan(0, |at, &k| Some(std::mem::replace(at, *at + k))).collect(); // copy: not block data (as `counts`)
        over_pieces(true, n, |r| each(r.clone(), first[r.start / PIECE]));
    }
}

/// Packs `vals` (each under `2^bits`) into `out`, which is zero and `words(vals.len(), bits)` long.
pub fn pack_into(out: &mut [u64], vals: &[u64], bits: u32) {
    enc::pack_into(out, vals, bits, &Par)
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

/// The smallest encoding of `v`: one pass for the range and the runs, one for the line's residuals (when a sample
/// says the line may win), each in pieces in parallel.
pub fn choose<V: Vals + ?Sized>(v: &V) -> Choice {
    enc::choose(v, usize::MAX, &Par, None)
}

/// `choose`, one piece after another: for a caller whose items are the parallel work.
pub fn choose_serial<V: Vals + ?Sized>(v: &V) -> Choice {
    enc::choose(v, usize::MAX, &Serial, None)
}

/// `v`'s encoding for a column read at random, by position (a relation's sealed chunk, decision 0622): every read a
/// few words. `RUNS` only with few runs, its read a search of their starts; `GROUPS` holds long runs about as small,
/// its read three words. `DICT` where it is smaller than all of them, its read two words. The floor's `IntFrom`
/// plans it, its distinct values counted in a work region of the host's; `f` is given the choice, the values and
/// `DICT`'s distinct values (empty for any other encoding).
pub fn for_reads<V: Vals, R>(v: V, f: impl FnOnce(&Choice, &V, &[i64]) -> R) -> R {
    use rerail_delta_core::flat::{Arena, Bucket, IntFrom, Region, arena::HEAD};
    let bytes = HEAD + enc::distinct_bytes(v.len());
    // The host's work room, never read before the arena's claims write it.
    let mut room: Vec<u64> = Vec::with_capacity(bytes.div_ceil(8));
    // SAFETY: the vector's room, `bytes` long and 8-byte aligned, held while the arena lives and nowhere else.
    let a = Arena::init(unsafe { Region::from_raw(room.as_mut_ptr().cast::<u8>(), bytes) }, Bucket::Phase).expect("a work region's arena");
    let plan = IntFrom::plan(v, Some(&a), 0).expect("`distinct_bytes` bounds what the count claims");
    f(plan.choice(), plan.vals(), plan.dict())
}

/// Packs `v` as `c` chose into `data` and `runs` (clear, `c.data_words` and `c.runs_words` long), in pieces in
/// parallel: the floor's writers (`encode::write`), on the engine's cores. `dict`: `DICT`'s distinct values, sorted
/// (`for_reads`'s); empty for any other encoding.
pub fn write<V: Vals + ?Sized>(c: &Choice, v: &V, data: &mut [u64], runs: &mut [u64], dict: &[i64]) {
    enc::write(c, v, data, runs, dict, &Par)
}

/// `write`, one piece after another: for a caller whose items are the parallel work.
pub fn write_serial<V: Vals + ?Sized>(c: &Choice, v: &V, data: &mut [u64], runs: &mut [u64], dict: &[i64]) {
    enc::write(c, v, data, runs, dict, &Serial)
}

/// The smallest of the encodings for `v`, packed.
pub fn encode(v: &[i64]) -> Encoded {
    let c = choose(v);
    let (mut data, mut runs) = (vec![0u64; c.data_words], vec![0u64; c.runs_words]);
    write(&c, v, &mut data, &mut runs, &[]);
    Encoded { tag: c.tag, bits: c.bits, rbits: c.rbits, nruns: c.nruns, base: c.base, slope: c.slope, rmin: c.rmin, n: c.n, data, runs }
}

/// A column's writes that take room from a block: its descriptor and its words, allocated there.
pub trait IntColW {
    /// Writes `e` into `block` at `this`.
    ///
    /// # Safety
    /// `this` is zeroed memory in `block`, which is open.
    unsafe fn place(this: *mut IntCol, block: &Block, e: &Encoded) {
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
                // copy: derived: the column's encoding, as `encode` made it, written once into its block.
                std::ptr::copy_nonoverlapping(e.data.as_ptr(), d, e.data.len());
                block.span(&raw const (*this).data, d, e.data.len());
            }
            if !e.runs.is_empty() {
                let r: *mut u64 = block.alloc_t(e.runs.len());
                // copy: derived: its runs, the same.
                std::ptr::copy_nonoverlapping(e.runs.as_ptr(), r, e.runs.len());
                block.span(&raw const (*this).runs, r, e.runs.len());
            }
        }
    }

    /// Writes `c`'s descriptor into `block` at `this` and allocates its words there, zero: the slices `write`
    /// packs the column into. Laid out first, columns can then be written in parallel.
    ///
    /// # Safety
    /// `this` is zeroed memory in `block`, which is open; the slices are written by one writer each.
    #[allow(clippy::mut_from_ref)]
    unsafe fn lay_out<'b>(this: *mut IntCol, block: &'b Block, c: &Choice) -> (&'b mut [u64], &'b mut [u64]) {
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
            block.span(&raw const (*this).data, d, c.data_words);
            let data = std::slice::from_raw_parts_mut(d, c.data_words);
            if c.runs_words == 0 {
                return (data, &mut []);
            }
            let r: *mut u64 = block.alloc_t(c.runs_words);
            block.span(&raw const (*this).runs, r, c.runs_words);
            (data, std::slice::from_raw_parts_mut(r, c.runs_words))
        }
    }

    /// Writes `c`'s descriptor at `this` with its words at `words` (`c.data_words`, then `c.runs_words`, zeroed),
    /// the slices `write` packs the column into: a descriptor and its words in one piece of a block, given back as
    /// one (a relation's sealed chunk, decision 0622).
    ///
    /// # Safety
    /// `this` and `words` are zeroed memory in `block`, `words` holding `c.data_words + c.runs_words` words.
    #[allow(clippy::mut_from_ref)]
    unsafe fn lay_out_at<'b>(this: *mut IntCol, block: &Block, words: *mut u64, c: &Choice) -> (&'b mut [u64], &'b mut [u64]) {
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
            block.span(&raw const (*this).data, words, c.data_words);
            let data = std::slice::from_raw_parts_mut(words, c.data_words);
            if c.runs_words == 0 {
                return (data, &mut []);
            }
            let r = words.add(c.data_words);
            block.span(&raw const (*this).runs, r, c.runs_words);
            (data, std::slice::from_raw_parts_mut(r, c.runs_words))
        }
    }
}

impl IntColW for IntCol {}

#[cfg(test)]
mod tests {
    use super::*;
    use rerail_delta_core::col::{GROUP, GROUP_LOG, WIDTH_BITS, bits_for, words};
    use rerail_delta_core::flat::encode::range_of;
    use rerail_delta_core::col::{mask_of, rd, read};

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
                let p: *mut IntCol = block.alloc_t(1);
                for_reads(&v[..], |ch, _, dict| {
                    let words: *mut u64 = block.alloc_t(ch.data_words + ch.runs_words);
                    let (data, runs) = unsafe { IntCol::lay_out_at(p, &block, words, ch) };
                    write(ch, &v, data, runs, dict);
                });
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
        // A few values (a small put's columns, `packed::plan_col`'s few): every length to 16, in each shape.
        let mut cols = cols;
        for n in 1..=16i64 {
            cols.push((0..n).map(|_| 42).collect());
            cols.push((0..n).map(|i| i / 3 * 1000).collect());
            cols.push((0..n).map(|i| 7 * i - 3).collect());
            cols.push((0..n).map(|i| 5 * i + (rnd() % 3) as i64).collect());
            cols.push((0..n).map(|_| (rnd() % 100_000) as i64).collect());
            cols.push((0..n).map(|_| rnd() as i64).collect());
            cols.push((0..n).map(|i| (i << 40) - (rnd() % 9) as i64).collect());
        }
        for v in &cols {
            let n = v.len();
            let parts = over_pieces(true, n, |r| {
                let mut st = Stats::piece(v[0], v[n - 1], n, (r.start > 0).then(|| v[r.start - 1]));
                for i in r {
                    st.push(i, v[i]);
                }
                st
            });
            let got = parts.into_iter().reduce(Stats::join).unwrap().choice(n);
            assert_eq!(format!("{got:?}"), format!("{:?}", choose(&v[..])), "a column of {n} from {}", v[0]);
            // Gathering only what that encoding takes (`Stats::wants`), a value or a chunk at a time, takes it too;
            // gathering the range alone takes PACK (or the constant).
            for (want, tag) in [(Stats::wants(got.tag), got.tag), (0, if got.tag == CONST { CONST } else { PACK })] {
                let mut by_value = Stats::piece(v[0], v[n - 1], n, None).wanting(want);
                let mut by_chunk = by_value;
                for (i, &x) in v.iter().enumerate() {
                    by_value.push(i, x);
                }
                for (k, c) in v.chunks(100).enumerate() {
                    by_chunk.push_chunk(k * 100, c);
                }
                for st in [by_value, by_chunk] {
                    let c = st.choice(n);
                    assert_eq!(c.tag, tag, "a column of {n} from {}, gathering {want}", v[0]);
                    if tag == got.tag {
                        assert_eq!(c, got, "a column of {n} from {}, gathering {want}", v[0]);
                    }
                }
            }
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

    /// `IntCol::get` of a column of runs finds each position's run by a fixed count of halvings, at every run count
    /// from 1 (and so at a count not a power of two) and runs of uneven lengths, at their first and last positions.
    #[test]
    fn a_column_of_runs_reads_each_position_at_every_run_count() {
        let mut runs_seen = 0;
        for nruns in 1..=40usize {
            let v: Vec<i64> = (0..nruns).flat_map(|k| std::iter::repeat_n(k as i64 * 11 - 50, 1 + (k * 7) % 13)).collect();
            let e = encode(&v);
            let block = crate::block::Block::anon(crate::block::kind::FACTS, 1 << 20);
            let p: *mut IntCol = block.alloc_t(1);
            unsafe { IntCol::place(p, &block, &e) };
            let c = unsafe { &*p };
            runs_seen += usize::from(c.tag == RUNS);
            let got: Vec<i64> = (0..v.len()).map(|i| c.get(i)).collect();
            assert_eq!(got, v, "{} of {nruns} runs", c.tag_name());
        }
        assert!(runs_seen > 30, "{runs_seen} of the columns were RUNS");
    }

    /// Decision 0622 step 4: a column of few values spread wide is a `DICT` for reads at random (`for_reads`),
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
            for_reads(&v[..], |c, _, dict| {
                assert_eq!(c.tag, DICT, "{c:?}");
                let others = choose(v);
                assert!(c.bytes() < others.bytes() && others.tag != DICT, "{c:?} against {others:?}");
                let block = crate::block::Block::anon(crate::block::kind::FACTS, 8 << 20);
                let p: *mut IntCol = block.alloc_t(1);
                let words: *mut u64 = block.alloc_t(c.data_words + c.runs_words);
                let (data, runs) = unsafe { IntCol::lay_out_at(p, &block, words, c) };
                write(c, v, data, runs, dict);
                let col = unsafe { &*p };
                assert!((0..v.len()).all(|i| col.get(i) == v[i] && col.dec().get(i) == v[i]), "a value read back");
                let mut each = Vec::new();
                col.for_each(|x| each.push(x));
                assert_eq!(&each, v);
                // A run of values decoded at once (`Dec::fill`, the packer's ranged read: a dictionary's codes, not read as a
                // line), from the start, from within and its last.
                for lo in [0, 1, v.len() / 2, v.len() - 1] {
                    let mut out = vec![0i64; (v.len() - lo).min(300)];
                    col.dec().fill(lo, &mut out);
                    assert_eq!(out, v[lo..lo + out.len()], "values {lo}.. filled");
                }
            });
        }
        // Sorted, it is a few runs, and `RUNS` is smaller: the same values written in the unsorted column's `DICT`
        // (the same values and count, so the same widths and the same dictionary) are searched by their values.
        let tag = |v: &[i64]| for_reads(v, |c, _, _| c.tag);
        let mut sorted = cases[0].clone();
        sorted.sort_unstable();
        assert_ne!(tag(&sorted), DICT);
        for_reads(&cases[0][..], |c, _, dict| {
            let block = crate::block::Block::anon(crate::block::kind::FACTS, 8 << 20);
            let p: *mut IntCol = block.alloc_t(1);
            let words: *mut u64 = block.alloc_t(c.data_words + c.runs_words);
            let (data, runs) = unsafe { IntCol::lay_out_at(p, &block, words, c) };
            write(c, &sorted, data, runs, dict);
            let col = unsafe { &*p };
            for key in spread.iter().copied().chain([0, i64::MIN]) {
                let want = (sorted.partition_point(|&x| x < key), sorted.partition_point(|&x| x <= key));
                assert_eq!(col.equal_range(0, sorted.len(), key), want, "{key}");
                assert_eq!(col.lower_bound(0, sorted.len(), key), want.0, "{key}");
            }
        });
        // Many values, or few within a small range: not a dictionary.
        assert_ne!(tag(&(0..5000i64).map(|i| i * 2_654_435_761 % 100_000).collect::<Vec<_>>()), DICT);
        assert_ne!(tag(&(0..5000i64).map(|i| i % 4).collect::<Vec<_>>()), DICT);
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
            write(&g, v, &mut data, &mut runs, &[]);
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
