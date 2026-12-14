//! A `min` or `max` bodies' stage's windows, in its operator cache (R14, S4c; the *Incremental Primitives* page, "S4c,
//! amended: the window in the stage's cache").
//!
//! A group's window is the values of its bindings nearest the extreme, each with its support (its bindings of that
//! value), and its bindings past the window counted (`n`). It depends on the stage's history (deletions shrink it, a
//! rederive doubles its room), so it is no answer: it is what the stage reads to go fast and could make again from its
//! inputs, 0736's operator cache (P§11.3). `G`, the extreme, stays the answer, in its trace.
//!
//! The window lies in the cache block past its header (`cache::ENTRIES_AT`), its bytes the cache's entries' length
//! (`cache::USED_AT`; 0, as `cache_open` leaves a cache read as ∅: no window). Its offsets are its own (from its start),
//! so a relayout moves it whole. It holds:
//!
//! - a header (`WN_*`): the entries' key width (`X`'s columns at most), each table's slots, those claimed (live and let
//!   go) and those live, the tables' and the arena's places, the arena's room, the bytes it has given out and those
//!   live;
//! - a **group table**, open-addressed by `(m, X)` (`m` the aggregate's `M`, the body's head): each group's `w` (its
//!   window's values), `n` (its bindings past them), `cap` (the window's room), its heap's place, room and length, its
//!   flags (`GF_G`: `G` holds its extreme), its extreme `g` and its far end `far`;
//! - a **value table**, open-addressed by `(m, X, x)`: each window value's support;
//! - an **arena** of heaps: each group's window values as an interval heap (its near end the extreme, its far end
//!   `far`), its room twice its `cap`. A value whose support reached 0 is removed from the value table and left in the
//!   heap, dead, until it reaches an end (`peek_live`); its group's heap is built again from its live values when the
//!   dead pass them (`rebuild`), so a heap holds at most `2·cap` values.
//!
//! The tables are at most half full, never reusing a let-go slot: `room` lays the window out again (`relayout`) when
//! a step's new entries would pass half, or its new heaps the arena's room, or the arena's let-go bytes pass its live
//! ones. A relayout makes each table four times its live entries (16 the least) and the arena twice its live bytes and
//! the step's need: each entry and heap byte is moved O(1) times amortized.

use crate::cache::{ENTRIES_AT, USED_AT};
use crate::chains as ch;
use crate::wave::row_hash;
use rerail_blocks::gens::{set_word, word};

/// The window's start in the cache block.
pub const W: usize = ENTRIES_AT;
/// The header's words, from the window's start: the key width; the group table's slots, claimed and live; the value
/// table's; the group table's, the value table's and the arena's places; the arena's room, the bytes given out, and
/// those live.
pub const WN_NX: usize = 0;
pub const WN_GCAP: usize = 4;
pub const WN_GFILL: usize = 8;
pub const WN_GLIVE: usize = 12;
pub const WN_VCAP: usize = 16;
pub const WN_VFILL: usize = 20;
pub const WN_VLIVE: usize = 24;
pub const WN_GT: usize = 28;
pub const WN_VT: usize = 32;
pub const WN_ARENA: usize = 36;
pub const WN_ROOM: usize = 40;
pub const WN_BUMP: usize = 44;
pub const WN_LIVE: usize = 48;
pub const WN_BYTES: usize = 64;
/// An entry's state (its first word): never claimed, live, let go (its slot passed over by a probe, reused by none).
pub const EMPTY: u32 = 0;
pub const LIVE: u32 = 1;
pub const GONE: u32 = 2;
/// A group entry past its state, its `m` and its `X` (`nx` columns): its `w`, `n` and `cap`; its heap's place (from the
/// arena's start), room (values) and length; its flags; its extreme and its far end.
pub const GE_W: usize = 0;
pub const GE_N: usize = 4;
pub const GE_CAP: usize = 8;
pub const GE_HEAP: usize = 12;
pub const GE_ROOM: usize = 16;
pub const GE_LEN: usize = 20;
pub const GE_FLAGS: usize = 24;
pub const GE_G: usize = 32;
pub const GE_FAR: usize = 40;
pub const GE_TAIL: usize = 48;
/// `G` holds the group's extreme (`(X, g)`): a group whose window emptied keeps it until its rederive.
pub const GF_G: u32 = 1;
/// A heap's room: twice its window's (its live values at most `cap`, its dead at most its live).
pub const HEAP_ROOM: u32 = 2;

/// A group entry's bytes, its key `nx` columns wide.
pub const fn gbytes(nx: usize) -> usize {
    8 + 8 * nx + GE_TAIL
}

/// A value entry's bytes: its state and `m`, `(X, x)`, its support.
pub const fn vbytes(nx: usize) -> usize {
    8 + 8 * (nx + 1) + 8
}

/// Whether value `a` lies nearer than `b` to operator `op`'s extreme: below it for `min`, above it for `max`.
pub const fn nearer(op: u32, a: i64, b: i64) -> bool {
    if op == ch::AGG_MIN { a < b } else { a > b }
}

/// Whether value `a` lies farther than `b` from operator `op`'s extreme.
pub const fn farther(op: u32, a: i64, b: i64) -> bool {
    nearer(op, b, a)
}

/// Whether the cache holds a window (laid out: its entries' length not 0).
pub fn laid(c: &[u8]) -> bool {
    word::<u64>(c, USED_AT) != 0
}

/// A word of the window at `b` (its start; `W` but in a relayout).
fn hw(c: &[u8], b: usize, at: usize) -> usize {
    word::<u32>(c, b + at) as usize
}
fn set_hw(c: &mut [u8], b: usize, at: usize, v: usize) {
    set_word::<u32>(c, b + at, v as u32);
}

/// The window's key width (0: no window).
pub fn width(c: &[u8]) -> usize {
    if laid(c) { hw(c, W, WN_NX) } else { 0 }
}

/// Group slot `s`'s byte, of the window at `b`.
fn gslot(c: &[u8], b: usize, s: usize) -> usize {
    b + hw(c, b, WN_GT) + s * gbytes(hw(c, b, WN_NX))
}
fn vslot(c: &[u8], b: usize, s: usize) -> usize {
    b + hw(c, b, WN_VT) + s * vbytes(hw(c, b, WN_NX))
}

/// Whether the entry at `at` is live, of `m`, its key `key` (its first columns).
fn is(c: &[u8], at: usize, m: u32, key: &[i64]) -> bool {
    word::<u32>(c, at) == LIVE && word::<u32>(c, at + 4) == m && key.iter().enumerate().all(|(j, &v)| word::<i64>(c, at + 8 + 8 * j) == v)
}

/// The entry of `m` and `key` in the table of `cap` slots from `slot(s)`, probed from its hash: `Ok` its byte, or `Err`
/// the byte of the first never-claimed slot.
fn probe(c: &[u8], cap: usize, slot: impl Fn(usize) -> usize, m: u32, key: &[i64]) -> Result<usize, usize> {
    let mask = cap - 1;
    let mut s = row_hash(m, key) as usize & mask;
    loop {
        let at = slot(s);
        match word::<u32>(c, at) {
            EMPTY => return Err(at),
            LIVE if is(c, at, m, key) => return Ok(at),
            _ => s = (s + 1) & mask,
        }
    }
}

/// A key as the window's entries hold it: `X` padded with 0 to the key width `nx` (every aggregate's keys one width),
/// then for a value its value. Its columns: `nx`, or `nx + 1` with a value.
fn key_of(nx: usize, x: &[i64], v: Option<i64>) -> ([i64; ch::MAX_ARITY + 1], usize) {
    assert!(x.len() <= nx, "a key within the window's width");
    let mut key = [0i64; ch::MAX_ARITY + 1];
    key[..x.len()].copy_from_slice(x);
    if let Some(v) = v {
        key[nx] = v;
    }
    (key, nx + usize::from(v.is_some()))
}

/// Group `(m, x)`'s entry, when the window holds it (none of a key wider than its entries: `room` has not laid it out
/// for that aggregate yet).
pub fn gfind(c: &[u8], m: u32, x: &[i64]) -> Option<usize> {
    if !laid(c) || x.len() > hw(c, W, WN_NX) {
        return None;
    }
    let (key, n) = key_of(hw(c, W, WN_NX), x, None);
    probe(c, hw(c, W, WN_GCAP), |s| gslot(c, W, s), m, &key[..n]).ok()
}

/// Value `(m, x, v)`'s entry, when the window holds it.
pub fn vfind(c: &[u8], m: u32, x: &[i64], v: i64) -> Option<usize> {
    if !laid(c) || x.len() > hw(c, W, WN_NX) {
        return None;
    }
    let (key, n) = key_of(hw(c, W, WN_NX), x, Some(v));
    probe(c, hw(c, W, WN_VCAP), |s| vslot(c, W, s), m, &key[..n]).ok()
}

/// A new entry of `m` and `key` claimed at `at` (a never-claimed slot `probe` found), its table's claimed and live
/// counts (`fill`, `live`) up one.
fn claim(c: &mut [u8], b: usize, at: usize, m: u32, key: &[i64], (fill, live): (usize, usize)) {
    set_word::<u32>(c, at, LIVE);
    set_word::<u32>(c, at + 4, m);
    for (j, &v) in key.iter().enumerate() {
        set_word::<i64>(c, at + 8 + 8 * j, v);
    }
    set_hw(c, b, fill, hw(c, b, fill) + 1);
    set_hw(c, b, live, hw(c, b, live) + 1);
}

/// Group `(m, x)` added (the window does not hold it): its entry, `w = n = 0`, `cap`, and a heap of room `HEAP_ROOM ·
/// cap` given out of the arena (`room` reserved it). Its byte.
pub fn gadd(c: &mut [u8], m: u32, x: &[i64], cap: u32) -> usize {
    let (key, n) = key_of(hw(c, W, WN_NX), x, None);
    let at = probe(c, hw(c, W, WN_GCAP), |s| gslot(c, W, s), m, &key[..n]).expect_err("a group the window does not hold");
    claim(c, W, at, m, &key[..n], (WN_GFILL, WN_GLIVE));
    let t = at + 8 + 8 * hw(c, W, WN_NX);
    for (f, v) in [(GE_W, 0), (GE_N, 0), (GE_CAP, cap), (GE_LEN, 0), (GE_FLAGS, 0)] {
        set_word::<u32>(c, t + f, v);
    }
    set_word::<i64>(c, t + GE_G, 0);
    set_word::<i64>(c, t + GE_FAR, 0);
    let heap = alloc(c, HEAP_ROOM * cap);
    set_word::<u32>(c, t + GE_HEAP, heap);
    set_word::<u32>(c, t + GE_ROOM, HEAP_ROOM * cap);
    at
}

/// Group entry `at`'s field `f` (`GE_*`).
pub fn gf(c: &[u8], at: usize, f: usize) -> u32 {
    word::<u32>(c, at + 8 + 8 * hw(c, W, WN_NX) + f)
}
pub fn set_gf(c: &mut [u8], at: usize, f: usize, v: u32) {
    let t = at + 8 + 8 * hw(c, W, WN_NX) + f;
    set_word::<u32>(c, t, v);
}
pub fn gv(c: &[u8], at: usize, f: usize) -> i64 {
    word::<i64>(c, at + 8 + 8 * hw(c, W, WN_NX) + f)
}
pub fn set_gv(c: &mut [u8], at: usize, f: usize, v: i64) {
    let t = at + 8 + 8 * hw(c, W, WN_NX) + f;
    set_word::<i64>(c, t, v);
}

/// Group entry `at` let go, its heap's room given back.
pub fn gremove(c: &mut [u8], at: usize) {
    free(c, gf(c, at, GE_ROOM));
    set_word::<u32>(c, at, GONE);
    set_hw(c, W, WN_GLIVE, hw(c, W, WN_GLIVE) - 1);
}

/// Group entry `at`'s heap given a new room of `HEAP_ROOM · cap` (a rederive's: its old one given back), emptied.
pub fn regroup(c: &mut [u8], at: usize, cap: u32) {
    free(c, gf(c, at, GE_ROOM));
    let heap = alloc(c, HEAP_ROOM * cap);
    for (f, v) in [(GE_HEAP, heap), (GE_ROOM, HEAP_ROOM * cap), (GE_LEN, 0), (GE_CAP, cap), (GE_W, 0), (GE_N, 0)] {
        set_gf(c, at, f, v);
    }
}

/// Value `(m, x, v)` added with support `sup` (the window does not hold it).
pub fn vadd(c: &mut [u8], m: u32, x: &[i64], v: i64, sup: u32) {
    let (key, n) = key_of(hw(c, W, WN_NX), x, Some(v));
    let at = probe(c, hw(c, W, WN_VCAP), |s| vslot(c, W, s), m, &key[..n]).expect_err("a value the window does not hold");
    claim(c, W, at, m, &key[..n], (WN_VFILL, WN_VLIVE));
    set_support(c, at, sup);
}

/// Value entry `at`'s support.
pub fn support(c: &[u8], at: usize) -> u32 {
    word::<u32>(c, at + 8 + 8 * (hw(c, W, WN_NX) + 1))
}
pub fn set_support(c: &mut [u8], at: usize, sup: u32) {
    let t = at + 8 + 8 * (hw(c, W, WN_NX) + 1);
    set_word::<u32>(c, t, sup);
}

/// Value entry `at` let go (its support reached 0, or its window dropped it).
pub fn vremove(c: &mut [u8], at: usize) {
    set_word::<u32>(c, at, GONE);
    set_hw(c, W, WN_VLIVE, hw(c, W, WN_VLIVE) - 1);
}

/// `values` values' room given out of the arena: its place, from the arena's start.
fn alloc(c: &mut [u8], values: u32) -> u32 {
    let (bump, bytes) = (hw(c, W, WN_BUMP), 8 * values as usize);
    assert!(bump + bytes <= hw(c, W, WN_ROOM), "a heap's room, reserved by `room`");
    set_hw(c, W, WN_BUMP, bump + bytes);
    set_hw(c, W, WN_LIVE, hw(c, W, WN_LIVE) + bytes);
    bump as u32
}

fn free(c: &mut [u8], values: u32) {
    set_hw(c, W, WN_LIVE, hw(c, W, WN_LIVE) - 8 * values as usize);
}

// ---- a group's heap: an interval heap of its window's values -----------------------------------------------------

/// A group's heap: its values' first byte and its operator (its near end the extreme).
#[derive(Clone, Copy)]
pub struct Heap {
    pub at: usize,
    pub op: u32,
}

impl Heap {
    /// Group entry `g`'s heap, for operator `op`.
    pub fn of(c: &[u8], g: usize, op: u32) -> Heap {
        Heap { at: W + hw(c, W, WN_ARENA) + gf(c, g, GE_HEAP) as usize, op }
    }
    fn get(&self, c: &[u8], i: usize) -> i64 {
        word::<i64>(c, self.at + 8 * i)
    }
    fn set(&self, c: &mut [u8], i: usize, v: i64) {
        set_word::<i64>(c, self.at + 8 * i, v);
    }
    fn swap(&self, c: &mut [u8], i: usize, j: usize) {
        let (a, b) = (self.get(c, i), self.get(c, j));
        self.set(c, i, b);
        self.set(c, j, a);
    }
    fn near(&self, a: i64, b: i64) -> bool {
        nearer(self.op, a, b)
    }

    /// The value at `i` up the near ends' chain: past each parent's near end it is nearer than.
    fn up_near(&self, c: &mut [u8], mut i: usize) {
        while i / 2 > 0 {
            let p = 2 * ((i / 2 - 1) / 2);
            if !self.near(self.get(c, i), self.get(c, p)) {
                break;
            }
            self.swap(c, i, p);
            i = p;
        }
    }

    /// The value at `i` up the far ends' chain.
    fn up_far(&self, c: &mut [u8], mut i: usize) {
        while i / 2 > 0 {
            let p = 2 * ((i / 2 - 1) / 2) + 1;
            if !self.near(self.get(c, p), self.get(c, i)) {
                break;
            }
            self.swap(c, i, p);
            i = p;
        }
    }

    /// `v` pushed onto the heap of `len` values: O(log len). Its length after.
    pub fn push(&self, c: &mut [u8], len: usize, v: i64) -> usize {
        let i = len;
        self.set(c, i, v);
        if i % 2 == 1 {
            // Its node's far slot: its pair ordered, then up the chain of its end.
            if self.near(v, self.get(c, i - 1)) {
                self.swap(c, i, i - 1);
                self.up_near(c, i - 1);
            } else {
                self.up_far(c, i);
            }
        } else if i > 0 {
            // A node of one value: up whichever chain its parent's interval does not hold it on.
            let p = 2 * ((i / 2 - 1) / 2);
            if self.near(v, self.get(c, p)) {
                self.up_near(c, i);
            } else if self.near(self.get(c, p + 1), v) {
                self.up_far(c, i);
            }
        }
        len + 1
    }

    /// The heap's near end (its extreme), of `len ≥ 1` values.
    pub fn near_end(&self, c: &[u8]) -> i64 {
        self.get(c, 0)
    }

    /// Its far end.
    pub fn far_end(&self, c: &[u8], len: usize) -> i64 {
        self.get(c, usize::from(len > 1))
    }

    /// The near end popped, of `len ≥ 1` values: the last value sifted down the near ends' chain, O(log len). The
    /// value and the length after.
    pub fn pop_near(&self, c: &mut [u8], len: usize) -> (i64, usize) {
        let v = self.get(c, 0);
        let len = len - 1;
        if len == 0 {
            return (v, 0);
        }
        let mut x = self.get(c, len);
        let mut n = 0usize;
        loop {
            let mut best = None;
            for k in [2 * n + 1, 2 * n + 2].map(|cn| 2 * cn) {
                if k < len && best.is_none_or(|b| self.near(self.get(c, k), self.get(c, b))) {
                    best = Some(k);
                }
            }
            let Some(k) = best else { break };
            if !self.near(self.get(c, k), x) {
                break;
            }
            self.set(c, 2 * n, self.get(c, k));
            n = k / 2;
            // `x` into the child's near slot: within its node's interval.
            if k + 1 < len && self.near(self.get(c, k + 1), x) {
                let t = self.get(c, k + 1);
                self.set(c, k + 1, x);
                x = t;
            }
        }
        self.set(c, 2 * n, x);
        (v, len)
    }

    /// The far end popped, of `len ≥ 1` values: O(log len). The value and the length after.
    pub fn pop_far(&self, c: &mut [u8], len: usize) -> (i64, usize) {
        if len == 1 {
            return (self.get(c, 0), 0);
        }
        let v = self.get(c, 1);
        let len = len - 1;
        if len == 1 {
            return (v, 1);
        }
        let mut x = self.get(c, len);
        let mut n = 0usize;
        loop {
            // Each child's far value: its far slot, or a one-value node's value.
            let mut best = None;
            for cn in [2 * n + 1, 2 * n + 2] {
                let k = if 2 * cn + 1 < len {
                    2 * cn + 1
                } else if 2 * cn < len {
                    2 * cn
                } else {
                    continue;
                };
                if best.is_none_or(|b| self.near(self.get(c, b), self.get(c, k))) {
                    best = Some(k);
                }
            }
            let Some(k) = best.filter(|&k| self.near(x, self.get(c, k))) else {
                self.set(c, 2 * n + 1, x);
                break;
            };
            self.set(c, 2 * n + 1, self.get(c, k));
            if k % 2 == 0 {
                // A one-value node's (a leaf's): `x` in its place.
                self.set(c, k, x);
                break;
            }
            n = k / 2;
            // `x` into the child's far slot: within its node's interval.
            if self.near(x, self.get(c, 2 * n)) {
                let t = self.get(c, 2 * n);
                self.set(c, 2 * n, x);
                x = t;
            }
        }
        (v, len)
    }
}

/// Group entry `g`'s heap of operator `op` (its group `(m, x)`) built again from its live values: each dead value's
/// entry let go, the live kept in place, then pushed one by one: O(len log len), against the dead values it lets go.
/// Its length after.
pub fn rebuild(c: &mut [u8], g: usize, op: u32, m: u32, x: &[i64]) -> usize {
    let h = Heap::of(c, g, op);
    let len = gf(c, g, GE_LEN) as usize;
    let mut kept = 0;
    for i in 0..len {
        let v = h.get(c, i);
        let e = vfind(c, m, x, v).expect("a heap's value has its entry");
        if support(c, e) > 0 {
            h.set(c, kept, v);
            kept += 1;
        } else {
            vremove(c, e);
        }
    }
    let mut n = 0;
    for i in 0..kept {
        n = h.push(c, n, h.get(c, i));
    }
    set_gf(c, g, GE_LEN, n as u32);
    n
}

// ---- room ---------------------------------------------------------------------------------------------------------

/// A window's layout: its key width, its tables' slots, its arena's room (bytes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub nx: usize,
    pub gcap: usize,
    pub vcap: usize,
    pub room: usize,
}

impl Layout {
    /// Its bytes.
    pub const fn bytes(&self) -> usize {
        WN_BYTES + self.gcap * gbytes(self.nx) + self.vcap * vbytes(self.nx) + self.room
    }
}

/// The layout a step needs, when the window's does not hold it (`None`: it does): `ng` groups and `nv` values more at
/// most, `need` bytes of heaps more, keys of `nx` columns. Laid out again when a table would pass half full, the arena
/// its room, or its let-go bytes its live ones.
pub fn needs(c: &[u8], nx: usize, ng: usize, nv: usize, need: usize) -> Option<Layout> {
    let fresh = |glive: usize, vlive: usize, live: usize, nx: usize| Layout {
        nx,
        gcap: (4 * (glive + ng)).max(16).next_power_of_two(),
        vcap: (4 * (vlive + nv)).max(16).next_power_of_two(),
        room: (2 * (live + need)).max(1024),
    };
    if !laid(c) {
        return Some(fresh(0, 0, 0, nx));
    }
    let h = |at| hw(c, W, at);
    let (bump, live, room) = (h(WN_BUMP), h(WN_LIVE), h(WN_ROOM));
    let over = nx > h(WN_NX) || 2 * (h(WN_GFILL) + ng) > h(WN_GCAP) || 2 * (h(WN_VFILL) + nv) > h(WN_VCAP) || bump + need > room || bump - live > live.max(need);
    over.then(|| fresh(h(WN_GLIVE), h(WN_VLIVE), live, nx.max(h(WN_NX))))
}

/// The bytes past the window's start that `relayout` reaches (its new layout built past the old one, then moved).
pub fn reach(c: &[u8], l: &Layout) -> usize {
    W + if laid(c) { (word::<u64>(c, USED_AT) as usize).next_multiple_of(8) } else { 0 } + l.bytes()
}

/// The window laid out at `l`: built past the old one (its tables' slots marked never claimed, each live group and its
/// heap, each live value moved there, the heaps packed), then moved to the window's start. A cache with no window
/// starts empty.
pub fn relayout(c: &mut [u8], l: &Layout) {
    let old = laid(c).then(|| (word::<u64>(c, USED_AT) as usize).next_multiple_of(8));
    let b = W + old.unwrap_or(0);
    let gt = WN_BYTES;
    let vt = gt + l.gcap * gbytes(l.nx);
    let arena = vt + l.vcap * vbytes(l.nx);
    for (at, v) in [(WN_NX, l.nx), (WN_GCAP, l.gcap), (WN_GFILL, 0), (WN_GLIVE, 0), (WN_VCAP, l.vcap), (WN_VFILL, 0), (WN_VLIVE, 0), (WN_GT, gt), (WN_VT, vt), (WN_ARENA, arena), (WN_ROOM, l.room), (WN_BUMP, 0), (WN_LIVE, 0)] {
        set_hw(c, b, at, v);
    }
    for s in 0..l.gcap {
        set_word::<u32>(c, b + gt + s * gbytes(l.nx), EMPTY);
    }
    for s in 0..l.vcap {
        set_word::<u32>(c, b + vt + s * vbytes(l.nx), EMPTY);
    }
    if old.is_some() {
        let onx = hw(c, W, WN_NX);
        let mut key = [0i64; ch::MAX_ARITY + 1];
        for s in 0..hw(c, W, WN_GCAP) {
            let at = gslot(c, W, s);
            if word::<u32>(c, at) != LIVE {
                continue;
            }
            let m = word::<u32>(c, at + 4);
            for (j, k) in key.iter_mut().enumerate().take(l.nx) {
                *k = if j < onx { word::<i64>(c, at + 8 + 8 * j) } else { 0 };
            }
            let to = probe(c, l.gcap, |s| b + gt + s * gbytes(l.nx), m, &key[..l.nx]).expect_err("a group once");
            claim(c, b, to, m, &key[..l.nx], (WN_GFILL, WN_GLIVE));
            let (src, dst) = (at + 8 + 8 * onx, to + 8 + 8 * l.nx);
            for f in (0..GE_TAIL).step_by(4) {
                set_word::<u32>(c, dst + f, word::<u32>(c, src + f));
            }
            // Its heap packed into the new arena.
            let (room, len) = (word::<u32>(c, src + GE_ROOM) as usize, word::<u32>(c, src + GE_LEN) as usize);
            let from = W + hw(c, W, WN_ARENA) + word::<u32>(c, src + GE_HEAP) as usize;
            let bump = hw(c, b, WN_BUMP);
            for i in 0..len {
                set_word::<i64>(c, b + arena + bump + 8 * i, word::<i64>(c, from + 8 * i));
            }
            set_word::<u32>(c, dst + GE_HEAP, bump as u32);
            set_hw(c, b, WN_BUMP, bump + 8 * room);
            set_hw(c, b, WN_LIVE, hw(c, b, WN_LIVE) + 8 * room);
        }
        for s in 0..hw(c, W, WN_VCAP) {
            let at = vslot(c, W, s);
            if word::<u32>(c, at) != LIVE {
                continue;
            }
            let m = word::<u32>(c, at + 4);
            for (j, k) in key.iter_mut().enumerate().take(l.nx + 1) {
                *k = if j < onx { word::<i64>(c, at + 8 + 8 * j) } else if j == l.nx { word::<i64>(c, at + 8 + 8 * onx) } else { 0 };
            }
            let to = probe(c, l.vcap, |s| b + vt + s * vbytes(l.nx), m, &key[..=l.nx]).expect_err("a value once");
            claim(c, b, to, m, &key[..=l.nx], (WN_VFILL, WN_VLIVE));
            set_word::<u32>(c, to + 8 + 8 * (l.nx + 1), word::<u32>(c, at + 8 + 8 * (onx + 1)));
        }
        c.copy_within(b..b + l.bytes(), W);
    }
    set_word::<u64>(c, USED_AT, l.bytes() as u64);
}

/// The window's facts (C9 compares a cache by them: its tables' layout is its claims' order's): the header's live
/// counts, each live group (its `m` and key, its window's fields but its heap's place, its heap's values in order) and
/// each live value (its `m`, key and support). Each fact a row; `Facts::of` sorts them.
#[cfg(any(test, feature = "facts"))]
pub fn facts(c: &[u8]) -> alloc::vec::Vec<alloc::vec::Vec<i64>> {
    use alloc::vec::Vec;
    let mut out = alloc::vec![alloc::vec![-1, i64::from(laid(c))]];
    if !laid(c) {
        return out;
    }
    let nx = hw(c, W, WN_NX);
    out.push([WN_NX, WN_GLIVE, WN_VLIVE, WN_LIVE].iter().map(|&at| hw(c, W, at) as i64).collect());
    for s in 0..hw(c, W, WN_GCAP) {
        let at = gslot(c, W, s);
        if word::<u32>(c, at) != LIVE {
            continue;
        }
        let mut f: Vec<i64> = alloc::vec![0, i64::from(word::<u32>(c, at + 4))];
        f.extend((0..nx).map(|j| word::<i64>(c, at + 8 + 8 * j)));
        f.extend([GE_W, GE_N, GE_CAP, GE_ROOM, GE_LEN, GE_FLAGS].map(|x| i64::from(gf(c, at, x))));
        f.extend([GE_G, GE_FAR].map(|x| gv(c, at, x)));
        let h = Heap::of(c, at, 0);
        f.extend((0..gf(c, at, GE_LEN) as usize).map(|i| h.get(c, i)));
        out.push(f);
    }
    for s in 0..hw(c, W, WN_VCAP) {
        let at = vslot(c, W, s);
        if word::<u32>(c, at) != LIVE {
            continue;
        }
        let mut f: Vec<i64> = alloc::vec![1, i64::from(word::<u32>(c, at + 4))];
        f.extend((0..=nx).map(|j| word::<i64>(c, at + 8 + 8 * j)));
        f.push(i64::from(support(c, at)));
        out.push(f);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;
    use std::collections::BTreeSet;
    use std::vec;

    /// The interval heap against a sorted set: pushes, pops at either end, for both operators.
    #[test]
    fn a_heap_pops_its_ends_in_order() {
        for op in [ch::AGG_MIN, ch::AGG_MAX] {
            for seed in 0..40u64 {
                let mut c = vec![0u8; 8 * 512];
                let h = Heap { at: 0, op };
                let (mut len, mut set) = (0usize, BTreeSet::new());
                let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
                let mut next = || {
                    x ^= x << 13;
                    x ^= x >> 7;
                    x ^= x << 17;
                    x
                };
                for _ in 0..400 {
                    let r = next();
                    if r % 3 != 0 && len < 500 {
                        let v = (next() % 1000) as i64 - 500;
                        if set.insert(v) {
                            len = h.push(&mut c, len, v);
                        }
                    } else if len > 0 {
                        let (near, far) = if op == ch::AGG_MIN { (*set.first().unwrap(), *set.last().unwrap()) } else { (*set.last().unwrap(), *set.first().unwrap()) };
                        assert_eq!((h.near_end(&c), h.far_end(&c, len)), (near, far), "op {op} seed {seed}");
                        let (v, l) = if r % 2 == 0 { h.pop_near(&mut c, len) } else { h.pop_far(&mut c, len) };
                        assert_eq!(v, if r % 2 == 0 { near } else { far }, "op {op} seed {seed}");
                        set.remove(&v);
                        len = l;
                    }
                }
            }
        }
    }
}
