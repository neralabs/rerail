//! A measurement aid (`RERAIL_STAGE_PROF=<file>`): the join program's time by its items' kinds, each kind's stage by
//! its read (its mode, its view or relation, whether it is keyed), and the stratum whose launch ran it (`set_tag`, the
//! launching thread's, carried to the threads that run its groups). Each item's time is the processor's tick counter
//! read before and after it (`ticks`: arm64's `CNTVCT_EL0`, x86-64's `rdtsc`, as MLDB's `tick_counter.h`), never a
//! system call: `thread_selfcounts` and `CLOCK_THREAD_CPUTIME_ID` were one an item, and on 256-row items they were most
//! of what the table said (decision 0747). Summed in each thread's table, and written to the file as the process exits.
//! Off, an item costs one load.
//!
//! A tick is the machine's time, not the thread's: an item whose core another thread took counts that thread's time
//! too (on a DGX Spark with the cross run's strata beside `flow0`, 386 ms where perf sampled 0.13 s, 2026-11-30). So
//! each kind's items are kept in a histogram by their ticks' powers of two, and the table gives besides their sum the
//! sum of those within 8 times the item its time's half reaches (`ns_trimmed`) and the number past it (`long_items`): an
//! item a core was taken from lies there, as does a long item of its own (a skewed bucket), so it is counted, not
//! hidden.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// A kind's items: their number, their ticks, their rows (`t1 - t0` summed), and by their ticks' power of two each
/// one's number and ticks (`hist[b]`: items of `2^(b-1) <= ticks < 2^b`).
#[derive(Clone)]
struct Acc {
    items: u64,
    ticks: u64,
    rows: u64,
    hist: [(u64, u64); 65],
}

impl Default for Acc {
    fn default() -> Acc {
        Acc { items: 0, ticks: 0, rows: 0, hist: [(0, 0); 65] }
    }
}

/// (stratum tag, item kind, stage read) -> its items.
type Table = HashMap<(u32, u32, u32), Acc>;

struct Global {
    file: String,
    /// The tick counter's ticks a second (`ticks_per_second`).
    hz: f64,
    tags: Mutex<Vec<String>>,
    tables: Mutex<Vec<Arc<Mutex<Table>>>>,
}

static GLOBAL: OnceLock<Option<Global>> = OnceLock::new();

fn global() -> Option<&'static Global> {
    GLOBAL
        .get_or_init(|| {
            let file = std::env::var("RERAIL_STAGE_PROF").ok().filter(|f| !f.is_empty())?;
            extern "C" fn at_exit() {
                write();
            }
            // SAFETY: registers a function of no arguments that only reads this module's tables.
            unsafe { libc_atexit(at_exit) };
            Some(Global { file, hz: ticks_per_second(), tags: Mutex::new(vec!["-".into()]), tables: Mutex::new(Vec::new()) })
        })
        .as_ref()
}

unsafe extern "C" {
    #[link_name = "atexit"]
    fn libc_atexit(f: extern "C" fn()) -> i32;
}

thread_local! {
    static TAG: Cell<u32> = const { Cell::new(0) };
    static MINE: RefCell<Option<Arc<Mutex<Table>>>> = const { RefCell::new(None) };
}

/// Whether items are counted.
#[inline]
pub fn on() -> bool {
    global().is_some()
}

/// The tag of `name` (a stratum's), made once.
pub fn intern(name: &str) -> u32 {
    let Some(g) = global() else { return 0 };
    let mut t = g.tags.lock().unwrap();
    if let Some(i) = t.iter().position(|x| x == name) {
        return i as u32;
    }
    t.push(name.to_owned());
    (t.len() - 1) as u32
}

/// This thread's tag.
pub fn tag() -> u32 {
    TAG.with(Cell::get)
}

/// Sets this thread's tag; the one it had.
pub fn set_tag(t: u32) -> u32 {
    TAG.with(|c| c.replace(t))
}

/// The processor's tick counter (MLDB's `ticks()`): arm64's virtual count (`CNTVCT_EL0`), x86-64's time stamp
/// counter (`rdtsc`); a register read, no system call. 0 elsewhere (its items count, their time none).
#[inline(always)]
pub fn ticks() -> u64 {
    #[cfg(target_arch = "aarch64")]
    {
        let t: u64;
        // SAFETY: reads the virtual count, which user code may read on macOS and Linux.
        unsafe { core::arch::asm!("mrs {0}, cntvct_el0", out(reg) t, options(nomem, nostack, preserves_flags)) };
        t
    }
    #[cfg(target_arch = "x86_64")]
    {
        // SAFETY: rdtsc reads the time stamp counter.
        unsafe { core::arch::x86_64::_rdtsc() }
    }
    #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
    {
        0
    }
}

/// The tick counter's ticks a second: arm64's counter's own frequency (`CNTFRQ_EL0`); x86-64's measured once, as the
/// profile starts, against the clock over 10 ms (MLDB's `calc_ticks_per_second`).
fn ticks_per_second() -> f64 {
    #[cfg(target_arch = "aarch64")]
    {
        let f: u64;
        // SAFETY: reads the counter's frequency.
        unsafe { core::arch::asm!("mrs {0}, cntfrq_el0", out(reg) f, options(nomem, nostack, preserves_flags)) };
        f as f64
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let (t0, k0) = (std::time::Instant::now(), ticks());
        while t0.elapsed() < std::time::Duration::from_millis(10) {}
        let (dt, dk) = (t0.elapsed().as_secs_f64(), ticks().wrapping_sub(k0));
        if dk == 0 { 1.0 } else { dk as f64 / dt }
    }
}

/// This thread's table, made at its first item.
fn with_table(g: &'static Global, f: impl FnOnce(&mut Table)) {
    MINE.with(|m| {
        let mut m = m.borrow_mut();
        let t = m.get_or_insert_with(|| {
            let t = Arc::new(Mutex::new(Table::new()));
            g.tables.lock().unwrap().push(Arc::clone(&t));
            t
        });
        f(&mut t.lock().unwrap());
    });
}

/// Adds an item (`since`, its start's `ticks`) to this thread's table: its time, its histogram's bucket, its rows.
#[inline]
pub fn add(kind: u32, read: u32, since: u64, rows: u64) {
    let now = ticks();
    let Some(g) = global() else { return };
    let (d, tag) = (now.wrapping_sub(since), tag());
    with_table(g, |t| {
        let e = t.entry((tag, kind, read)).or_default();
        e.items += 1;
        e.ticks += d;
        e.rows += rows;
        let b = &mut e.hist[(64 - d.leading_zeros()) as usize];
        b.0 += 1;
        b.1 += d;
    });
}

/// Counts `rows` under a kind of no time (a mark's firsts and held hits): no tick read.
#[inline]
pub fn note(kind: u32, read: u32, rows: u64) {
    let Some(g) = global() else { return };
    let tag = tag();
    with_table(g, |t| {
        let e = t.entry((tag, kind, read)).or_default();
        e.items += 1;
        e.rows += rows;
    });
}

/// The tables, summed, as `stratum kind read items ns ns_trimmed long_items rows` lines (the module's doc): a kind's
/// time in nanoseconds, then within 8 times the item its time's half reaches, and its items past that.
fn write() {
    let Some(g) = global() else { return };
    let mut all = Table::new();
    for t in g.tables.lock().unwrap().iter() {
        for (k, v) in t.lock().unwrap().iter() {
            let e = all.entry(*k).or_default();
            e.items += v.items;
            e.ticks += v.ticks;
            e.rows += v.rows;
            for (a, b) in e.hist.iter_mut().zip(&v.hist) {
                a.0 += b.0;
                a.1 += b.1;
            }
        }
    }
    let ns = |t: u64| (t as f64 * 1e9 / g.hz) as u64;
    let tags = g.tags.lock().unwrap();
    let mut rows: Vec<_> = all.into_iter().collect();
    rows.sort_by_key(|(_, v)| std::cmp::Reverse(v.ticks));
    let mut s = String::from("stratum\tkind\tread\titems\tns\tns_trimmed\tlong_items\trows\n");
    for ((tag, kind, read), v) in rows {
        let name = tags.get(tag as usize).map_or("?", String::as_str);
        // The bucket its time's half reaches (a median by time: a kind of many empty items, a split's parts, has its
        // work past them), and the buckets within 8 times it (three powers of two past it).
        let (mut seen, mut median) = (0u64, 0usize);
        for (b, h) in v.hist.iter().enumerate() {
            seen += h.1;
            if 2 * seen >= v.ticks {
                median = b;
                break;
            }
        }
        let (trimmed, long) = v.hist.iter().enumerate().fold((0u64, 0u64), |(t, l), (b, h)| if b <= median + 3 { (t + h.1, l) } else { (t, l + h.0) });
        s.push_str(&format!("{name}\t{kind}\t{read}\t{}\t{}\t{}\t{}\t{}\n", v.items, ns(v.ticks), ns(trimmed), long, v.rows));
    }
    let _ = std::fs::write(&g.file, s);
}
