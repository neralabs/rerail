//! A regex's compile (R13 T9, the *R13 Regexes and Semver* page §4, A): a pattern's text into the program the Pike VM
//! runs (`rx::search`), with the meaning regex 1.13.1 gives it: regex-syntax 0.8.12's grammar, flags and Unicode
//! classes (`ast::parse`, `hir::translate`, `unicode`), and regex-automata 0.4.18's Thompson construction
//! (`nfa::thompson::compiler`'s `c_*` and its `Utf8Compiler`), ported in their meaning, step for step.
//!
//! **One pass.** The pattern is read once, left to right, with no tree: each item is compiled as it is read into a
//! fragment, a run of states in the program with its unpatched exits (holes, a list threaded through the state words
//! themselves). A concatenation patches the last item's holes to the next item's start; an alternation joins its
//! branches by splits; a group is a frame in the scratch, so nothing recurses (UKL runs it as written). A counted
//! repetition copies its item's states, which lie in one run, relocating their links. A class is a sorted list of
//! ranges on a stack in the scratch, with union, intersection, difference, symmetric difference, negation and simple
//! case folding, compiled to UTF-8 by regex-automata's suffix-sharing `Utf8Compiler`.
//!
//! **What the AST and HIR decide, kept.** The parse's refusals (an unclosed group, a repetition of nothing, an
//! unknown escape, a look-around, a back-reference, …), its nesting limit (250, regex's, counted as regex-syntax's
//! `NestLimiter` counts), flags scoped to their group and set from where they are written, a literal folded to a
//! class under `i`, a class folded and negated where the translator folds and negates it, a byte class that is not
//! ASCII refused (UTF-8 mode), and the HIR's repetition rules (`Hir::repetition`: a repeat of what matches only the
//! empty text is at most one; `{0}` is the empty text; `{1}` is the item), with the minimum and maximum lengths that
//! choose regex-automata's form of `x*`.
//!
//! **Work and room.** O(|p| + the program's words + a class's ranges × log of them), the program written into `out`
//! and the rest in `sc`; `Fail::Short` when either is short (the caller gives more: a capacity retry), `Refused`
//! where regex refuses the pattern, or its program would pass `LIMIT_WORDS` (regex's 10 MiB size limit).

use super::rx::{
    L_END, L_END_CRLF, L_END_LF, L_START, L_START_CRLF, L_START_LF, L_WORD_ASCII, L_WORD_ASCII_NEGATE, L_WORD_END_ASCII, L_WORD_END_HALF_ASCII,
    L_WORD_END_HALF_UNICODE, L_WORD_END_UNICODE, L_WORD_START_ASCII, L_WORD_START_HALF_ASCII, L_WORD_START_HALF_UNICODE, L_WORD_START_UNICODE,
    L_WORD_UNICODE, L_WORD_UNICODE_NEGATE, P_EMPTY, P_NAMES_AT, P_SLOTS, P_STACK, P_START, P_STATES, P_STATES_AT, P_WORDS, S_CAPTURE, S_EMPTY,
    S_FAIL, S_LOOK, S_MATCH, S_RANGE, S_SPARSE, S_SPLIT,
};
use super::rx_tables as t;

/// Why a compile made no program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fail {
    /// regex refuses the pattern (or its program passes `LIMIT_WORDS`).
    Refused,
    /// `out` or `sc` is too small: the caller gives more.
    Short,
}

type R<T> = Result<T, Fail>;

const NONE: u32 = u32::MAX;
/// A hole's mark: a field whose state is not known yet holds this bit and the next hole's word (`NONE`: the last).
pub const HOLE: u32 = 1 << 31;
/// regex's nesting limit.
pub const NEST: u32 = 250;
/// The most words a program takes: regex's size limit, 10 MiB.
pub const LIMIT_WORDS: usize = 10 << 18;
/// A Utf8Compiler node's words: its transitions' count, whether it has a last transition and its bytes, then up to 256
/// transitions (first, last, next).
pub const NODE: usize = 4 + 3 * 256;
/// The suffix cache's entries, each its class's version and a state (regex-automata's `Utf8BoundedMap`: a class's
/// entries are those of its version; a miss only costs states).
pub const CACHE: usize = 1024;

// Flags (regex-syntax's `Flags`, each set or not; `x` is the parser's own, `xws`).
const F_I: u32 = 1;
const F_M: u32 = 2;
const F_S: u32 = 4;
const F_SWAP: u32 = 8;
const F_UNI: u32 = 16;
const F_CRLF: u32 = 32;

// An item's AST kinds, for the parse's own rules: none yet, a fragment, a `(?flags)`.
const LAST_NONE: u32 = 0;
const LAST_FRAG: u32 = 1;
const LAST_FLAGS: u32 = 2;

// Assertions (regex-syntax's `AssertionKind`).
const A_START_LINE: u32 = 0;
const A_END_LINE: u32 = 1;
const A_START_TEXT: u32 = 2;
const A_END_TEXT: u32 = 3;
const A_WORD: u32 = 4;
const A_NOT_WORD: u32 = 5;
const A_WORD_START: u32 = 6;
const A_WORD_END: u32 = 7;
const A_WORD_START_HALF: u32 = 8;
const A_WORD_END_HALF: u32 = 9;

// Class set operations.
const OP_AND: u32 = 1;
const OP_MINUS: u32 = 2;
const OP_XOR: u32 = 3;

/// A fragment: its states' first slot (they run to the program's end when it is made), its start, its holes' first
/// and last words, the least and most bytes it matches (`NONE`: it matches nothing), its AST's height (`NestLimiter`).
#[derive(Clone, Copy)]
struct Frag {
    lo: u32,
    start: u32,
    head: u32,
    tail: u32,
    min: u32,
    max: u32,
    h: u32,
}
const FRAG_WORDS: usize = 7;

impl Frag {
    fn words(&self) -> [u32; FRAG_WORDS] {
        [self.lo, self.start, self.head, self.tail, self.min, self.max, self.h]
    }
    fn of(w: &[u32]) -> Frag {
        Frag { lo: w[0], start: w[1], head: w[2], tail: w[3], min: w[4], max: w[5], h: w[6] }
    }
}

/// A group's level: its concatenation so far (the items before its last, then its last), its alternation so far (the
/// branches before this one, joined, and the split waiting for the next), its capture, and the flags and `x` its
/// opening found (restored at its close).
#[derive(Clone, Copy)]
struct Level {
    cat: Frag,
    has: u32,
    items: u32,
    hmax: u32,
    last: u32,
    l: Frag,
    alts: u32,
    alt: Frag,
    pending: u32,
    cap: u32,
    cap_sid: u32,
    flags: u32,
    xws: u32,
}
pub const LEVEL_WORDS: usize = 3 * FRAG_WORDS + 10;

impl Level {
    fn new() -> Level {
        let z = Frag { lo: 0, start: 0, head: NONE, tail: NONE, min: 0, max: 0, h: 0 };
        Level { cat: z, has: 0, items: 0, hmax: 0, last: LAST_NONE, l: z, alts: 0, alt: z, pending: NONE, cap: NONE, cap_sid: NONE, flags: 0, xws: 0 }
    }
    fn save(&self, w: &mut [u32]) {
        w[0..7].copy_from_slice(&self.cat.words());
        w[7..14].copy_from_slice(&self.l.words());
        w[14..21].copy_from_slice(&self.alt.words());
        w[21..31].copy_from_slice(&[self.has, self.items, self.hmax, self.last, self.alts, self.pending, self.cap, self.cap_sid, self.flags, self.xws]);
    }
    fn load(w: &[u32]) -> Level {
        Level {
            cat: Frag::of(&w[0..7]),
            l: Frag::of(&w[7..14]),
            alt: Frag::of(&w[14..21]),
            has: w[21],
            items: w[22],
            hmax: w[23],
            last: w[24],
            alts: w[25],
            pending: w[26],
            cap: w[27],
            cap_sid: w[28],
            flags: w[29],
            xws: w[30],
        }
    }
}

fn add_len(a: u32, b: u32) -> u32 {
    if a == NONE || b == NONE { NONE } else { (u64::from(a) + u64::from(b)).min(u64::from(NONE - 1)) as u32 }
}
fn mul_len(a: u32, k: u32) -> u32 {
    if a == NONE { NONE } else { (u64::from(a) * u64::from(k)).min(u64::from(NONE - 1)) as u32 }
}
fn utf8_len(c: u32) -> u32 {
    if c < 0x80 { 1 } else if c < 0x800 { 2 } else if c < 0x1_0000 { 3 } else { 4 }
}
/// The next and previous characters (a character's ranges never hold a surrogate: regex-syntax's `Bound`).
fn inc(c: u32) -> u32 {
    if c == 0xD7FF { 0xE000 } else { c + 1 }
}
fn dec(c: u32) -> u32 {
    if c == 0xE000 { 0xD7FF } else { c - 1 }
}
fn is_hex(c: u32) -> bool {
    (c >= u32::from(b'0') && c <= u32::from(b'9')) || (c | 0x20) >= u32::from(b'a') && (c | 0x20) <= u32::from(b'f')
}
fn hex_val(c: u32) -> u32 {
    if c <= u32::from(b'9') { c - u32::from(b'0') } else { (c | 0x20) - u32::from(b'a') + 10 }
}
/// regex-syntax's `is_meta_character` and `is_escapeable_character`.
fn is_meta(c: u32) -> bool {
    matches!(c, 0x5C | 0x2E | 0x2B | 0x2A | 0x3F | 0x28 | 0x29 | 0x7C | 0x5B | 0x5D | 0x7B | 0x7D | 0x5E | 0x24 | 0x23 | 0x26 | 0x2D | 0x7E)
}
fn is_escapeable(c: u32) -> bool {
    if is_meta(c) {
        return true;
    }
    if c >= 0x80 {
        return false;
    }
    let b = c as u8;
    !(b.is_ascii_alphanumeric() || b == b'<' || b == b'>')
}
/// Whether `c` lies in set `id` (`rx_tables`).
fn in_set(id: u32, c: u32) -> bool {
    let (at, n) = t::SETS[id as usize];
    let (mut lo, mut hi) = (at as usize, (at + n) as usize);
    while lo < hi {
        let m = (lo + hi) / 2;
        if t::RANGES[m].1 < c { lo = m + 1 } else { hi = m }
    }
    lo < (at + n) as usize && t::RANGES[lo].0 <= c
}
/// Rust's `char::is_whitespace` (White_Space), `is_alphabetic` and `is_alphanumeric`, at regex-syntax's Unicode.
fn is_ws(c: u32) -> bool {
    in_set(t::SET_SPACE, c)
}
fn is_capture_char(c: u32, first: bool) -> bool {
    if c == u32::from(b'_') || in_set(t::SET_ALPHABETIC, c) {
        return true;
    }
    !first && (c == u32::from(b'.') || c == u32::from(b'[') || c == u32::from(b']') || in_set(t::SET_NUMBER, c))
}

/// A primitive (regex-syntax's `Primitive`): a literal (`x`: written `\xHH`, regex-syntax's `Literal::byte`), an
/// assertion, a dot, or a class, its ranges the list stack's top.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Prim {
    Lit(u32, bool),
    Look(u32),
    Dot,
    Class,
}

/// The scratch's rooms: the levels' frames, the class frames, the Utf8Compiler's nodes and suffix cache, the
/// normalized name, the capture names (each its span and its group: a name takes 5 bytes of the pattern at least, so
/// 3 words each fit in `plen + 4`), then the class lists' stack.
#[derive(Clone, Copy)]
struct Rooms {
    levels: usize,
    classes: usize,
    nodes: usize,
    cache: usize,
    name: usize,
    names: usize,
    lists: usize,
}

pub const CLASS_WORDS: usize = 6;

impl Rooms {
    fn of(plen: usize) -> Rooms {
        let levels = 0;
        let classes = levels + (NEST as usize + 2) * LEVEL_WORDS;
        let nodes = classes + (NEST as usize + 2) * CLASS_WORDS;
        let cache = nodes + 5 * NODE;
        let name = cache + 2 * CACHE;
        // (A name's characters, then its normalized bytes, a property's and a value's.)
        let names = name + 2 * plen + 8;
        let lists = names + plen + 4;
        Rooms { levels, classes, nodes, cache, name, names, lists }
    }
}

/// The scratch words a compile of a pattern of `plen` bytes takes at least (its classes take more as they need).
pub fn scratch_floor(plen: usize) -> usize {
    Rooms::of(plen).lists + 4096
}

struct C<'a> {
    p: &'a [u8],
    i: usize,
    out: &'a mut [u32],
    sc: &'a mut [u32],
    r: Rooms,
    n: u32,
    groups: u32,
    names: u32,
    flags: u32,
    xws: bool,
    depth: u32,
    lv: Level,
    // The class lists' stack: its top list's first word, and the first free word.
    ltop: usize,
    lend: usize,
    // The classes compiled to UTF-8 so far: the suffix cache's version (0: its entries not written yet).
    version: u32,
}

/// How a pattern is compiled (`compile`'s `how`, bits): its match the whole text (`match`'s meaning: regex's
/// `^(?:p)$`), and its case folded (`irx`: regex-syntax's `case_insensitive`, as `(?i)` before it).
pub const C_WHOLE: u32 = 1;
pub const C_FOLD: u32 = 2;

/// Compiles pattern `p` (UTF-8) into `out`, a program (`rx`'s words), as `how` says (`C_*`), with scratch `sc`
/// (`scratch_floor` words or more): its words, or why none. Past its states, its named groups: their count, then each
/// one's group, in the pattern's order (`P_NAMES_AT`).
pub fn compile(p: &[u8], how: u32, out: &mut [u32], sc: &mut [u32]) -> R<usize> {
    if core::str::from_utf8(p).is_err() {
        return Err(Fail::Refused);
    }
    let r = Rooms::of(p.len());
    if sc.len() < r.lists + 8 || out.len() < P_WORDS {
        return Err(Fail::Short);
    }
    let flags = if how & C_FOLD != 0 { F_UNI | F_I } else { F_UNI };
    let mut c = C { p, i: 0, out, sc, r, n: 0, groups: 0, names: 0, flags, xws: false, depth: 0, lv: Level::new(), ltop: NONE as usize, lend: r.lists, version: 0 };
    c.run(how & C_WHOLE != 0)
}

impl C<'_> {
    // ---- the pattern's characters (regex-syntax's `ParserI`) ----

    fn eof(&self) -> bool {
        self.i >= self.p.len()
    }
    fn char_at(&self, i: usize) -> (u32, usize) {
        let b = u32::from(self.p[i]);
        let n = if b < 0x80 { 1 } else if b < 0xE0 { 2 } else if b < 0xF0 { 3 } else { 4 };
        let mut c = if n == 1 { b } else { b & (0x7F >> n) };
        for k in 1..n {
            c = c << 6 | (u32::from(self.p[i + k]) & 0x3F);
        }
        (c, n)
    }
    fn ch(&self) -> u32 {
        self.char_at(self.i).0
    }
    fn bump(&mut self) -> bool {
        if self.eof() {
            return false;
        }
        self.i += self.char_at(self.i).1;
        !self.eof()
    }
    fn bump_if(&mut self, s: &[u8]) -> bool {
        if self.p[self.i..].starts_with(s) {
            self.i += s.len();
            true
        } else {
            false
        }
    }
    fn bump_space(&mut self) {
        if !self.xws {
            return;
        }
        while !self.eof() {
            let c = self.ch();
            if is_ws(c) {
                self.bump();
            } else if c == u32::from(b'#') {
                self.bump();
                while !self.eof() {
                    let c = self.ch();
                    self.bump();
                    if c == u32::from(b'\n') {
                        break;
                    }
                }
            } else {
                break;
            }
        }
    }
    fn bump_and_bump_space(&mut self) -> bool {
        if !self.bump() {
            return false;
        }
        self.bump_space();
        !self.eof()
    }
    fn peek(&self) -> u32 {
        if self.eof() {
            return NONE;
        }
        let at = self.i + self.char_at(self.i).1;
        if at >= self.p.len() { NONE } else { self.char_at(at).0 }
    }
    /// regex-syntax's `peek_space`, as it is.
    fn peek_space(&self) -> u32 {
        if !self.xws {
            return self.peek();
        }
        if self.eof() {
            return NONE;
        }
        let mut start = self.i + self.char_at(self.i).1;
        let mut k = start;
        let mut in_comment = false;
        while k < self.p.len() {
            let (c, n) = self.char_at(k);
            if is_ws(c) {
            } else if !in_comment && c == u32::from(b'#') {
                in_comment = true;
            } else if in_comment && c == u32::from(b'\n') {
                in_comment = false;
            } else {
                start = k;
                break;
            }
            k += n;
        }
        if start >= self.p.len() { NONE } else { self.char_at(start).0 }
    }

    // ---- the program's states ----

    fn room(&self, words: usize) -> R<()> {
        if words > LIMIT_WORDS {
            Err(Fail::Refused)
        } else if words > self.out.len() {
            Err(Fail::Short)
        } else {
            Ok(())
        }
    }
    /// The word of field `k` of state `sid`.
    fn fw(sid: u32, k: u32) -> u32 {
        P_WORDS as u32 + 4 * sid + k
    }
    fn emit(&mut self, w: [u32; 4]) -> R<u32> {
        let at = P_WORDS + 4 * self.n as usize;
        self.room(at + 4)?;
        self.out[at..at + 4].copy_from_slice(&w);
        self.n += 1;
        Ok(self.n - 1)
    }
    /// Sets each hole of the list at `head` to state `to`.
    fn patch(&mut self, head: u32, to: u32) {
        let mut h = head;
        while h != NONE {
            let next = self.out[h as usize];
            self.out[h as usize] = to;
            h = if next == NONE { NONE } else { next & !HOLE };
        }
    }
    /// Two hole lists as one (heads and tails).
    fn join(&mut self, a: (u32, u32), b: (u32, u32)) -> (u32, u32) {
        if a.0 == NONE {
            return b;
        }
        if b.0 == NONE {
            return a;
        }
        self.out[a.1 as usize] = HOLE | b.0;
        (a.0, b.1)
    }
    fn empty(&mut self) -> R<Frag> {
        let s = self.emit([S_EMPTY, NONE, 0, 0])?;
        let f = Self::fw(s, 1);
        Ok(Frag { lo: s, start: s, head: f, tail: f, min: 0, max: 0, h: 0 })
    }
    fn look(&mut self, l: u32) -> R<Frag> {
        let s = self.emit([S_LOOK, l, NONE, 0])?;
        let f = Self::fw(s, 2);
        Ok(Frag { lo: s, start: s, head: f, tail: f, min: 0, max: 0, h: 0 })
    }
    /// A split: `greedy`, state `to` first and the hole second; else the hole first.
    fn split(&mut self, to: u32, greedy: bool) -> R<(u32, u32)> {
        if greedy {
            let s = self.emit([S_SPLIT, to, NONE, 0])?;
            Ok((s, Self::fw(s, 2)))
        } else {
            let s = self.emit([S_SPLIT, NONE, to, 0])?;
            Ok((s, Self::fw(s, 1)))
        }
    }
    /// A character's UTF-8 as a chain of byte states (`c_literal`).
    fn literal(&mut self, c: u32) -> R<Frag> {
        let mut u = [0u8; 4];
        let bytes = char::from_u32(c).ok_or(Fail::Refused)?.encode_utf8(&mut u).as_bytes();
        let lo = self.n;
        let mut prev = NONE;
        for &b in bytes {
            let s = self.emit([S_RANGE, u32::from(b), u32::from(b), NONE])?;
            if prev != NONE {
                self.out[Self::fw(prev, 3) as usize] = s;
            }
            prev = s;
        }
        let f = Self::fw(prev, 3);
        let len = bytes.len() as u32;
        Ok(Frag { lo, start: lo, head: f, tail: f, min: len, max: len, h: 0 })
    }
    /// A sparse state of `count` transitions at scratch word `at`, its list in the slots after it.
    fn sparse(&mut self, at: usize, count: usize) -> R<u32> {
        let slots = 1 + (3 * count).div_ceil(4);
        let first = P_WORDS + 4 * self.n as usize;
        self.room(first + 4 * slots)?;
        let s = self.n;
        self.out[first..first + 4].copy_from_slice(&[S_SPARSE, count as u32, first as u32 + 4, 0]);
        self.out[first + 4..first + 4 + 3 * count].copy_from_slice(&self.sc[at..at + 3 * count]);
        // (The last slot's words past the list: written, so a program is its bytes.)
        self.out[first + 4 + 3 * count..first + 4 * slots].fill(0);
        self.n += slots as u32;
        Ok(s)
    }
    /// A copy of fragment `e`'s states (to the program's end), its links relocated (regex-automata compiles an item
    /// again; its states are the same, so they are copied).
    fn copy(&mut self, e: &Frag, len: u32) -> R<Frag> {
        let d = self.n - e.lo;
        let to = P_WORDS + 4 * self.n as usize;
        self.room(to + 4 * len as usize)?;
        let from = Self::fw(e.lo, 0) as usize;
        self.out.copy_within(from..from + 4 * len as usize, to);
        let reloc = |v: u32| if v == NONE { NONE } else if v & HOLE != 0 { HOLE | ((v & !HOLE) + 4 * d) } else { v + d };
        let (mut s, end) = (self.n, self.n + len);
        while s < end {
            let w = Self::fw(s, 0) as usize;
            match self.out[w] {
                S_RANGE => self.out[w + 3] = reloc(self.out[w + 3]),
                S_SPARSE => {
                    let count = self.out[w + 1] as usize;
                    self.out[w + 2] += 4 * d;
                    let at = self.out[w + 2] as usize;
                    for k in 0..count {
                        self.out[at + 3 * k + 2] += d;
                    }
                    s += (3 * count).div_ceil(4) as u32;
                }
                S_SPLIT => {
                    self.out[w + 1] = reloc(self.out[w + 1]);
                    self.out[w + 2] = reloc(self.out[w + 2]);
                }
                S_EMPTY => self.out[w + 1] = reloc(self.out[w + 1]),
                S_CAPTURE | S_LOOK => self.out[w + 2] = reloc(self.out[w + 2]),
                _ => {}
            }
            s += 1;
        }
        self.n = end;
        let rel = |v: u32| if v == NONE { NONE } else { v + 4 * d };
        Ok(Frag { lo: e.lo + d, start: e.start + d, head: rel(e.head), tail: rel(e.tail), ..*e })
    }

    // ---- repetitions (`Hir::repetition`, `c_repetition`) ----

    /// Item `e` (the program's last states) repeated `rmin` to `rmax` (`NONE`: no most) times.
    fn repeat(&mut self, e: Frag, rmin: u32, rmax: u32, greedy: bool) -> R<Frag> {
        let (mut rmin, mut rmax) = (rmin, rmax);
        let h = e.h + 1;
        if e.max == 0 {
            rmin = rmin.min(1);
            rmax = if rmax == NONE { 1 } else { rmax.min(1) };
        }
        if rmin == 0 && rmax == 0 {
            let x = self.empty()?;
            return Ok(Frag { lo: e.lo, h, ..x });
        }
        if rmin == 1 && rmax == 1 {
            return Ok(Frag { h, ..e });
        }
        let min = mul_len(e.min, rmin);
        let max = if rmax == NONE { NONE } else { mul_len(e.max, rmax) };
        let len = self.n - e.lo;
        // Every instance of the item first (its copies made while it is whole), then the splits that join them.
        let count: u64 = if rmax == NONE { u64::from(rmin.max(1)) } else { u64::from(rmax) };
        if P_WORDS as u64 + 4 * count * u64::from(len) > LIMIT_WORDS as u64 {
            return Err(Fail::Refused);
        }
        for _ in 1..count {
            self.copy(&e, len)?;
        }
        let inst = |k: u32| {
            let off = k * len;
            let rel = |v: u32| if v == NONE { NONE } else { v + 4 * off };
            (e.start + off, rel(e.head), rel(e.tail))
        };
        let mk = |lo: u32, start: u32, holes: (u32, u32)| Frag { lo, start, head: holes.0, tail: holes.1, min, max, h };
        if rmin == 0 && rmax == 1 {
            let (s, hole) = self.split(e.start, greedy)?;
            let holes = self.join((e.head, e.tail), (hole, hole));
            return Ok(mk(e.lo, s, holes));
        }
        if rmax == NONE {
            if rmin == 0 {
                if e.min != NONE && e.min > 0 {
                    let (u, hole) = self.split(e.start, greedy)?;
                    self.patch(e.head, u);
                    return Ok(mk(e.lo, u, (hole, hole)));
                }
                // `x*` as `(x+)?` where `x` can match the empty text (leftmost-first's order).
                let (plus, ph) = self.split(e.start, greedy)?;
                self.patch(e.head, plus);
                let (q, qh) = self.split(e.start, greedy)?;
                let holes = self.join((ph, ph), (qh, qh));
                return Ok(mk(e.lo, q, holes));
            }
            for k in 0..rmin - 1 {
                let (_, head, _) = inst(k);
                self.patch(head, inst(k + 1).0);
            }
            let (last, head, _) = inst(rmin - 1);
            let (u, hole) = self.split(last, greedy)?;
            self.patch(head, u);
            return Ok(mk(e.lo, e.start, (hole, hole)));
        }
        if rmin == rmax {
            for k in 0..rmin - 1 {
                let (_, head, _) = inst(k);
                self.patch(head, inst(k + 1).0);
            }
            let (_, head, tail) = inst(rmin - 1);
            return Ok(mk(e.lo, e.start, (head, tail)));
        }
        // Bounded: `rmin` in a row, then each of the rest optional, its skip to the end.
        let (start, mut prev) = if rmin == 0 {
            let x = self.empty()?;
            (x.start, (x.head, x.tail))
        } else {
            for k in 0..rmin - 1 {
                let (_, head, _) = inst(k);
                self.patch(head, inst(k + 1).0);
            }
            let (_, head, tail) = inst(rmin - 1);
            (e.start, (head, tail))
        };
        let mut skips = (NONE, NONE);
        for k in rmin..rmax {
            let (s, head, tail) = inst(k);
            let (u, hole) = self.split(s, greedy)?;
            self.patch(prev.0, u);
            skips = self.join(skips, (hole, hole));
            prev = (head, tail);
        }
        let holes = self.join(skips, prev);
        Ok(mk(e.lo, start, holes))
    }

    // ---- a level's items ----

    /// The last item into the concatenation.
    fn settle(&mut self) {
        if self.lv.last == LAST_FRAG {
            let l = self.lv.l;
            self.lv.hmax = self.lv.hmax.max(l.h);
            if self.lv.has != 0 {
                let c = self.lv.cat;
                self.patch(c.head, l.start);
                self.lv.cat = Frag { lo: c.lo, start: c.start, head: l.head, tail: l.tail, min: add_len(c.min, l.min), max: add_len(c.max, l.max), h: 0 };
            } else {
                self.lv.cat = l;
                self.lv.has = 1;
            }
        }
        self.lv.last = LAST_NONE;
    }
    fn item(&mut self, f: Frag) {
        self.settle();
        self.lv.last = LAST_FRAG;
        self.lv.l = f;
        self.lv.items += 1;
    }
    fn flags_item(&mut self) {
        self.settle();
        self.lv.last = LAST_FLAGS;
        self.lv.items += 1;
    }
    /// The concatenation, ended (an empty one an empty state), its height its AST's.
    fn cat_frag(&mut self) -> R<Frag> {
        self.settle();
        let h = if self.lv.items >= 2 { 1 + self.lv.hmax } else { self.lv.hmax };
        let mut f = if self.lv.has != 0 { self.lv.cat } else { self.empty()? };
        f.h = h;
        self.lv.has = 0;
        self.lv.items = 0;
        self.lv.hmax = 0;
        Ok(f)
    }
    /// A `|`: the branch ended, a split to it and to the next.
    fn alternate(&mut self) -> R<()> {
        let f = self.cat_frag()?;
        let (s, hole) = self.split(f.start, true)?;
        if self.lv.alts == 0 {
            self.lv.alt = Frag { lo: f.lo, start: s, head: f.head, tail: f.tail, min: f.min, max: f.max, h: f.h };
        } else {
            self.patch(self.lv.pending, s);
            let a = self.lv.alt;
            let holes = self.join((a.head, a.tail), (f.head, f.tail));
            self.lv.alt = Frag { head: holes.0, tail: holes.1, min: union_min(a.min, f.min), max: union_max(a.max, f.max), h: a.h.max(f.h), ..a };
        }
        self.lv.pending = hole;
        self.lv.alts += 1;
        Ok(())
    }
    /// The level's alternation, ended.
    fn alt_frag(&mut self) -> R<Frag> {
        let f = self.cat_frag()?;
        if self.lv.alts == 0 {
            return Ok(f);
        }
        self.patch(self.lv.pending, f.start);
        let a = self.lv.alt;
        let holes = self.join((a.head, a.tail), (f.head, f.tail));
        Ok(Frag { lo: a.lo, start: a.start, head: holes.0, tail: holes.1, min: union_min(a.min, f.min), max: union_max(a.max, f.max), h: 1 + a.h.max(f.h) })
    }

    // ---- the parse (`ParserI::parse_with_comments`) ----

    fn run(&mut self, whole: bool) -> R<usize> {
        // Group 0, the whole match.
        let cap0 = self.emit([S_CAPTURE, 0, NONE, 0])?;
        loop {
            self.bump_space();
            if self.eof() {
                break;
            }
            match self.ch() {
                0x28 => self.open_group()?,
                0x29 => self.close_group()?,
                0x7C => {
                    self.alternate()?;
                    self.bump();
                }
                0x5B => {
                    let h = self.parse_set_class()?;
                    let mut f = self.class_frag()?;
                    f.h = h;
                    self.item(f);
                }
                0x3F | 0x2A | 0x2B => self.uncounted()?,
                0x7B => self.counted()?,
                _ => {
                    let p = self.primitive()?;
                    let f = self.prim_frag(p)?;
                    self.item(f);
                }
            }
        }
        if self.depth > 0 {
            return Err(Fail::Refused);
        }
        let root = self.alt_frag()?;
        if root.h > NEST {
            return Err(Fail::Refused);
        }
        let e = self.emit([S_CAPTURE, 1, NONE, 0])?;
        if whole {
            // `^(?:p)$`: the text's start before it, its end after.
            let s = self.emit([S_LOOK, L_START, root.start, 0])?;
            let t = self.emit([S_LOOK, L_END, e, 0])?;
            self.patch(Self::fw(cap0, 2), s);
            self.patch(root.head, t);
        } else {
            self.patch(Self::fw(cap0, 2), root.start);
            self.patch(root.head, e);
        }
        let m = self.emit([S_MATCH, 0, 0, 0])?;
        self.out[Self::fw(e, 2) as usize] = m;
        // The closure's stack: one entry, and one for each split and capture.
        let (mut stack, mut s) = (1u32, 0u32);
        while s < self.n {
            let w = Self::fw(s, 0) as usize;
            match self.out[w] {
                S_SPLIT | S_CAPTURE => stack += 1,
                S_SPARSE => s += (3 * self.out[w + 1] as usize).div_ceil(4) as u32,
                _ => {}
            }
            s += 1;
        }
        let head = &mut self.out[..P_WORDS];
        head.fill(0);
        head[P_STATES] = self.n;
        head[P_SLOTS] = 2 * (self.groups + 1);
        head[P_START] = cap0;
        head[P_STACK] = stack;
        head[P_STATES_AT] = P_WORDS as u32;
        head[P_EMPTY] = u32::from(root.min == 0);
        // The named groups: their count, then each one's group.
        let at = P_WORDS + 4 * self.n as usize;
        self.room(at + 1 + self.names as usize)?;
        self.out[P_NAMES_AT] = at as u32;
        self.out[at] = self.names;
        for k in 0..self.names as usize {
            self.out[at + 1 + k] = self.sc[self.r.names + 3 * k + 2];
        }
        Ok(at + 1 + self.names as usize)
    }

    fn uncounted(&mut self) -> R<()> {
        let (rmin, rmax) = match self.ch() {
            0x3F => (0, 1),
            0x2A => (0, NONE),
            _ => (1, NONE),
        };
        if self.lv.last != LAST_FRAG {
            return Err(Fail::Refused);
        }
        let mut greedy = true;
        if self.bump() && self.ch() == u32::from(b'?') {
            greedy = false;
            self.bump();
        }
        let greedy = if self.flags & F_SWAP != 0 { !greedy } else { greedy };
        let f = self.repeat(self.lv.l, rmin, rmax, greedy)?;
        self.lv.l = f;
        Ok(())
    }

    /// regex-syntax's `parse_decimal`: `NONE` for no digits (or past 32 bits: refused).
    fn decimal(&mut self) -> R<u32> {
        while !self.eof() && is_ws(self.ch()) {
            self.bump();
        }
        let mut v: u64 = 0;
        let mut any = false;
        let mut big = false;
        while !self.eof() && self.ch() >= u32::from(b'0') && self.ch() <= u32::from(b'9') {
            // (Held at 2^32, so a long count stays in 64 bits: past 32 is refused all the same.)
            v = (v * 10 + u64::from(self.ch() - u32::from(b'0'))).min(1 << 32);
            big |= v > u64::from(u32::MAX);
            any = true;
            self.bump_and_bump_space();
        }
        while !self.eof() && is_ws(self.ch()) {
            self.bump_and_bump_space();
        }
        if big {
            return Err(Fail::Refused);
        }
        Ok(if any { v as u32 } else { NONE })
    }

    fn counted(&mut self) -> R<()> {
        if self.lv.last != LAST_FRAG {
            return Err(Fail::Refused);
        }
        if !self.bump_and_bump_space() {
            return Err(Fail::Refused);
        }
        let lo = self.decimal()?;
        if self.eof() {
            return Err(Fail::Refused);
        }
        let (rmin, rmax) = if self.ch() == u32::from(b',') {
            if !self.bump_and_bump_space() {
                return Err(Fail::Refused);
            }
            if self.ch() != u32::from(b'}') {
                let hi = self.decimal()?;
                if lo == NONE || hi == NONE {
                    return Err(Fail::Refused);
                }
                (lo, hi)
            } else {
                if lo == NONE {
                    return Err(Fail::Refused);
                }
                (lo, NONE)
            }
        } else {
            if lo == NONE {
                return Err(Fail::Refused);
            }
            (lo, lo)
        };
        if self.eof() || self.ch() != u32::from(b'}') {
            return Err(Fail::Refused);
        }
        let mut greedy = true;
        if self.bump_and_bump_space() && self.ch() == u32::from(b'?') {
            greedy = false;
            self.bump();
        }
        if rmax != NONE && rmin > rmax {
            return Err(Fail::Refused);
        }
        let greedy = if self.flags & F_SWAP != 0 { !greedy } else { greedy };
        let f = self.repeat(self.lv.l, rmin, rmax, greedy)?;
        self.lv.l = f;
        Ok(())
    }

    /// The flags of `(?flags` to its `:` or `)`: (set, cleared) masks and `x`'s state (`NONE`: not written).
    fn parse_flags(&mut self) -> R<(u32, u32, u32)> {
        let (mut on, mut off, mut x, mut seen) = (0u32, 0u32, NONE, 0u32);
        let (mut enable, mut neg, mut last_neg) = (true, false, false);
        loop {
            let c = self.ch();
            if c == u32::from(b':') || c == u32::from(b')') {
                break;
            }
            if c == u32::from(b'-') {
                if neg {
                    return Err(Fail::Refused);
                }
                neg = true;
                enable = false;
                last_neg = true;
            } else {
                last_neg = false;
                let (bit, k) = match c {
                    0x69 => (F_I, 0),
                    0x6D => (F_M, 1),
                    0x73 => (F_S, 2),
                    0x55 => (F_SWAP, 3),
                    0x75 => (F_UNI, 4),
                    0x52 => (F_CRLF, 5),
                    0x78 => (0, 6),
                    _ => return Err(Fail::Refused),
                };
                if seen & (1 << k) != 0 {
                    return Err(Fail::Refused);
                }
                seen |= 1 << k;
                if k == 6 {
                    x = u32::from(enable);
                } else if enable {
                    on |= bit;
                } else {
                    off |= bit;
                }
            }
            if !self.bump() {
                return Err(Fail::Refused);
            }
        }
        if last_neg {
            return Err(Fail::Refused);
        }
        if seen == 0 && !neg && self.ch() == u32::from(b')') {
            // `(?)`: no flags, a repetition missing its item.
            return Err(Fail::Refused);
        }
        Ok((on, off, x))
    }

    /// A `(`: a group opened, or flags set.
    fn open_group(&mut self) -> R<()> {
        self.bump();
        self.bump_space();
        if self.bump_if(b"?=") || self.bump_if(b"?!") || self.bump_if(b"?<=") || self.bump_if(b"?<!") {
            return Err(Fail::Refused);
        }
        let mut cap = NONE;
        let (mut on, mut off, mut x) = (0, 0, NONE);
        if self.bump_if(b"?P<") || self.bump_if(b"?<") {
            self.groups += 1;
            cap = self.groups;
            self.capture_name()?;
        } else if self.bump_if(b"?") {
            if self.eof() {
                return Err(Fail::Refused);
            }
            (on, off, x) = self.parse_flags()?;
            let end = self.ch();
            self.bump();
            if end == u32::from(b')') {
                self.flags = (self.flags | on) & !off;
                if x != NONE {
                    self.xws = x != 0;
                }
                self.flags_item();
                return Ok(());
            }
        } else {
            self.groups += 1;
            cap = self.groups;
        }
        self.depth += 1;
        if self.depth > NEST {
            return Err(Fail::Refused);
        }
        let at = self.r.levels + self.depth as usize * LEVEL_WORDS;
        self.lv.save(&mut self.sc[at..at + LEVEL_WORDS]);
        let mut lv = Level::new();
        lv.cap = cap;
        lv.flags = self.flags;
        lv.xws = u32::from(self.xws);
        self.flags = (self.flags | on) & !off;
        if x != NONE {
            self.xws = x != 0;
        }
        if cap != NONE {
            lv.cap_sid = self.emit([S_CAPTURE, 2 * cap, NONE, 0])?;
        }
        self.lv = lv;
        Ok(())
    }

    /// A capture's name to its `>`, checked (regex-syntax's `parse_capture_name`), and none like it before.
    fn capture_name(&mut self) -> R<()> {
        if self.eof() {
            return Err(Fail::Refused);
        }
        let start = self.i;
        loop {
            if self.ch() == u32::from(b'>') {
                break;
            }
            if !is_capture_char(self.ch(), self.i == start) {
                return Err(Fail::Refused);
            }
            if !self.bump() {
                break;
            }
        }
        let end = self.i;
        if self.eof() {
            return Err(Fail::Refused);
        }
        self.bump();
        if end == start {
            return Err(Fail::Refused);
        }
        let name = &self.p[start..end];
        for k in 0..self.names as usize {
            let (a, b) = (self.sc[self.r.names + 3 * k] as usize, self.sc[self.r.names + 3 * k + 1] as usize);
            if &self.p[a..b] == name {
                return Err(Fail::Refused);
            }
        }
        let at = self.r.names + 3 * self.names as usize;
        self.sc[at] = start as u32;
        self.sc[at + 1] = end as u32;
        self.sc[at + 2] = self.groups;
        self.names += 1;
        Ok(())
    }

    /// A `)`: the group ended, an item of the level around it.
    fn close_group(&mut self) -> R<()> {
        if self.depth == 0 {
            return Err(Fail::Refused);
        }
        let inner = self.alt_frag()?;
        let lv = self.lv;
        let g = if lv.cap != NONE {
            self.patch(Self::fw(lv.cap_sid, 2), inner.start);
            let e = self.emit([S_CAPTURE, 2 * lv.cap + 1, NONE, 0])?;
            self.patch(inner.head, e);
            let f = Self::fw(e, 2);
            Frag { lo: lv.cap_sid, start: lv.cap_sid, head: f, tail: f, min: inner.min, max: inner.max, h: inner.h + 1 }
        } else {
            Frag { h: inner.h + 1, ..inner }
        };
        let at = self.r.levels + self.depth as usize * LEVEL_WORDS;
        self.lv = Level::load(&self.sc[at..at + LEVEL_WORDS]);
        self.depth -= 1;
        self.flags = lv.flags;
        self.xws = lv.xws != 0;
        self.bump();
        self.item(g);
        Ok(())
    }

    // ---- primitives (`parse_primitive`, `parse_escape`) ----

    fn primitive(&mut self) -> R<Prim> {
        match self.ch() {
            0x5C => self.escape(),
            0x2E => {
                self.bump();
                Ok(Prim::Dot)
            }
            0x5E => {
                self.bump();
                Ok(Prim::Look(A_START_LINE))
            }
            0x24 => {
                self.bump();
                Ok(Prim::Look(A_END_LINE))
            }
            c => {
                self.bump();
                Ok(Prim::Lit(c, false))
            }
        }
    }

    fn escape(&mut self) -> R<Prim> {
        if !self.bump() {
            return Err(Fail::Refused);
        }
        let c = self.ch();
        match c {
            0x30..=0x39 => return Err(Fail::Refused),
            0x78 | 0x75 | 0x55 => return self.hex(c),
            0x70 | 0x50 => {
                self.unicode_class()?;
                return Ok(Prim::Class);
            }
            0x64 | 0x73 | 0x77 | 0x44 | 0x53 | 0x57 => {
                self.bump();
                self.perl_class(c)?;
                return Ok(Prim::Class);
            }
            _ => {}
        }
        self.bump();
        if is_meta(c) || is_escapeable(c) {
            return Ok(Prim::Lit(c, false));
        }
        Ok(match c {
            0x61 => Prim::Lit(7, false),
            0x66 => Prim::Lit(0x0C, false),
            0x74 => Prim::Lit(9, false),
            0x6E => Prim::Lit(10, false),
            0x72 => Prim::Lit(13, false),
            0x76 => Prim::Lit(0x0B, false),
            0x41 => Prim::Look(A_START_TEXT),
            0x7A => Prim::Look(A_END_TEXT),
            0x62 => {
                if !self.eof()
                    && self.ch() == u32::from(b'{')
                    && let Some(k) = self.special_word_boundary()?
                {
                    return Ok(Prim::Look(k));
                }
                Prim::Look(A_WORD)
            }
            0x42 => Prim::Look(A_NOT_WORD),
            0x3C => Prim::Look(A_WORD_START),
            0x3E => Prim::Look(A_WORD_END),
            _ => return Err(Fail::Refused),
        })
    }

    /// `\b{start}` and the like (`maybe_parse_special_word_boundary`); `None`: not one, the `{` left to be read.
    fn special_word_boundary(&mut self) -> R<Option<u32>> {
        let valid = |c: u32| c < 0x80 && ((c as u8).is_ascii_alphabetic() || c == u32::from(b'-'));
        let start = self.i;
        if !self.bump_and_bump_space() {
            return Err(Fail::Refused);
        }
        if !valid(self.ch()) {
            self.i = start;
            return Ok(None);
        }
        let mut word = [0u8; 12];
        let mut n = 0;
        while !self.eof() && valid(self.ch()) {
            if n < word.len() {
                word[n] = self.ch() as u8;
            }
            n += 1;
            self.bump_and_bump_space();
        }
        if self.eof() || self.ch() != u32::from(b'}') {
            return Err(Fail::Refused);
        }
        self.bump();
        let w = &word[..n.min(word.len())];
        Ok(Some(match (n, w) {
            (5, b"start") => A_WORD_START,
            (3, b"end") => A_WORD_END,
            (10, b"start-half") => A_WORD_START_HALF,
            (8, b"end-half") => A_WORD_END_HALF,
            _ => return Err(Fail::Refused),
        }))
    }

    /// `\x`, `\u`, `\U`: their fixed digits or braces (`parse_hex`).
    fn hex(&mut self, kind: u32) -> R<Prim> {
        let digits = match kind {
            0x78 => 2,
            0x75 => 4,
            _ => 8,
        };
        if !self.bump_and_bump_space() {
            return Err(Fail::Refused);
        }
        let mut v: u64 = 0;
        if self.ch() == u32::from(b'{') {
            let mut any = false;
            while self.bump_and_bump_space() && self.ch() != u32::from(b'}') {
                if !is_hex(self.ch()) {
                    return Err(Fail::Refused);
                }
                v = (v * 16 + u64::from(hex_val(self.ch()))).min(1 << 40);
                any = true;
            }
            if self.eof() {
                return Err(Fail::Refused);
            }
            self.bump_and_bump_space();
            if !any || v > 0x10_FFFF || char::from_u32(v as u32).is_none() {
                return Err(Fail::Refused);
            }
            return Ok(Prim::Lit(v as u32, false));
        }
        for k in 0..digits {
            if k > 0 && !self.bump_and_bump_space() {
                return Err(Fail::Refused);
            }
            if !is_hex(self.ch()) {
                return Err(Fail::Refused);
            }
            v = v * 16 + u64::from(hex_val(self.ch()));
        }
        self.bump_and_bump_space();
        if v > 0x10_FFFF || char::from_u32(v as u32).is_none() {
            return Err(Fail::Refused);
        }
        Ok(Prim::Lit(v as u32, kind == 0x78))
    }

    // ---- classes: the lists' stack ----

    /// The top list's ranges: its first word and count (a list is its count, the previous list's first word, then
    /// its ranges' pairs).
    fn top(&self) -> (usize, usize) {
        (self.ltop + 2, self.sc[self.ltop] as usize)
    }
    fn lroom(&self, words: usize) -> R<()> {
        if self.lend + words > self.sc.len() { Err(Fail::Short) } else { Ok(()) }
    }
    /// A new list on the stack, of the `n` pairs at scratch word `from` (which may be past the stack's end).
    fn lpush_from(&mut self, from: usize, n: usize) -> R<()> {
        self.lroom(2 + 2 * n)?;
        let at = self.lend;
        self.sc.copy_within(from..from + 2 * n, at + 2);
        self.sc[at] = n as u32;
        self.sc[at + 1] = self.ltop as u32;
        self.ltop = at;
        self.lend = at + 2 + 2 * n;
        Ok(())
    }
    fn lpush_empty(&mut self) -> R<()> {
        self.lpush_from(self.lend, 0)
    }
    /// A table's set as a new list.
    fn lpush_set(&mut self, id: u32) -> R<()> {
        let (at, n) = t::SETS[id as usize];
        self.lroom(2 + 2 * n as usize)?;
        let to = self.lend;
        for k in 0..n as usize {
            let r = t::RANGES[at as usize + k];
            self.sc[to + 2 + 2 * k] = r.0;
            self.sc[to + 3 + 2 * k] = r.1;
        }
        self.sc[to] = n;
        self.sc[to + 1] = self.ltop as u32;
        self.ltop = to;
        self.lend = to + 2 + 2 * n as usize;
        Ok(())
    }
    fn lpush_range(&mut self, a: u32, b: u32) -> R<()> {
        self.lroom(4)?;
        let to = self.lend;
        self.sc[to] = 1;
        self.sc[to + 1] = self.ltop as u32;
        self.sc[to + 2] = a;
        self.sc[to + 3] = b;
        self.ltop = to;
        self.lend = to + 4;
        Ok(())
    }
    fn lpop(&mut self) {
        self.lend = self.ltop;
        self.ltop = self.sc[self.ltop + 1] as usize;
    }
    /// The top two lists replaced by the `n` pairs at `from` (past the stack's end).
    fn lreplace2(&mut self, from: usize, n: usize) {
        self.lpop();
        self.lpop();
        let at = self.lend;
        self.sc.copy_within(from..from + 2 * n, at + 2);
        self.sc[at] = n as u32;
        self.sc[at + 1] = self.ltop as u32;
        self.ltop = at;
        self.lend = at + 2 + 2 * n;
    }
    /// The top list replaced by the `n` pairs at `from`.
    fn lreplace1(&mut self, from: usize, n: usize) {
        self.lpop();
        let at = self.lend;
        self.sc.copy_within(from..from + 2 * n, at + 2);
        self.sc[at] = n as u32;
        self.sc[at + 1] = self.ltop as u32;
        self.ltop = at;
        self.lend = at + 2 + 2 * n;
    }
    /// Pairs out at `to`, each merged with the last where they touch or overlap (in order of their first).
    fn push_merged(&mut self, to: usize, n: &mut usize, a: u32, b: u32) -> R<()> {
        if *n > 0 {
            let last = to + 2 * (*n - 1);
            if a <= self.sc[last + 1] || a == inc(self.sc[last + 1]) {
                self.sc[last + 1] = self.sc[last + 1].max(b);
                return Ok(());
            }
        }
        if to + 2 * *n + 2 > self.sc.len() {
            return Err(Fail::Short);
        }
        self.sc[to + 2 * *n] = a;
        self.sc[to + 2 * *n + 1] = b;
        *n += 1;
        Ok(())
    }
    /// The top two lists' union, as one (`IntervalSet::union`).
    fn lunion(&mut self) -> R<()> {
        let (bt, bn) = self.top();
        let below = self.sc[self.ltop + 1] as usize;
        let (at, an) = (below + 2, self.sc[below] as usize);
        let to = self.lend;
        let (mut i, mut j, mut n) = (0, 0, 0);
        while i < an || j < bn {
            let take_a = j >= bn || (i < an && self.sc[at + 2 * i] <= self.sc[bt + 2 * j]);
            let (a, b) = if take_a { (self.sc[at + 2 * i], self.sc[at + 2 * i + 1]) } else { (self.sc[bt + 2 * j], self.sc[bt + 2 * j + 1]) };
            if take_a { i += 1 } else { j += 1 }
            self.push_merged(to, &mut n, a, b)?;
        }
        self.lreplace2(to, n);
        Ok(())
    }
    /// The top list's complement, in characters (`unicode`) or bytes.
    fn lnegate(&mut self, unicode: bool) -> R<()> {
        let (at, an) = self.top();
        let max = if unicode { 0x10_FFFF } else { 0xFF };
        let to = self.lend;
        let mut n = 0;
        let mut next = 0u32;
        let mut open = true;
        for k in 0..an {
            let (a, b) = (self.sc[at + 2 * k], self.sc[at + 2 * k + 1]);
            if a > next {
                let e = if unicode { dec(a) } else { a - 1 };
                self.push_merged(to, &mut n, next, e)?;
            }
            if b >= max {
                open = false;
                break;
            }
            next = if unicode { inc(b) } else { b + 1 };
        }
        if open && (an == 0 || self.sc[at + 2 * (an - 1) + 1] < max) {
            self.push_merged(to, &mut n, next, max)?;
        }
        self.lreplace1(to, n);
        Ok(())
    }
    /// The top two lists, A below B: A ∩ B, A − B, or their symmetric difference, as one.
    fn lop(&mut self, op: u32) -> R<()> {
        let (bt, bn) = self.top();
        let below = self.sc[self.ltop + 1] as usize;
        let (at, an) = (below + 2, self.sc[below] as usize);
        let to = self.lend;
        let mut n = 0;
        if op == OP_XOR {
            // (A − B) ∪ (B − A): each into its own list, then their union.
            let first = to;
            let mut n1 = 0;
            self.diff_into(at, an, bt, bn, first, &mut n1)?;
            let second = first + 2 * n1 + 2;
            let mut n2 = 0;
            self.diff_into(bt, bn, at, an, second, &mut n2)?;
            let third = second + 2 * n2 + 2;
            let (mut i, mut j) = (0, 0);
            while i < n1 || j < n2 {
                let take_a = j >= n2 || (i < n1 && self.sc[first + 2 * i] <= self.sc[second + 2 * j]);
                let (a, b) = if take_a { (self.sc[first + 2 * i], self.sc[first + 2 * i + 1]) } else { (self.sc[second + 2 * j], self.sc[second + 2 * j + 1]) };
                if take_a { i += 1 } else { j += 1 }
                self.push_merged(third, &mut n, a, b)?;
            }
            self.lreplace2(third, n);
            return Ok(());
        }
        if op == OP_MINUS {
            self.diff_into(at, an, bt, bn, to, &mut n)?;
            self.lreplace2(to, n);
            return Ok(());
        }
        let (mut i, mut j) = (0, 0);
        while i < an && j < bn {
            let (a0, a1, b0, b1) = (self.sc[at + 2 * i], self.sc[at + 2 * i + 1], self.sc[bt + 2 * j], self.sc[bt + 2 * j + 1]);
            let (lo, hi) = (a0.max(b0), a1.min(b1));
            if lo <= hi {
                self.push_merged(to, &mut n, lo, hi)?;
            }
            if a1 < b1 { i += 1 } else { j += 1 }
        }
        self.lreplace2(to, n);
        Ok(())
    }
    /// The pairs of A − B (sorted lists at `at` and `bt`) out at `to`.
    fn diff_into(&mut self, at: usize, an: usize, bt: usize, bn: usize, to: usize, n: &mut usize) -> R<()> {
        let mut j = 0;
        for i in 0..an {
            let (mut a0, a1) = (self.sc[at + 2 * i], self.sc[at + 2 * i + 1]);
            while j < bn && self.sc[bt + 2 * j + 1] < a0 {
                j += 1;
            }
            let mut k = j;
            let mut done = false;
            while k < bn && self.sc[bt + 2 * k] <= a1 {
                let (b0, b1) = (self.sc[bt + 2 * k], self.sc[bt + 2 * k + 1]);
                if b0 > a0 {
                    self.push_merged(to, n, a0, b0 - 1)?;
                }
                if b1 >= a1 {
                    done = true;
                    break;
                }
                a0 = b1 + 1;
                k += 1;
            }
            if !done {
                self.push_merged(to, n, a0, a1)?;
            }
        }
        Ok(())
    }
    /// The top list closed under simple case folding: Unicode's (`ClassUnicode::case_fold_simple`), or ASCII's
    /// letters (`ClassBytes::case_fold_simple`).
    fn lfold(&mut self, unicode: bool) -> R<()> {
        let (at, an) = self.top();
        // Each range's folds, single characters, past the stack's end.
        let adds = self.lend;
        let mut m = 0usize;
        for k in 0..an {
            let (a, b) = (self.sc[at + 2 * k], self.sc[at + 2 * k + 1]);
            if unicode {
                let (mut lo, mut hi) = (0usize, t::FOLD.len());
                while lo < hi {
                    let mid = (lo + hi) / 2;
                    if t::FOLD[mid].0 < a { lo = mid + 1 } else { hi = mid }
                }
                while lo < t::FOLD.len() && t::FOLD[lo].0 <= b {
                    for &f in &t::FOLD[lo].1 {
                        if f != NONE {
                            if adds + 2 * m + 2 > self.sc.len() {
                                return Err(Fail::Short);
                            }
                            self.sc[adds + 2 * m] = f;
                            self.sc[adds + 2 * m + 1] = f;
                            m += 1;
                        }
                    }
                    lo += 1;
                }
            } else {
                for (l0, l1, d) in [(0x61u32, 0x7Au32, 0u32), (0x41, 0x5A, 1)] {
                    let (lo, hi) = (a.max(l0), b.min(l1));
                    if lo <= hi {
                        if adds + 2 * m + 2 > self.sc.len() {
                            return Err(Fail::Short);
                        }
                        let (x, y) = if d == 0 { (lo - 32, hi - 32) } else { (lo + 32, hi + 32) };
                        self.sc[adds + 2 * m] = x;
                        self.sc[adds + 2 * m + 1] = y;
                        m += 1;
                    }
                }
            }
        }
        if m == 0 {
            return Ok(());
        }
        self.sort_pairs(adds, m);
        // The additions, merged, as a list; then the two lists' union.
        let merged = adds + 2 * m;
        let mut n = 0;
        for k in 0..m {
            let (a, b) = (self.sc[adds + 2 * k], self.sc[adds + 2 * k + 1]);
            self.push_merged(merged, &mut n, a, b)?;
        }
        self.lpush_from(merged, n)?;
        self.lunion()
    }
    /// Heapsort of `m` pairs at `at` by their first.
    fn sort_pairs(&mut self, at: usize, m: usize) {
        let key = |sc: &[u32], i: usize| (sc[at + 2 * i], sc[at + 2 * i + 1]);
        let swap = |sc: &mut [u32], i: usize, j: usize| {
            sc.swap(at + 2 * i, at + 2 * j);
            sc.swap(at + 2 * i + 1, at + 2 * j + 1);
        };
        let sift = |sc: &mut [u32], mut root: usize, end: usize| loop {
            let mut child = 2 * root + 1;
            if child >= end {
                break;
            }
            if child + 1 < end && key(sc, child + 1) > key(sc, child) {
                child += 1;
            }
            if key(sc, root) >= key(sc, child) {
                break;
            }
            swap(sc, root, child);
            root = child;
        };
        for k in (0..m / 2).rev() {
            sift(self.sc, k, m);
        }
        for end in (1..m).rev() {
            swap(self.sc, 0, end);
            sift(self.sc, 0, end);
        }
    }
    /// The top list folded (under `i`) and negated (`unicode_fold_and_negate`, `bytes_fold_and_negate`); a byte
    /// class that is not ASCII is refused (UTF-8 mode).
    fn fold_and_negate(&mut self, unicode: bool, negated: bool) -> R<()> {
        if self.flags & F_I != 0 {
            self.lfold(unicode)?;
        }
        if negated {
            self.lnegate(unicode)?;
        }
        if !unicode {
            let (at, an) = self.top();
            if an > 0 && self.sc[at + 2 * (an - 1) + 1] > 0x7F {
                return Err(Fail::Refused);
            }
        }
        Ok(())
    }

    // ---- classes: the named ones ----

    /// `\d`, `\s`, `\w` and their negations (`hir_perl_unicode_class`, `hir_perl_byte_class`).
    fn perl_class(&mut self, c: u32) -> R<()> {
        let neg = c < 0x60;
        let k = c | 0x20;
        if self.flags & F_UNI != 0 {
            self.lpush_set(match k {
                0x64 => t::SET_DIGIT,
                0x73 => t::SET_SPACE,
                _ => t::SET_WORD,
            })?;
            if neg {
                self.lnegate(true)?;
            }
            return Ok(());
        }
        if neg {
            return Err(Fail::Refused);
        }
        match k {
            0x64 => self.lpush_range(0x30, 0x39),
            0x73 => {
                self.lpush_range(9, 0x0D)?;
                self.lpush_range(0x20, 0x20)?;
                self.lunion()
            }
            _ => {
                self.lpush_range(0x30, 0x39)?;
                for (a, b) in [(0x41, 0x5A), (0x5F, 0x5F), (0x61, 0x7A)] {
                    self.lpush_range(a, b)?;
                    self.lunion()?;
                }
                Ok(())
            }
        }
    }

    /// `\p…` and `\P…` (`parse_unicode_class`, then `hir_unicode_class`): the name read into the name room, looked
    /// up, folded and negated.
    fn unicode_class(&mut self) -> R<()> {
        let mut negated = self.ch() == u32::from(b'P');
        if !self.bump_and_bump_space() {
            return Err(Fail::Refused);
        }
        // The name's characters (as written, `x`'s white space skipped), and where `!=`, `:` or `=` splits it.
        let room = self.r.name;
        let mut n = 0usize;
        if self.ch() == u32::from(b'{') {
            while self.bump_and_bump_space() && self.ch() != u32::from(b'}') {
                self.sc[room + n] = self.ch();
                n += 1;
            }
            if self.eof() {
                return Err(Fail::Refused);
            }
            self.bump();
        } else {
            if self.ch() == u32::from(b'\\') {
                return Err(Fail::Refused);
            }
            self.sc[room] = self.ch();
            n = 1;
            self.bump_and_bump_space();
            if self.flags & F_UNI == 0 {
                return Err(Fail::Refused);
            }
            self.binary_query(room, room + n)?;
            return self.fold_and_negate(true, negated);
        }
        if self.flags & F_UNI == 0 {
            return Err(Fail::Refused);
        }
        let find = |sc: &[u32], a: u32, b: u32| (0..n).find(|&k| sc[room + k] == a && (b == NONE || (k + 1 < n && sc[room + k + 1] == b)));
        let (split, skip) = if let Some(k) = find(self.sc, u32::from(b'!'), u32::from(b'=')) {
            negated = !negated;
            (k, 2)
        } else if let Some(k) = find(self.sc, u32::from(b':'), NONE) {
            (k, 1)
        } else if let Some(k) = find(self.sc, u32::from(b'='), NONE) {
            (k, 1)
        } else {
            (NONE as usize, 0)
        };
        if split == NONE as usize {
            self.binary_query(room, room + n)?;
        } else {
            self.value_query(room, room + split, room + split + skip, room + n)?;
        }
        self.fold_and_negate(true, negated)
    }

    /// The name's characters `a..b` (in the name room) normalized (`symbolic_name_normalize`), as bytes, one a word,
    /// past them: their first word and count.
    fn normalize(&mut self, a: usize, b: usize, to: usize) -> (usize, usize) {
        // Its UTF-8, a byte a word, first.
        let mut len = 0usize;
        for k in a..b {
            let mut u = [0u8; 4];
            let s = char::from_u32(self.sc[k]).unwrap_or('\u{FFFD}').encode_utf8(&mut u);
            for &x in s.as_bytes() {
                self.sc[to + len] = u32::from(x);
                len += 1;
            }
        }
        let mut start = 0;
        let mut is = false;
        if len >= 2 {
            let (x, y) = (self.sc[to] | 0x20, self.sc[to + 1] | 0x20);
            is = x == u32::from(b'i') && y == u32::from(b's') && self.sc[to] < 0x80 && self.sc[to + 1] < 0x80 && (self.sc[to] == u32::from(b'i') || self.sc[to] == u32::from(b'I')) && (self.sc[to + 1] == u32::from(b's') || self.sc[to + 1] == u32::from(b'S'));
            if is {
                start = 2;
            }
        }
        let mut w = 0;
        for k in start..len {
            let x = self.sc[to + k];
            if x == u32::from(b' ') || x == u32::from(b'_') || x == u32::from(b'-') {
                continue;
            }
            if (u32::from(b'A')..=u32::from(b'Z')).contains(&x) {
                self.sc[to + w] = x + 32;
                w += 1;
            } else if x <= 0x7F {
                self.sc[to + w] = x;
                w += 1;
            }
        }
        if is && w == 1 && self.sc[to] == u32::from(b'c') {
            self.sc[to] = u32::from(b'i');
            self.sc[to + 1] = u32::from(b's');
            self.sc[to + 2] = u32::from(b'c');
            w = 3;
        }
        (to, w)
    }
    /// Whether the normalized name at `at` (`n` bytes) is `NAMES[off..off + len]`, and how it orders against it.
    fn cmp_name(&self, at: usize, n: usize, off: u32, len: u32) -> core::cmp::Ordering {
        let name = &t::NAMES[off as usize..(off + len) as usize];
        for (k, &b) in name.iter().enumerate().take(n) {
            let (x, y) = (self.sc[at + k], u32::from(b));
            if x != y {
                return x.cmp(&y);
            }
        }
        n.cmp(&name.len())
    }
    /// A property's id by its normalized alias.
    fn prop_of(&self, at: usize, n: usize) -> u32 {
        let (mut lo, mut hi) = (0usize, t::PROPS.len());
        while lo < hi {
            let m = (lo + hi) / 2;
            let (o, l, _) = t::PROPS[m];
            match self.cmp_name(at, n, o, l) {
                core::cmp::Ordering::Greater => lo = m + 1,
                core::cmp::Ordering::Less => hi = m,
                core::cmp::Ordering::Equal => return t::PROPS[m].2,
            }
        }
        NONE
    }
    /// A value's id (a set, or an age's place) by its property and normalized alias; `NONE` for none, and a second
    /// `NONE`-or-not for whether the alias was found.
    fn value_of(&self, prop: u32, at: usize, n: usize) -> (bool, u32) {
        let (mut lo, mut hi) = (0usize, t::VALUES.len());
        while lo < hi {
            let m = (lo + hi) / 2;
            let (p, o, l, id) = t::VALUES[m];
            let ord = if p != prop { p.cmp(&prop).reverse() } else { self.cmp_name(at, n, o, l) };
            match ord {
                core::cmp::Ordering::Greater => lo = m + 1,
                core::cmp::Ordering::Less => hi = m,
                core::cmp::Ordering::Equal => return (true, id),
            }
        }
        (false, NONE)
    }
    /// A general category by its normalized value (`canonical_gencat`, then `gencat`): pushed, or `false` when the
    /// value names none; refused when it names one with no set.
    fn gencat(&mut self, at: usize, n: usize) -> R<bool> {
        let is = |s: &[u8], sc: &[u32]| n == s.len() && (0..n).all(|k| sc[at + k] == u32::from(s[k]));
        if is(b"any", self.sc) {
            self.lpush_range(0, 0x10_FFFF)?;
            return Ok(true);
        }
        if is(b"ascii", self.sc) {
            self.lpush_range(0, 0x7F)?;
            return Ok(true);
        }
        if is(b"assigned", self.sc) {
            self.lpush_set(t::SET_UNASSIGNED)?;
            self.lnegate(true)?;
            return Ok(true);
        }
        match self.value_of(t::PROP_GC, at, n) {
            (false, _) => Ok(false),
            (true, NONE) => Err(Fail::Refused),
            (true, id) => {
                self.lpush_set(id)?;
                Ok(true)
            }
        }
    }
    /// `\pL`, `\p{Greek}`, `\p{Alphabetic}` (`ClassQuery::Binary`, `canonical_binary`).
    fn binary_query(&mut self, a: usize, b: usize) -> R<()> {
        let to = self.r.name + (b - a) + 2;
        let (at, n) = self.normalize(a, b, to);
        let is = |s: &[u8], sc: &[u32]| n == s.len() && (0..n).all(|k| sc[at + k] == u32::from(s[k]));
        if !is(b"cf", self.sc) && !is(b"sc", self.sc) && !is(b"lc", self.sc) {
            let prop = self.prop_of(at, n);
            if prop != NONE {
                let set = t::PROP_SET[prop as usize];
                if set == NONE {
                    return Err(Fail::Refused);
                }
                return self.lpush_set(set);
            }
        }
        if self.gencat(at, n)? {
            return Ok(());
        }
        match self.value_of(t::PROP_SC, at, n) {
            (true, id) if id != NONE => self.lpush_set(id),
            _ => Err(Fail::Refused),
        }
    }
    /// `\p{name=value}` (`ClassQuery::ByValue`): the name's characters `a..s`, the value's `v..b`.
    fn value_query(&mut self, a: usize, s: usize, v: usize, b: usize) -> R<()> {
        let to = self.r.name + (b - a) + 2;
        let (pa, pn) = self.normalize(a, s, to);
        let prop = self.prop_of(pa, pn);
        if prop == NONE {
            return Err(Fail::Refused);
        }
        let (va, vn) = self.normalize(v, b, pa + pn.max(1));
        if prop == t::PROP_GC {
            return if self.gencat(va, vn)? { Ok(()) } else { Err(Fail::Refused) };
        }
        let (found, id) = self.value_of(prop, va, vn);
        if !found || id == NONE {
            return Err(Fail::Refused);
        }
        if prop == t::PROP_AGE {
            self.lpush_empty()?;
            for k in 0..=id as usize {
                self.lpush_set(t::AGES[k])?;
                self.lunion()?;
            }
            return Ok(());
        }
        if prop == t::PROP_SC || prop == t::PROP_SCX || prop == t::PROP_GCB || prop == t::PROP_SB || prop == t::PROP_WB {
            return self.lpush_set(id);
        }
        Err(Fail::Refused)
    }

    // ---- classes: brackets (`parse_set_class`) ----

    /// A bracketed class, its list the stack's top: its AST's height.
    fn parse_set_class(&mut self) -> R<u32> {
        let unicode = self.flags & F_UNI != 0;
        // The class frames: [kind (0 open, else an op), negated, the enclosing union's items and height, the lhs's
        // height]. The current union's items and height are these locals.
        let base = self.r.classes;
        let mut frames = 0usize;
        let (mut items, mut hmax) = (0u32, 0u32);
        let frame = |frames: usize| base + frames * CLASS_WORDS;
        // `[` opened: its frame, its union started with any `-`s and a first `]`.
        macro_rules! open {
            () => {{
                if frames as u32 > NEST {
                    return Err(Fail::Refused);
                }
                if !self.bump_and_bump_space() {
                    return Err(Fail::Refused);
                }
                let mut negated = 0;
                if self.ch() == u32::from(b'^') {
                    if !self.bump_and_bump_space() {
                        return Err(Fail::Refused);
                    }
                    negated = 1;
                }
                let f = frame(frames);
                self.sc[f..f + CLASS_WORDS].copy_from_slice(&[0, negated, items, hmax, 0, 0]);
                frames += 1;
                items = 0;
                hmax = 0;
                self.lpush_empty()?;
                while self.ch() == u32::from(b'-') {
                    self.class_lit(u32::from(b'-'), unicode)?;
                    items += 1;
                    if !self.bump_and_bump_space() {
                        return Err(Fail::Refused);
                    }
                }
                if items == 0 && self.ch() == u32::from(b']') {
                    self.class_lit(u32::from(b']'), unicode)?;
                    items += 1;
                    if !self.bump_and_bump_space() {
                        return Err(Fail::Refused);
                    }
                }
            }};
        }
        open!();
        loop {
            self.bump_space();
            if self.eof() {
                return Err(Fail::Refused);
            }
            let c = self.ch();
            if c == u32::from(b'[') {
                if self.ascii_class(unicode)? {
                    items += 1;
                    continue;
                }
                open!();
                continue;
            }
            if c == u32::from(b']') {
                // The union ended, any operation before it applied, the bracket folded and negated.
                let uh = if items >= 2 { 1 + hmax } else { hmax };
                let kind_h = self.pop_op(&mut frames, uh, unicode)?;
                frames -= 1;
                let f = frame(frames);
                let (negated, pitems, phmax) = (self.sc[f + 1], self.sc[f + 2], self.sc[f + 3]);
                self.bump();
                self.fold_and_negate(unicode, negated != 0)?;
                let h = 1 + kind_h;
                if frames == 0 {
                    return Ok(h);
                }
                self.lunion()?;
                items = pitems + 1;
                hmax = phmax.max(h);
                continue;
            }
            let op = if c == u32::from(b'&') && self.peek() == u32::from(b'&') {
                OP_AND
            } else if c == u32::from(b'-') && self.peek() == u32::from(b'-') {
                OP_MINUS
            } else if c == u32::from(b'~') && self.peek() == u32::from(b'~') {
                OP_XOR
            } else {
                0
            };
            if op != 0 {
                self.i += 2;
                let uh = if items >= 2 { 1 + hmax } else { hmax };
                let lh = self.pop_op(&mut frames, uh, unicode)?;
                let f = frame(frames);
                self.sc[f..f + CLASS_WORDS].copy_from_slice(&[op, 0, 0, 0, lh, 0]);
                frames += 1;
                items = 0;
                hmax = 0;
                self.lpush_empty()?;
                continue;
            }
            self.class_range(unicode)?;
            items += 1;
        }
    }

    /// `pop_class_op`: where the frame on top is an operation, it applied to its lhs (the list below) and the union
    /// (the top list), both folded under `i`; the result's height.
    fn pop_op(&mut self, frames: &mut usize, rhs_h: u32, unicode: bool) -> R<u32> {
        let f = self.r.classes + (*frames - 1) * CLASS_WORDS;
        let op = self.sc[f];
        if op == 0 {
            return Ok(rhs_h);
        }
        let lh = self.sc[f + 4];
        *frames -= 1;
        if self.flags & F_I != 0 {
            self.lfold(unicode)?;
            // Fold the lhs, below: swap it to the top and back.
            self.lswap()?;
            self.lfold(unicode)?;
            self.lswap()?;
        }
        self.lop(op)?;
        Ok(1 + lh.max(rhs_h))
    }
    /// The top two lists swapped.
    fn lswap(&mut self) -> R<()> {
        let (bt, bn) = self.top();
        let below = self.sc[self.ltop + 1] as usize;
        let an = self.sc[below] as usize;
        let to = self.lend;
        self.lroom(2 * (an + bn) + 4)?;
        self.sc.copy_within(bt..bt + 2 * bn, to);
        self.sc.copy_within(below + 2..below + 2 + 2 * an, to + 2 * bn);
        self.lpop();
        self.lpop();
        self.lpush_from(to, bn)?;
        let second = to + 2 * bn;
        let at = self.lend;
        self.sc.copy_within(second..second + 2 * an, at + 2);
        self.sc[at] = an as u32;
        self.sc[at + 1] = self.ltop as u32;
        self.ltop = at;
        self.lend = at + 2 + 2 * an;
        Ok(())
    }

    /// A literal of a class (`class_literal_byte` in bytes mode) added to the top list.
    fn class_lit(&mut self, c: u32, unicode: bool) -> R<()> {
        let c = if unicode { c } else { self.class_byte(c)? };
        self.lpush_range(c, c)?;
        self.lunion()
    }
    /// `class_literal_byte` in UTF-8 mode: a byte past ASCII, written or `\xHH`, is refused.
    fn class_byte(&self, c: u32) -> R<u32> {
        if c > 0x7F { Err(Fail::Refused) } else { Ok(c) }
    }

    /// An item of a class, or a range of two (`parse_set_class_range`), added to the top list.
    fn class_range(&mut self, unicode: bool) -> R<()> {
        let p1 = self.class_item()?;
        self.bump_space();
        if self.eof() {
            return Err(Fail::Refused);
        }
        if self.ch() != u32::from(b'-') || self.peek_space() == u32::from(b']') || self.peek_space() == u32::from(b'-') {
            return match p1 {
                Prim::Lit(c, _) => self.class_lit(c, unicode),
                Prim::Class => self.lunion(),
                _ => Err(Fail::Refused),
            };
        }
        if !self.bump_and_bump_space() {
            return Err(Fail::Refused);
        }
        let p2 = self.class_item()?;
        let (Prim::Lit(a, _), Prim::Lit(b, _)) = (p1, p2) else { return Err(Fail::Refused) };
        if a > b {
            return Err(Fail::Refused);
        }
        let (a, b) = if unicode { (a, b) } else { (self.class_byte(a)?, self.class_byte(b)?) };
        self.lpush_range(a, b)?;
        self.lunion()
    }
    fn class_item(&mut self) -> R<Prim> {
        if self.ch() == u32::from(b'\\') {
            return self.escape();
        }
        let c = self.ch();
        self.bump();
        Ok(Prim::Lit(c, false))
    }

    /// `[:alpha:]` within a class (`maybe_parse_ascii_class`): added to the top list, or `false` (the parser where it
    /// was) when it is none.
    fn ascii_class(&mut self, unicode: bool) -> R<bool> {
        let start = self.i;
        let back = |s: &mut Self| {
            s.i = start;
            Ok(false)
        };
        if !self.bump() || self.ch() != u32::from(b':') {
            return back(self);
        }
        if !self.bump() {
            return back(self);
        }
        let mut negated = false;
        if self.ch() == u32::from(b'^') {
            negated = true;
            if !self.bump() {
                return back(self);
            }
        }
        let name_start = self.i;
        while self.ch() != u32::from(b':') && self.bump() {}
        if self.eof() {
            return back(self);
        }
        let name_end = self.i;
        if !self.bump_if(b":]") {
            return back(self);
        }
        let ranges: &[(u32, u32)] = match &self.p[name_start..name_end] {
            b"alnum" => &[(0x30, 0x39), (0x41, 0x5A), (0x61, 0x7A)],
            b"alpha" => &[(0x41, 0x5A), (0x61, 0x7A)],
            b"ascii" => &[(0, 0x7F)],
            b"blank" => &[(9, 9), (0x20, 0x20)],
            b"cntrl" => &[(0, 0x1F), (0x7F, 0x7F)],
            b"digit" => &[(0x30, 0x39)],
            b"graph" => &[(0x21, 0x7E)],
            b"lower" => &[(0x61, 0x7A)],
            b"print" => &[(0x20, 0x7E)],
            b"punct" => &[(0x21, 0x2F), (0x3A, 0x40), (0x5B, 0x60), (0x7B, 0x7E)],
            b"space" => &[(9, 0x0D), (0x20, 0x20)],
            b"upper" => &[(0x41, 0x5A)],
            b"word" => &[(0x30, 0x39), (0x41, 0x5A), (0x5F, 0x5F), (0x61, 0x7A)],
            b"xdigit" => &[(0x30, 0x39), (0x41, 0x46), (0x61, 0x66)],
            _ => return back(self),
        };
        self.lpush_empty()?;
        for &(a, b) in ranges {
            self.lpush_range(a, b)?;
            self.lunion()?;
        }
        self.fold_and_negate(unicode, negated)?;
        self.lunion()?;
        Ok(true)
    }

    // ---- an item's fragment ----

    /// A primitive outside a class: its fragment (`visit_post`'s literal, dot, assertion, class).
    fn prim_frag(&mut self, p: Prim) -> R<Frag> {
        let unicode = self.flags & F_UNI != 0;
        match p {
            Prim::Lit(c, x) => {
                // `ast_literal_to_scalar`: a `\xHH` past ASCII is a byte, refused in UTF-8 mode.
                if !unicode && x && c > 0x7F {
                    return Err(Fail::Refused);
                }
                if self.flags & F_I != 0 {
                    let folds = if unicode { t::FOLD.binary_search_by_key(&c, |f| f.0).is_ok() } else { c < 0x80 && (c as u8).is_ascii_alphabetic() };
                    if folds {
                        self.lpush_range(c, c)?;
                        self.lfold(unicode)?;
                        return self.class_frag();
                    }
                }
                self.literal(c)
            }
            Prim::Dot => {
                if !unicode {
                    return Err(Fail::Refused);
                }
                if self.flags & F_S != 0 {
                    self.lpush_range(0, 0x10_FFFF)?;
                } else {
                    self.lpush_range(0, 0x10_FFFF)?;
                    self.lpush_range(0x0A, 0x0A)?;
                    self.lop(OP_MINUS)?;
                    if self.flags & F_CRLF != 0 {
                        self.lpush_range(0x0D, 0x0D)?;
                        self.lop(OP_MINUS)?;
                    }
                }
                self.class_frag()
            }
            Prim::Look(a) => {
                let (m, crlf) = (self.flags & F_M != 0, self.flags & F_CRLF != 0);
                let l = match a {
                    A_START_LINE => if m { if crlf { L_START_CRLF } else { L_START_LF } } else { L_START },
                    A_END_LINE => if m { if crlf { L_END_CRLF } else { L_END_LF } } else { L_END },
                    A_START_TEXT => L_START,
                    A_END_TEXT => L_END,
                    A_WORD => if unicode { L_WORD_UNICODE } else { L_WORD_ASCII },
                    A_NOT_WORD => if unicode { L_WORD_UNICODE_NEGATE } else { L_WORD_ASCII_NEGATE },
                    A_WORD_START => if unicode { L_WORD_START_UNICODE } else { L_WORD_START_ASCII },
                    A_WORD_END => if unicode { L_WORD_END_UNICODE } else { L_WORD_END_ASCII },
                    A_WORD_START_HALF => if unicode { L_WORD_START_HALF_UNICODE } else { L_WORD_START_HALF_ASCII },
                    _ => if unicode { L_WORD_END_HALF_UNICODE } else { L_WORD_END_HALF_ASCII },
                };
                self.look(l)
            }
            Prim::Class => self.class_frag(),
        }
    }

    /// The top list (a class) as states, popped: nothing for an empty class; one sparse state for ASCII; else
    /// regex-automata's `Utf8Compiler` over each range's UTF-8 sequences.
    fn class_frag(&mut self) -> R<Frag> {
        let (at, an) = self.top();
        if an == 0 {
            self.lpop();
            let s = self.emit([S_FAIL, 0, 0, 0])?;
            return Ok(Frag { lo: s, start: s, head: NONE, tail: NONE, min: NONE, max: NONE, h: 0 });
        }
        let (min, max) = (utf8_len(self.sc[at]), utf8_len(self.sc[at + 2 * an - 1]));
        let target = self.emit([S_EMPTY, NONE, 0, 0])?;
        let hole = Self::fw(target, 1);
        let start = if self.sc[at + 2 * an - 1] <= 0x7F {
            let tr = self.r.nodes;
            for k in 0..an {
                self.sc[tr + 3 * k] = self.sc[at + 2 * k];
                self.sc[tr + 3 * k + 1] = self.sc[at + 2 * k + 1];
                self.sc[tr + 3 * k + 2] = target;
            }
            self.sparse(tr, an)?
        } else {
            self.utf8_class(at, an, target)?
        };
        self.lpop();
        Ok(Frag { lo: target, start, head: hole, tail: hole, min, max, h: 0 })
    }

    // ---- regex-automata's `Utf8Compiler` and regex-syntax's `Utf8Sequences` ----

    fn node(&self, k: usize) -> usize {
        self.r.nodes + k * NODE
    }
    fn utf8_class(&mut self, at: usize, an: usize, target: u32) -> R<u32> {
        // A new version for this class's entries; the entries written first, at a compile's first.
        if self.version == 0 {
            let c = self.r.cache;
            self.sc[c..c + 2 * CACHE].fill(0);
        }
        self.version += 1;
        // The uncompiled nodes: the root, empty.
        let mut un = 1usize;
        let root = self.node(0);
        self.sc[root] = 0;
        self.sc[root + 1] = 0;
        for k in 0..an {
            let (mut stack, mut sn) = ([(0u32, 0u32); 16], 1usize);
            stack[0] = (self.sc[at + 2 * k], self.sc[at + 2 * k + 1]);
            // Each sequence of the range (`Utf8Sequences::next`).
            'top: while sn > 0 {
                sn -= 1;
                let (s, mut e) = stack[sn];
                'inner: loop {
                    if s < 0xE000 && e > 0xD7FF {
                        stack[sn] = (0xE000, e);
                        sn += 1;
                        e = 0xD7FF;
                        continue 'inner;
                    }
                    if s > e {
                        continue 'top;
                    }
                    for i in 1..4u32 {
                        let max = [0, 0x7F, 0x7FF, 0xFFFF][i as usize];
                        if s <= max && max < e {
                            stack[sn] = (max + 1, e);
                            sn += 1;
                            e = max;
                            continue 'inner;
                        }
                    }
                    if e <= 0x7F {
                        let seq = [(s, e), (0, 0), (0, 0), (0, 0)];
                        self.utf8_add(&seq, 1, &mut un, target)?;
                        continue 'top;
                    }
                    for i in 1..4u32 {
                        let m = (1u32 << (6 * i)) - 1;
                        if (s & !m) != (e & !m) {
                            if (s & m) != 0 {
                                stack[sn] = ((s | m) + 1, e);
                                sn += 1;
                                e = s | m;
                                continue 'inner;
                            }
                            if (e & m) != m {
                                stack[sn] = (e & !m, e);
                                sn += 1;
                                e = (e & !m) - 1;
                                continue 'inner;
                            }
                        }
                    }
                    let (mut a, mut b) = ([0u8; 4], [0u8; 4]);
                    let la = char::from_u32(s).ok_or(Fail::Refused)?.encode_utf8(&mut a).len();
                    char::from_u32(e).ok_or(Fail::Refused)?.encode_utf8(&mut b);
                    let mut seq = [(0u32, 0u32); 4];
                    for j in 0..la {
                        seq[j] = (u32::from(a[j]), u32::from(b[j]));
                    }
                    self.utf8_add(&seq, la, &mut un, target)?;
                    continue 'top;
                }
            }
        }
        // `finish`: everything compiled, then the root.
        self.compile_from(0, &mut un, target)?;
        let root = self.node(0);
        let count = self.sc[root] as usize;
        self.utf8_compile(root + 4, count)
    }
    /// `Utf8Compiler::add`.
    fn utf8_add(&mut self, seq: &[(u32, u32); 4], len: usize, un: &mut usize, target: u32) -> R<()> {
        let mut prefix = 0;
        while prefix < len && prefix < *un {
            let nd = self.node(prefix);
            if self.sc[nd + 1] != 0 && self.sc[nd + 2] == seq[prefix].0 && self.sc[nd + 3] == seq[prefix].1 {
                prefix += 1;
            } else {
                break;
            }
        }
        self.compile_from(prefix, un, target)?;
        // `add_suffix`.
        let last = self.node(*un - 1);
        self.sc[last + 1] = 1;
        self.sc[last + 2] = seq[prefix].0;
        self.sc[last + 3] = seq[prefix].1;
        for &(a, b) in &seq[prefix + 1..len] {
            let nd = self.node(*un);
            self.sc[nd] = 0;
            self.sc[nd + 1] = 1;
            self.sc[nd + 2] = a;
            self.sc[nd + 3] = b;
            *un += 1;
        }
        Ok(())
    }
    /// `Utf8Compiler::compile_from`.
    fn compile_from(&mut self, from: usize, un: &mut usize, target: u32) -> R<()> {
        let mut next = target;
        while from + 1 < *un {
            *un -= 1;
            let nd = self.node(*un);
            self.freeze(nd, next);
            let count = self.sc[nd] as usize;
            next = self.utf8_compile(nd + 4, count)?;
        }
        let nd = self.node(*un - 1);
        self.freeze(nd, next);
        Ok(())
    }
    /// `set_last_transition`.
    fn freeze(&mut self, nd: usize, next: u32) {
        if self.sc[nd + 1] != 0 {
            let k = self.sc[nd] as usize;
            self.sc[nd + 4 + 3 * k] = self.sc[nd + 2];
            self.sc[nd + 4 + 3 * k + 1] = self.sc[nd + 3];
            self.sc[nd + 4 + 3 * k + 2] = next;
            self.sc[nd] += 1;
            self.sc[nd + 1] = 0;
        }
    }
    /// `Utf8Compiler::compile`: a node's transitions as a sparse state, or the same one this class made already.
    fn utf8_compile(&mut self, tr: usize, count: usize) -> R<u32> {
        let mut h: u64 = 14_695_981_039_346_656_037;
        for k in 0..3 * count {
            h = (h ^ u64::from(self.sc[tr + k])).wrapping_mul(1_099_511_628_211);
        }
        let slot = self.r.cache + 2 * (h % CACHE as u64) as usize;
        if self.sc[slot] == self.version {
            let sid = self.sc[slot + 1];
            let w = Self::fw(sid, 0) as usize;
            let at = self.out[w + 2] as usize;
            if self.out[w + 1] as usize == count && (0..3 * count).all(|k| self.out[at + k] == self.sc[tr + k]) {
                return Ok(sid);
            }
        }
        let sid = self.sparse(tr, count)?;
        self.sc[slot] = self.version;
        self.sc[slot + 1] = sid;
        Ok(sid)
    }
}

fn union_min(a: u32, b: u32) -> u32 {
    if a == NONE || b == NONE { NONE } else { a.min(b) }
}
fn union_max(a: u32, b: u32) -> u32 {
    if a == NONE || b == NONE { NONE } else { a.max(b) }
}

#[cfg(test)]
pub(crate) mod tests {
    extern crate std;
    use alloc::format;
    use alloc::string::String;
    use alloc::vec;
    use alloc::vec::Vec;
    use regex_syntax::hir::{Class, ClassUnicode, ClassUnicodeRange, Hir, HirKind};

    const NONE: u32 = u32::MAX;

    /// regex-syntax 0.8.12's table sources (its names are private to it; its sets and folds are not).
    fn source_dir() -> std::path::PathBuf {
        let home = std::env::var_os("CARGO_HOME").map(std::path::PathBuf::from).unwrap_or_else(|| std::path::PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cargo"));
        for e in std::fs::read_dir(home.join("registry/src")).expect("cargo's registry").flatten() {
            let d = e.path().join("regex-syntax-0.8.12/src/unicode_tables");
            if d.is_dir() {
                return d;
            }
        }
        panic!("regex-syntax 0.8.12's sources")
    }

    /// A line's `("a", "b"),`.
    fn pair(line: &str) -> Option<(String, String)> {
        let t = line.trim().strip_prefix("(\"")?.strip_suffix("\"),")?;
        let (a, b) = t.split_once("\", \"")?;
        Some((a.into(), b.into()))
    }

    /// The ranges of the class a pattern is, by regex-syntax's own parser (`None`: it refuses the pattern).
    pub(crate) fn api(pattern: &str) -> Option<Vec<(u32, u32)>> {
        let hir = regex_syntax::ParserBuilder::new().build().parse(pattern).ok()?;
        Some(ranges_of(&hir))
    }

    pub(crate) fn ranges_of(hir: &Hir) -> Vec<(u32, u32)> {
        match hir.kind() {
            HirKind::Class(Class::Unicode(c)) => c.ranges().iter().map(|r| (r.start() as u32, r.end() as u32)).collect(),
            HirKind::Class(Class::Bytes(c)) => c.ranges().iter().map(|r| (u32::from(r.start()), u32::from(r.end()))).collect(),
            HirKind::Literal(l) => {
                let s = core::str::from_utf8(&l.0).expect("a literal's UTF-8");
                let c = s.chars().next().expect("a character") as u32;
                assert_eq!(s.chars().count(), 1, "one character");
                vec![(c, c)]
            }
            k => panic!("{k:?}: not a class"),
        }
    }

    /// The text of `rx_tables.rs`: regex-syntax's property names and values (from its sources), the sets each names
    /// and simple case folding (from its parser and `ClassUnicode`).
    fn tables() -> String {
        let dir = source_dir();
        let names_src = std::fs::read_to_string(dir.join("property_names.rs")).expect("property_names.rs");
        let props: Vec<(String, String)> = names_src.lines().filter_map(pair).collect();
        let values_src = std::fs::read_to_string(dir.join("property_values.rs")).expect("property_values.rs");
        let mut values: Vec<(String, String, String)> = Vec::new();
        let mut cur = String::new();
        for line in values_src.lines() {
            let t = line.trim();
            if let Some(p) = pair(line) {
                values.push((cur.clone(), p.0, p.1));
            } else if t.starts_with('"') && t.ends_with("\",") {
                cur = t[1..t.len() - 2].into();
            }
        }
        let mut canon: Vec<String> = props.iter().map(|p| p.1.clone()).chain(values.iter().map(|v| v.0.clone())).collect();
        canon.sort();
        canon.dedup();
        let pid = |n: &str| canon.iter().position(|c| c == n).unwrap_or_else(|| panic!("{n}: a property")) as u32;
        let mut sets: Vec<Vec<(u32, u32)>> = Vec::new();
        // Each set once, whatever names it.
        let mut set_id = |_key: String, r: Vec<(u32, u32)>| -> u32 {
            if let Some(i) = sets.iter().position(|s| *s == r) {
                return i as u32;
            }
            sets.push(r);
            sets.len() as u32 - 1
        };
        let prop_set: Vec<u32> = canon.iter().map(|c| api(&format!(r"\p{{{c}}}")).map_or(NONE, |r| set_id(format!("bool:{c}"), r))).collect();
        // Ages: each version's own characters (regex-syntax's `age` tables), in version order; a query is the union of
        // those to its version.
        // A value's set by its alias, else its canonical name (a name normalized loses a leading "is").
        let by_value = |p: &str, alias: &str, v: &str| api(&format!(r"\p{{{p}={alias}}}")).or_else(|| api(&format!(r"\p{{{p}={v}}}")));
        // (`Age=Unassigned` is a value regex refuses.)
        let mut ages: Vec<(String, Vec<(u32, u32)>)> = values.iter().filter(|v| v.0 == "Age").filter_map(|v| Some((v.2.clone(), by_value("Age", &v.1, &v.2)?))).collect();
        ages.sort_by_key(|a| a.1.iter().map(|r| r.1 - r.0 + 1).sum::<u32>());
        ages.dedup_by(|a, b| a.0 == b.0);
        let mut seen = vec![false; 0x11_0000];
        let mut age_ids = Vec::new();
        for (name, cum) in &ages {
            let mut own: Vec<(u32, u32)> = Vec::new();
            for &(a, b) in cum {
                for c in a..=b {
                    if !seen[c as usize] {
                        seen[c as usize] = true;
                        match own.last_mut() {
                            Some(r) if r.1 + 1 == c => r.1 = c,
                            _ => own.push((c, c)),
                        }
                    }
                }
            }
            age_ids.push(set_id(format!("age:{name}"), own));
        }
        let mut vals: Vec<(u32, String, u32)> = values
            .iter()
            .map(|(p, alias, v)| {
                let id = match p.as_str() {
                    "Age" => ages.iter().position(|a| a.0 == *v).map_or(NONE, |i| i as u32),
                    _ => by_value(p, alias, v).map_or(NONE, |r| set_id(format!("{p}:{v}"), r)),
                };
                (pid(p), alias.clone(), id)
            })
            .collect();
        vals.sort();
        let digit = set_id("perl:d".into(), api(r"\d").expect(r"\d"));
        let space = set_id("perl:s".into(), api(r"\s").expect(r"\s"));
        let word = set_id("perl:w".into(), api(r"\w").expect(r"\w"));
        let unassigned = set_id("General_Category:Unassigned".into(), api(r"\p{gc=Unassigned}").expect("Cn"));
        let alphabetic = set_id("bool:Alphabetic".into(), api(r"\p{Alphabetic}").expect("Alphabetic"));
        let number = set_id("General_Category:Number".into(), api(r"\p{gc=Number}").expect("N"));
        let mut fold: Vec<(u32, Vec<u32>)> = Vec::new();
        for c in (0..=0x10_FFFFu32).filter_map(char::from_u32) {
            let mut cls = ClassUnicode::new([ClassUnicodeRange::new(c, c)]);
            cls.case_fold_simple();
            let others: Vec<u32> = cls.ranges().iter().flat_map(|r| r.start() as u32..=r.end() as u32).filter(|&x| x != c as u32).collect();
            if !others.is_empty() {
                assert!(others.len() <= 3, "{c:?}: {others:?}");
                fold.push((c as u32, others));
            }
        }
        let mut names: Vec<u8> = Vec::new();
        let mut name = |s: &str| {
            let at = names.len() as u32;
            names.extend_from_slice(s.as_bytes());
            (at, s.len() as u32)
        };
        let prop_rows: Vec<(u32, u32, u32)> = props.iter().map(|(a, c)| { let (o, l) = name(a); (o, l, pid(c)) }).collect();
        let val_rows: Vec<(u32, u32, u32, u32)> = vals.iter().map(|(p, a, id)| { let (o, l) = name(a); (*p, o, l, *id) }).collect();
        let mut ranges: Vec<(u32, u32)> = Vec::new();
        let set_rows: Vec<(u32, u32)> = sets.iter().map(|s| { let at = ranges.len() as u32; ranges.extend_from_slice(s); (at, s.len() as u32) }).collect();
        let mut out = String::from(
            "//! The regex compile's Unicode data (R13 T9), regex-syntax 0.8.12's: its property names and values, the sets they\n\
             //! name, and simple case folding. Generated by `functions::rx_compile::tests::the_tables_are_regex_syntaxs`\n\
             //! (`RERAIL_WRITE_RX=1` writes it again). Never edit it by hand.\n\n",
        );
        let list = |out: &mut String, decl: String, items: Vec<String>, per: usize| {
            *out += &format!("{decl} = [\n");
            for ch in items.chunks(per) {
                *out += &format!("    {}\n", ch.join(" "));
            }
            *out += "];\n";
        };
        out += &format!("pub static NAMES: &[u8] = b\"{}\";\n", names.iter().flat_map(|&b| (b as char).escape_default()).collect::<String>());
        list(&mut out, format!("pub static PROPS: [(u32, u32, u32); {}]", prop_rows.len()), prop_rows.iter().map(|r| format!("({}, {}, {}),", r.0, r.1, r.2)).collect(), 8);
        list(&mut out, format!("pub static PROP_SET: [u32; {}]", prop_set.len()), prop_set.iter().map(|s| format!("{s:#x},")).collect(), 12);
        list(&mut out, format!("pub static VALUES: [(u32, u32, u32, u32); {}]", val_rows.len()), val_rows.iter().map(|r| format!("({}, {}, {}, {:#x}),", r.0, r.1, r.2, r.3)).collect(), 6);
        list(&mut out, format!("pub static SETS: [(u32, u32); {}]", set_rows.len()), set_rows.iter().map(|r| format!("({}, {}),", r.0, r.1)).collect(), 10);
        list(&mut out, format!("pub static RANGES: [(u32, u32); {}]", ranges.len()), ranges.iter().map(|r| format!("({:#x}, {:#x}),", r.0, r.1)).collect(), 8);
        list(&mut out, format!("pub static FOLD: [(u32, [u32; 3]); {}]", fold.len()), fold.iter().map(|(c, o)| { let w = |k: usize| o.get(k).map_or("NONE".into(), |x| format!("{x:#x}")); format!("({c:#x}, [{}, {}, {}]),", w(0), w(1), w(2)) }).collect(), 4);
        list(&mut out, format!("pub static AGES: [u32; {}]", age_ids.len()), age_ids.iter().map(|s| format!("{s},")).collect(), 16);
        for (k, p) in [("GC", "General_Category"), ("SC", "Script"), ("SCX", "Script_Extensions"), ("AGE", "Age"), ("GCB", "Grapheme_Cluster_Break"), ("SB", "Sentence_Break"), ("WB", "Word_Break")] {
            out += &format!("pub const PROP_{k}: u32 = {};\n", pid(p));
        }
        for (k, s) in [("DIGIT", digit), ("SPACE", space), ("WORD", word), ("UNASSIGNED", unassigned), ("ALPHABETIC", alphabetic), ("NUMBER", number)] {
            out += &format!("pub const SET_{k}: u32 = {s};\n");
        }
        out += "const NONE: u32 = u32::MAX;\n";
        out
    }

    /// A pattern's program by `compile` as `how` says (`C_*`), room given until it is enough (`None`: refused).
    pub(crate) fn compiled_as(pat: &str, how: u32) -> Option<Vec<u8>> {
        let (mut words, mut scratch) = (1024, super::scratch_floor(pat.len()));
        loop {
            let mut out = vec![0x5A5A_5A5Au32; words];
            let mut sc = vec![0x5A5A_5A5Au32; scratch];
            match super::compile(pat.as_bytes(), how, &mut out, &mut sc) {
                Ok(n) => return Some(out[..n].iter().flat_map(|w| w.to_le_bytes()).collect()),
                Err(super::Fail::Refused) => return None,
                Err(super::Fail::Short) => {
                    words *= 2;
                    scratch *= 2;
                }
            }
        }
    }

    /// Whether `compile` refuses what regex refuses, and its program's searches find what regex-automata's PikeVM
    /// finds (the match and every group's span) over each text, from each start, anchored and not; and its named
    /// groups are regex's, in order.
    fn check(pat: &str, texts: &[&[u8]], every_start: bool) -> Result<bool, String> {
        check_as(pat, 0, texts, every_start)
    }

    /// `check` of the program `compile` makes as `how` says, against regex's of the pattern it means: `^(?:p)$` for
    /// `C_WHOLE` (when regex reads that: wrapped, a pattern can pass the nesting limit, or a malformed one parse),
    /// `case_insensitive` for `C_FOLD`.
    fn check_as(pat: &str, how: u32, texts: &[&[u8]], every_start: bool) -> Result<bool, String> {
        use super::super::rx::{header, out_at, scratch_words, search, NO_POS, P_NAMES_AT, P_SLOTS};
        use regex_automata::nfa::thompson::pikevm::PikeVM;
        use regex_automata::{Anchored, Input, PatternID};
        let fold = how & super::C_FOLD != 0;
        let regex = regex::RegexBuilder::new(pat).case_insensitive(fold).build();
        let accepts = regex.is_ok();
        let p = compiled_as(pat, how);
        // The one difference the page allows (§4, A): a pattern regex refuses for its size limit alone (its NFA's
        // bytes, forward and reverse; the compile counts its program's words).
        if matches!(regex, Err(regex::Error::CompiledTooBig(_))) {
            return Ok(false);
        }
        if p.is_some() != accepts {
            return Err(format!("{pat:?}: regex {}, the compile {}", if accepts { "accepts" } else { "refuses" }, if p.is_some() { "accepts" } else { "refuses" }));
        }
        let Some(p) = p else { return Ok(false) };
        let meant = if how & super::C_WHOLE != 0 { format!("^(?:{pat})$") } else { String::from(pat) };
        let built = PikeVM::builder().syntax(regex_automata::util::syntax::Config::new().case_insensitive(fold)).build(&meant);
        let vm = match built {
            Ok(vm) => vm,
            Err(_) if how & super::C_WHOLE != 0 => return Ok(false),
            Err(e) => return Err(format!("{pat:?}: {e}")),
        };
        let names: Vec<u32> = vm.get_nfa().group_info().pattern_names(PatternID::ZERO).enumerate().filter(|(_, n)| n.is_some()).map(|(g, _)| g as u32).collect();
        let w = |i: usize| u32::from_le_bytes(p[4 * i..4 * i + 4].try_into().unwrap());
        let at = header(&p, P_NAMES_AT) as usize;
        let got: Vec<u32> = (0..w(at) as usize).map(|k| w(at + 1 + k)).collect();
        if got != names || p.len() != 4 * (at + 1 + names.len()) {
            return Err(format!("{pat:?}: named groups {got:?}, regex's {names:?}"));
        }
        let mut cache = vm.create_cache();
        let s = header(&p, P_SLOTS) as usize;
        let mut want = vec![None; vm.get_nfa().group_info().slot_len()];
        if want.len() != s {
            return Err(format!("{pat:?}: {s} slots, regex's {}", want.len()));
        }
        let mut sc = vec![0x5A5A_5A5Au32; scratch_words(&p)];
        let out = out_at(&p);
        for &x in texts {
            for start in 0..=if every_start { x.len() } else { 0 } {
                for anchored in [false, true] {
                    let input = Input::new(x).span(start..x.len()).anchored(if anchored { Anchored::Yes } else { Anchored::No });
                    let hit = vm.search_slots(&mut cache, &input, &mut want).is_some();
                    let found = search(&p, x, start, anchored, &mut sc, &core::cell::Cell::new(0));
                    let got = &sc[out..out + s];
                    let want: Vec<u32> = want.iter().map(|w| w.map_or(NO_POS, |v| v.get() as u32)).collect();
                    if found != hit || (hit && got != want.as_slice()) {
                        return Err(format!("{pat:?} over {:?} from {start}, anchored {anchored}: {found} {got:?}, regex {hit} {want:?}", String::from_utf8_lossy(x)));
                    }
                }
            }
        }
        Ok(true)
    }

    pub(crate) const TEXTS: [&str; 6] = [
        "def foo(x): return x  # noqa: E501, SEC12\n",
        "{\"jobs\": 4, \"name\": \"\u{e9}t\u{e9}\"}",
        "Stra\u{df}e \u{3a3}\u{3c3}\u{3c2} K\u{212a}k \u{17f}s \u{1f600}\r\nline2\n\n_x9 \u{663}\u{664} a-b",
        "aaa bbb\tAbC 0123 x_y z\r\n",
        "",
        "\u{10ffff}\u{e000}\u{d7ff}\u{7ff}\u{800}\u{ffff}\u{10000}",
    ];

    /// The constructs' patterns: escapes, flags and their scopes, groups, repetitions counted and not (greedy, lazy,
    /// swapped), alternation, classes (brackets, ranges, set operations, ASCII, Perl, Unicode by name and value,
    /// negated, folded), looks, regex's refusals, and the size limit's edges.
    pub(crate) fn construct_patterns() -> Vec<String> {
        let pats: &[&str] = &[
            r"", r"a", r"abc", r"a|b|c", r"a|", r"|a", r"(a|ab)(c|bcd)(d*)", r"a*", r"a+?", r"a??", r"(?U)a*", r"(?U)a*?", r"a{2}", r"a{2,}", r"a{2,4}", r"a{2,4}?", r"a{0}", r"a{0,0}",
            r"a{1}", r"a{,3}", r"a{3,2}", r"x{0,3}y", r"(a*)*", r"(a*)+", r"(a?){3}", r"(|a){2,3}", r"(?:a|b)*c", r"(a)(b)?(c)", r"(?P<x>a)(?<y>b)", r"(?P<x>a)(?P<x>b)",
            r"(?<1x>a)", r"(?<x.y[0]>a)", r"()", r"(?:)", r"(?i)abc", r"(?i:a)b", r"a(?i)b|c", r"(?i)k", r"(?i)\u{212a}", r"(?i)\u{17f}", r"(?i)ß", r"(?i)[a-z]", r"(?i)[^a-z]",
            r"(?-u)(?i)k", r"(?-u)\xff", r"(?-u)[\x00-\x7f]", r"(?-u)[^a]", r"(?-u).", r"(?-u)\w+", r"(?-u)\W", r"(?s).", r".", r"(?R).", r"(?Rm)^$", r"(?m)^a$", r"^a$",
            r"(?m)$", r"\Aa\z", r"\b", r"\B", r"\bx\b", r"\<a", r"a\>", r"\b{start}a", r"a\b{end}", r"\b{start-half}a", r"a\b{end-half}", r"\b{x}", r"a\b{2}", r"(?-u)\b",
            r"\d+", r"\D", r"\s", r"\S+", r"\w", r"\W", r"[\d\s]", r"[^\w]", r"\pL", r"\PL", r"\p{L}", r"\p{Greek}", r"\p{greek}", r"\p{Is_Greek}", r"\p{sc=Greek}",
            r"\p{scx=Grek}", r"\p{gc=Lu}", r"\p{Lu}", r"\p{Uppercase}", r"\p{Alphabetic}", r"\p{N}", r"\p{any}", r"\p{ascii}", r"\p{assigned}", r"\P{assigned}",
            r"\p{age=3.0}", r"\p{Age:6.1}", r"\p{gcb=Extend}", r"\p{wb=ALetter}", r"\p{sb=Upper}", r"\p{gc!=L}", r"\P{gc!=L}", r"\p{Nope}", r"\p{x=y}", r"\p{cf}",
            r"\p{lc}", r"\p{sc}", r"\p{isc}", r"\pN", r"\p", r"\p{", r"\p{L", r"(?i)\p{Lu}", r"(?i)\P{Lu}", r"[[:alpha:]]", r"[[:^alpha:]]", r"[[:word:]x]", r"[:alpha:]",
            r"[[:nope:]]", r"[a-c[x-z]]", r"[a-z&&[^aeiou]]", r"[a-z--[aeiou]]", r"[a-f~~c-h]", r"[\w&&\p{Greek}]", r"(?i)[a-c&&B]", r"[]a]", r"[^]a]", r"[-a]", r"[a-]", r"[--a]",
            r"[a-\d]", r"[z-a]", r"[\x41-\x5a]", r"[\u{41}-\u{5a}]", r"[a&&]", r"[&&a]", r"[a&&&b]", r"[^\x00-\x{10ffff}]", r"[^\s\S]", r"a[^\s\S]|b", r"[a]]", r"[a",
            r"[[]", r"[\[]", r"[\]]", r"[\^]", r"[\-]", r"[a-c-e]", r"\x41", r"\x{263a}", r"\u263a", r"\U0001F600", r"\x{110000}", r"\x{d800}", r"\x{}", r"\x4", r"\xg1",
            r"\a\f\t\n\r\v", r"\0", r"\1", r"\.", r"\-", r"\~", r"\%", r"\e", r"\k", r"\<", r"\Q", r"(?x) a b # c
 c", r"(?x)a\ b", r"(?x)[a b]", r"(?x)a { 2 , 3 }",
            r"(?x)\p{ L }", r"(?x)(?i) k", r"(?x)a#", r"(?x)[a # x
 b]", r"(?x)\x 4 1", r"(?x)a{2#c
}", r"(?i-i)a", r"(?ii)a", r"(?--i)a", r"(?i-)a", r"(?)", r"(?z)a",
            r"(?u)a", r"(?-u)a", r"(?R)a", r"(?is:a.b)", r"(?=a)", r"(?!a)", r"(?<=a)", r"(?<!a)", r"(a", r"a)", r"*", r"+a", r"a**", r"a*+", r"a{2}{3}", r"(?i)*", r"a|*", r"{2}",
            r"a{", r"a{2", r"a{2,", r"a{x}", r"a{ 2 }", r"a{2 , 3}", r"a{4294967296}", r"a{1000}", r"a{1001}", r"(a{100}){100}", r"(?:(?:(?:a)))", r"x{2}{3}",
            r"\u{0}", r"[\x{e000}-\x{10ffff}]", r"[\x{d7ff}-\x{e000}]", r"[\x{80}-\x{10ffff}]", r"[\x{7f}-\x{800}]", r"[^a-z]+", r"(?s)[^\n]",
            r"[\pL\pN_]+", r"(?:\p{L}|\p{N})+", r"\w+@\w+\.\w+", r"(?m)^\s*#.*$", r"^(\d+)\.(\d+)\.(\d+)(?:-([\w.]+))?$", r"(?i)select\s+\*\s+from",
            r"(?-u)é", r"(?-u)(?i)é", r"(?-u)[\xff&&a]", r"(?-u)[é]", r"a{99999999999999999999999}", r"a{4294967295,}", r"a{,99999999999999999999}",
            r"\w{100}", r"\w{1000}", r"(?:\w{100}){100}", r"a{1000}{1000}", r"a{100}{100}{10}", r"[a-z]{100000}", r"\pL{100}", r"\pL{200}", r"\pL{250}", r"\pL{300}",
        ];
        pats.iter().map(|p| String::from(*p)).collect()
    }

    /// Each construct, refused or not as regex does, and matching as it does: escapes, flags and their scopes,
    /// groups, repetitions counted and not (greedy, lazy, swapped), alternation, classes (brackets, ranges, set
    /// operations, ASCII, Perl, Unicode by name and value, negated, folded), looks, and regex's refusals.
    #[test]
    fn the_compile_is_regexs_over_the_constructs() {
        let pats = construct_patterns();
        let texts: Vec<&[u8]> = TEXTS.iter().map(|t| t.as_bytes()).chain([&b"a\xffb\xc3"[..]]).collect();
        let (mut bad, mut ran) = (Vec::new(), 0);
        for pat in &pats {
            match check(pat, &texts, true) {
                Ok(true) => ran += 1,
                Ok(false) => {}
                Err(e) => bad.push(e),
            }
        }
        assert_eq!((ran, pats.len()), (183, 244), "the constructs regex accepts, of all");
        // `match`'s whole text and `irx`'s folded case, over the same.
        for how in [super::C_WHOLE, super::C_FOLD, super::C_WHOLE | super::C_FOLD] {
            for pat in &pats {
                if let Err(e) = check_as(pat, how, &texts, false) {
                    bad.push(format!("how {how}: {e}"));
                }
            }
        }
        // The nesting limit and the size limit, at their edges.
        for pat in ["(".repeat(250) + &")".repeat(250), "(".repeat(251) + &")".repeat(251), "[".repeat(250) + "a" + &"]".repeat(250), "[".repeat(251) + "a" + &"]".repeat(251)] {
            if let Err(e) = check(&pat, &texts[..1], false) {
                bad.push(e.chars().take(300).collect());
            }
        }
        assert!(bad.is_empty(), "{} of {}:\n{}", bad.len(), pats.len(), bad.join("\n"));
    }

    /// Every pattern of the corpus (the rules' and the docs'), as regex compiles and runs it.
    #[test]
    fn the_compile_is_regexs_over_the_corpus() {
        let pats = super::super::rx::tests::corpus_patterns();
        let texts: Vec<&[u8]> = TEXTS.iter().map(|t| t.as_bytes()).collect();
        let (mut ran, mut bad) = (0, Vec::new());
        for pat in &pats {
            let mut t = texts.clone();
            t.push(pat.as_bytes());
            match check(pat, &t, false) {
                Ok(true) => ran += 1,
                Ok(false) => {}
                Err(e) => bad.push(e),
            }
        }
        assert!(bad.is_empty(), "{} of {}:\n{}", bad.len(), pats.len(), bad.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
        assert!(ran > 2000, "{ran} ran");
    }

    /// `rx_tables.rs` is regex-syntax's data (`RERAIL_WRITE_RX=1` writes it again).
    #[test]
    fn the_tables_are_regex_syntaxs() {
        let out = tables();
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/functions/rx_tables.rs");
        if std::env::var_os("RERAIL_WRITE_RX").is_some() {
            std::fs::write(path, &out).expect("rx_tables.rs written");
        }
        assert_eq!(std::fs::read_to_string(path).expect("rx_tables.rs"), out, "RERAIL_WRITE_RX=1 writes it again");
    }
}
