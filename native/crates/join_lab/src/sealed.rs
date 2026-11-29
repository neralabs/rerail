//! What a launch's stages read of their relations' columns: each relation's chunks, sealed (decision 0622, each by
//! its frozen encoding) or raw, by column, and its rows. The join program's reads of a sealed chunk go through its
//! encoding (`rerail_ukl_rust::lanes::col_sealed`), so the census says which encodings a launch's joins read.

use rerail_blocks::relation::Relation;
use rerail_blocks::rows::chunk_rows;
use rerail_ukl_rust::join_program::Record;
use std::collections::BTreeMap;

/// One relation's census: its rows and, by column, its chunks' rows by encoding (`raw` where not sealed).
pub struct Census {
    pub job: u32,
    pub mode: u32,
    pub rows: u32,
    pub cols: Vec<BTreeMap<&'static str, (u32, u64)>>,
}

/// The census of each record's relation (none for a view's, or a chain's: their rows lie in several blocks).
pub fn census(records: &[Record]) -> Vec<Census> {
    records
        .iter()
        .filter_map(|r| {
            // SAFETY: a record's stage and its relation's descriptor, in the launch's buffers its `Loaded` holds.
            let s = unsafe { &*r.stage };
            if r.r.is_null() || s.r_view != 0 || s.v_has != 0 {
                return None;
            }
            let rel = unsafe { &*(r.r.add(s.r_at as usize) as *const Relation) };
            let rows = &rel.rows;
            let len = rows.len();
            let nchunks = rows.nchunks.load(std::sync::atomic::Ordering::Relaxed) as usize;
            let cols = (0..rows.ncols as usize)
                .map(|c| {
                    let d = rows.col(c);
                    let mut by: BTreeMap<&'static str, (u32, u64)> = BTreeMap::new();
                    let mut first = 0u64;
                    for k in 0..nchunks {
                        if first >= u64::from(len) {
                            break;
                        }
                        let n = chunk_rows(k, rows.min_log).min(u64::from(len) - first);
                        let name = d.sealed(k).map_or("raw", |ic| ic.tag_name());
                        let e = by.entry(name).or_default();
                        e.0 += 1;
                        e.1 += n;
                        first += chunk_rows(k, rows.min_log);
                    }
                    by
                })
                .collect();
            Some(Census { job: r.job, mode: s.mode, rows: len, cols })
        })
        .collect()
}

impl Census {
    pub fn line(&self) -> String {
        let cols: Vec<String> = self
            .cols
            .iter()
            .enumerate()
            .map(|(c, by)| {
                let parts: Vec<String> = by.iter().map(|(n, (k, rows))| format!("{n} {k}ch/{rows}r")).collect();
                format!("c{c}[{}]", parts.join(" "))
            })
            .collect();
        format!("job {:5} mode {:2} rows {:8}  {}", self.job, self.mode, self.rows, cols.join(" "))
    }
}

/// Every value of every sealed chunk of the records' relations (each relation once), as `(column, place)` reads,
/// by encoding.
pub fn reads(records: &[Record]) -> BTreeMap<&'static str, Vec<(*const u8, u32)>> {
    let mut seen = std::collections::HashSet::new();
    let mut by: BTreeMap<&'static str, Vec<(*const u8, u32)>> = BTreeMap::new();
    for r in records {
        // SAFETY: as `census`'s.
        let s = unsafe { &*r.stage };
        if r.r.is_null() || s.r_view != 0 || s.v_has != 0 {
            continue;
        }
        let d = unsafe { r.r.add(s.r_at as usize) };
        if !seen.insert(d as usize) {
            continue;
        }
        let rows = unsafe { &(*(d as *const Relation)).rows };
        let len = u64::from(rows.len());
        let nchunks = rows.nchunks.load(std::sync::atomic::Ordering::Relaxed) as usize;
        for c in 0..rows.ncols as usize {
            let mut first = 0u64;
            for k in 0..nchunks {
                if first >= len {
                    break;
                }
                let n = chunk_rows(k, rows.min_log).min(len - first);
                if let Some(ic) = rows.col(c).sealed(k) {
                    let v = by.entry(ic.tag_name()).or_default();
                    v.extend((0..n as u32).map(|i| (std::ptr::from_ref(ic).cast::<u8>(), i)));
                }
                first += chunk_rows(k, rows.min_log);
            }
        }
    }
    // Each encoding's reads in an order of their own (a multiplicative step through them), as a probe's rows come.
    for v in by.values_mut() {
        let n = v.len();
        let step = (0..).map(|k| 2_654_435_761usize.wrapping_add(2 * k) % n.max(2)).find(|&s| s > 0 && gcd(s, n) == 1).unwrap_or(1);
        let old = v.clone();
        for (j, x) in v.iter_mut().enumerate() {
            *x = old[(j * step) % n];
        }
    }
    by
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// Each encoding's reads timed through `read` (`repeat` times, the best): its reads and ns a read.
pub fn time(by: &BTreeMap<&'static str, Vec<(*const u8, u32)>>, repeat: usize, read: unsafe fn(*const u8, u32) -> u64) -> Vec<(&'static str, usize, f64, u64)> {
    by.iter()
        .map(|(&tag, v)| {
            let mut best = f64::MAX;
            let mut sum = 0u64;
            for _ in 0..repeat {
                let t = std::time::Instant::now();
                let mut s = 0u64;
                for &(ic, i) in v {
                    // SAFETY: a sealed chunk's column and a place within its rows.
                    s = s.wrapping_add(unsafe { read(ic, i) });
                }
                best = best.min(t.elapsed().as_secs_f64());
                sum = std::hint::black_box(s);
            }
            (tag, v.len(), best * 1e9 / v.len().max(1) as f64, sum)
        })
        .collect()
}
