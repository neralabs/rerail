//! Regexes (R13, the *R13 Regexes and Semver* page): a pattern's named groups, which K0 binds to a rule's variables
//! of the same names (`k0::statement`, T7); and the Pike VM a compiled pattern runs on (T8, `search`).
//!
//! **A program** (a pattern compiled, words in a block): its header's eight words (`P_*`: its states, its capture
//! slots, its start state, the most stack entries a closure takes, its states' first word, its group names' first
//! word), then four words a state (`S_*`: its kind, then its words), then the sparse states' ranges (first byte, last
//! byte, next state) and the unions' alternates. It is the device's group program (decision 0688, `text::table`'s
//! `GroupProgram`) with every group's two slots in place of one group's, and every look of regex-automata 0.4.18's
//! Thompson NFA (`L_*`) in place of the text's start and end.
//!
//! **The VM** is regex-automata 0.4.18's `PikeVM`, leftmost-first, step for step (`search`): a set of threads in
//! priority order, each state at most once a position, each thread's slots; a closure over the ε-states by an explicit
//! stack whose captures are restored as it unwinds. Unanchored, it starts a thread at each position until a match is
//! found. Its work is O(the text's bytes × the program's states × its slots); it keeps nothing past a call, its rooms
//! (`scratch_words`) the caller's.
//!
//! A named group is `(?<name>…)` or `(?P<name>…)`, outside a class and not escaped, in the regex dialect's grammar
//! (decision 0495). `(?<=` and `(?<!` are look-behinds, which the dialect refuses: no group. Groups are numbered in the
//! order they open, named ones only, from 0. UKL's `rx_group_of` (`ukl/delta/rx.h`) is this, step for step.

/// The lexer's states over a pattern's bytes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum St {
    /// Outside a class.
    Out,
    /// Past a `\` outside a class: the next byte is its own.
    Esc,
    /// Past `(`, `(?` and `(?P`.
    Paren,
    Q,
    Qp,
    /// Past `(?<` or `(?P<`: a name, unless a look-behind's `=` or `!` follows.
    Lt,
    /// In a group's name.
    Name,
    /// In a class: just opened (a `^` and then a `]` are its own characters), past its `^`, within it, past a `\`.
    Open,
    Caret,
    In,
    InEsc,
}

/// Which named group a name is: the lexer fed a pattern's bytes one at a time (`feed`), comparing each group's name
/// with `name` as it reads it. O(1) work a byte, nothing kept but its state.
pub struct GroupOf<'n> {
    name: &'n [u8],
    st: St,
    depth: u32,
    ord: u32,
    at: usize,
    same: bool,
    found: Option<u32>,
    backref: bool,
}

impl<'n> GroupOf<'n> {
    pub fn new(name: &'n [u8]) -> GroupOf<'n> {
        GroupOf { name, st: St::Out, depth: 0, ord: 0, at: 0, same: true, found: None, backref: false }
    }

    /// The pattern's next byte.
    pub fn feed(&mut self, b: u8) {
        match self.st {
            St::Out => self.out(b),
            St::Esc => {
                self.backref |= b.is_ascii_digit();
                self.st = St::Out;
            }
            St::Paren if b == b'?' => self.st = St::Q,
            St::Q if b == b'P' => self.st = St::Qp,
            St::Q | St::Qp if b == b'<' => self.st = St::Lt,
            St::Paren | St::Q | St::Qp => self.out(b),
            St::Lt if matches!(b, b'=' | b'!' | b'>') => self.st = St::Out,
            St::Lt => {
                (self.st, self.at, self.same) = (St::Name, 0, true);
                self.name_byte(b);
            }
            St::Name if b == b'>' => {
                if self.same && self.at == self.name.len() && self.found.is_none() {
                    self.found = Some(self.ord);
                }
                self.ord += 1;
                self.st = St::Out;
            }
            St::Name => self.name_byte(b),
            St::Open if b == b'^' => self.st = St::Caret,
            St::Open | St::Caret if b == b']' => self.st = St::In,
            St::Open | St::Caret | St::In => self.class(b),
            St::InEsc => {
                self.backref |= b.is_ascii_digit();
                self.st = St::In;
            }
        }
    }

    /// Whether the pattern so far holds a backreference: a digit escaped, in a class or not (`\0` to `\9`, which
    /// regex-syntax refuses as `UnsupportedBackreference`). The R13 page §7b bans them: a rule says it in Datalog.
    pub fn backreference(&self) -> bool {
        self.backref
    }

    /// The group `name` is, by its place among the named groups, once the whole pattern is fed.
    pub fn found(&self) -> Option<u32> {
        self.found
    }

    fn out(&mut self, b: u8) {
        self.st = match b {
            b'\\' => St::Esc,
            b'[' => {
                self.depth = 1;
                St::Open
            }
            b'(' => St::Paren,
            _ => St::Out,
        };
    }

    fn class(&mut self, b: u8) {
        self.st = match b {
            b'\\' => St::InEsc,
            b'[' => {
                self.depth += 1;
                St::Open
            }
            b']' => {
                self.depth -= 1;
                if self.depth == 0 { St::Out } else { St::In }
            }
            _ => St::In,
        };
    }

    fn name_byte(&mut self, b: u8) {
        self.same &= self.name.get(self.at) == Some(&b);
        self.at += 1;
    }
}

/// Which named group of pattern `p` (its bytes) is named `name`.
pub fn group_of(p: &[u8], name: &[u8]) -> Option<u32> {
    let mut g = GroupOf::new(name);
    p.iter().for_each(|&b| g.feed(b));
    g.found()
}

// ---- the Pike VM ---------------------------------------------------------------------------------------------------

use rerail_blocks::gens::word;

/// A program's header (words): its states, its capture slots (two a group, the whole match's first), its start state,
/// the most entries a closure's stack takes, its states' first word, its group names' first word, and whether it can
/// match the empty text (then a match never ends inside a character: `search`).
pub const P_STATES: usize = 0;
pub const P_SLOTS: usize = 1;
pub const P_START: usize = 2;
pub const P_STACK: usize = 3;
pub const P_STATES_AT: usize = 4;
pub const P_NAMES_AT: usize = 5;
pub const P_EMPTY: usize = 6;
pub const P_WORDS: usize = 8;

/// A state's kinds (its first word), and its words after: `S_RANGE` a byte in `[a, b]`, then state `c`; `S_SPARSE` `a`
/// ranges at word `b`, each (first, last, next); `S_UNION` `a` alternates at word `b`, in priority order;
/// `S_CAPTURE` slot `a`, then state `b`; `S_LOOK` look `a` (`L_*`), then state `b`; `S_EMPTY` state `a`; `S_SPLIT`
/// state `a`, then state `b` (a union of two, the compile's: `rx_compile`).
pub const S_FAIL: u32 = 0;
pub const S_RANGE: u32 = 1;
pub const S_SPARSE: u32 = 2;
pub const S_UNION: u32 = 3;
pub const S_CAPTURE: u32 = 4;
pub const S_LOOK: u32 = 5;
pub const S_MATCH: u32 = 6;
pub const S_EMPTY: u32 = 7;
pub const S_SPLIT: u32 = 8;

/// The looks, as regex-automata's `Look` orders them: the text's start and end (`\A`, `\z`), a line's start and end
/// at `\n` (`(?m)^`, `(?m)$`) and at `\r\n` (`(?Rm)`), word boundaries ASCII and Unicode and their negations (`\b`,
/// `\B`), a word's start and end (`\<`, `\>`, `\b{start}`, `\b{end}`), and their halves (`\b{start-half}`, …).
pub const L_START: u32 = 0;
pub const L_END: u32 = 1;
pub const L_START_LF: u32 = 2;
pub const L_END_LF: u32 = 3;
pub const L_START_CRLF: u32 = 4;
pub const L_END_CRLF: u32 = 5;
pub const L_WORD_ASCII: u32 = 6;
pub const L_WORD_ASCII_NEGATE: u32 = 7;
pub const L_WORD_UNICODE: u32 = 8;
pub const L_WORD_UNICODE_NEGATE: u32 = 9;
pub const L_WORD_START_ASCII: u32 = 10;
pub const L_WORD_END_ASCII: u32 = 11;
pub const L_WORD_START_UNICODE: u32 = 12;
pub const L_WORD_END_UNICODE: u32 = 13;
pub const L_WORD_START_HALF_ASCII: u32 = 14;
pub const L_WORD_END_HALF_ASCII: u32 = 15;
pub const L_WORD_START_HALF_UNICODE: u32 = 16;
pub const L_WORD_END_HALF_UNICODE: u32 = 17;

/// No position: a slot no capture set.
pub const NO_POS: u32 = u32::MAX;
/// A stack entry that restores a slot (its other word the slot's old value), not one that explores a state.
const RESTORE: u32 = 1 << 31;

/// A program's words, read where they lie.
#[derive(Clone, Copy)]
struct Prog<'p> {
    b: &'p [u8],
    n: usize,
    slots: usize,
    at: usize,
}

impl<'p> Prog<'p> {
    fn of(b: &'p [u8]) -> Prog<'p> {
        let w = |i: usize| word::<u32>(b, 4 * i) as usize;
        Prog { b, n: w(P_STATES), slots: w(P_SLOTS), at: w(P_STATES_AT) }
    }

    fn w(&self, i: u32) -> u32 {
        word::<u32>(self.b, 4 * i as usize)
    }

    /// State `sid`'s four words.
    fn st(&self, sid: u32) -> [u32; 4] {
        let at = self.at + 4 * sid as usize;
        [0, 1, 2, 3].map(|k| word::<u32>(self.b, 4 * (at + k)))
    }
}

/// A program's header word `k` (`P_*`).
pub fn header(p: &[u8], k: usize) -> u32 {
    word::<u32>(p, 4 * k)
}

/// The words of the rooms `search` takes for program `p`: two thread sets (the states in order, each state's place,
/// their count) and their slots (a state's `slots` each), the stack (two words an entry), a thread's slots, and the
/// match's slots (`out_at`).
pub fn scratch_words(p: &[u8]) -> usize {
    out_at(p) + header(p, P_SLOTS) as usize
}

/// Where the match's slots lie in `search`'s scratch (`slots` words).
pub fn out_at(p: &[u8]) -> usize {
    let (n, s, k) = (header(p, P_STATES) as usize, header(p, P_SLOTS) as usize, header(p, P_STACK) as usize);
    2 * (2 * n + 1) + 2 * n * s + 2 * k + s
}

/// The rooms' places in the scratch: each set's (its states in order, then each state's place, then its count), each
/// set's slots, the stack's, and a thread's slots.
#[derive(Clone, Copy)]
struct Rooms {
    set: [usize; 2],
    slots: [usize; 2],
    stack: usize,
    cur: usize,
    n: usize,
    s: usize,
}

impl Rooms {
    fn of(p: &Prog<'_>) -> Rooms {
        let (n, s) = (p.n, p.slots);
        let set = [0, 2 * n + 1];
        let slots = [2 * (2 * n + 1), 2 * (2 * n + 1) + n * s];
        Rooms { set, slots, stack: slots[1] + n * s, cur: slots[1] + n * s + 2 * header(p.b, P_STACK) as usize, n, s }
    }

    fn len(&self, sc: &[u32], k: usize) -> usize {
        sc[self.set[k] + 2 * self.n] as usize
    }

    /// Adds state `sid` to set `k`, unless it is there: a sparse set, its places never cleared (read only where its
    /// states in order agree).
    fn insert(&self, sc: &mut [u32], k: usize, sid: u32) -> bool {
        let (dense, sparse, len) = (self.set[k], self.set[k] + self.n, self.set[k] + 2 * self.n);
        let (i, l) = (sc[sparse + sid as usize] as usize, sc[len] as usize);
        if i < l && sc[dense + i] == sid {
            return false;
        }
        sc[dense + l] = sid;
        sc[sparse + sid as usize] = l as u32;
        sc[len] = l as u32 + 1;
        true
    }
}

/// Whether a byte is ASCII's word character (`[0-9A-Za-z_]`).
fn word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// A UTF-8 sequence's length by its first byte (`None`: no first byte).
fn utf8_len(b: u8) -> Option<usize> {
    match b {
        0x00..=0x7F => Some(1),
        0xC0..=0xDF => Some(2),
        0xE0..=0xEF => Some(3),
        0xF0..=0xF7 => Some(4),
        _ => None,
    }
}

/// The character `x` starts with (`None`: empty; `Some(None)`: not one), as regex-automata's `utf8::decode`.
fn decode(x: &[u8]) -> Option<Option<char>> {
    let b = *x.first()?;
    let Some(len) = utf8_len(b).filter(|&l| l <= x.len()) else { return Some(None) };
    Some(core::str::from_utf8(&x[..len]).ok().and_then(|s| s.chars().next()))
}

/// The character `x` ends with, as regex-automata's `utf8::decode_last`: the last of its last four bytes that is no
/// continuation byte, decoded from there.
fn decode_last(x: &[u8]) -> Option<Option<char>> {
    if x.is_empty() {
        return None;
    }
    let (mut start, limit) = (x.len() - 1, x.len().saturating_sub(4));
    while start > limit && x[start] & 0xC0 == 0x80 {
        start -= 1;
    }
    decode(&x[start..])
}

/// Whether `c` is Unicode's word character (`\w`, regex-syntax's `is_word_character`: ASCII's, or `WORD`'s).
pub fn word_char(c: char) -> bool {
    let c = c as u32;
    if c < 0x80 {
        return word_byte(c as u8);
    }
    super::rx_word::WORD.binary_search_by(|&(a, b)| if c < a { core::cmp::Ordering::Greater } else if c > b { core::cmp::Ordering::Less } else { core::cmp::Ordering::Equal }).is_ok()
}

/// Whether a word character starts at `at`, and ends there (invalid UTF-8: not one).
fn word_after(x: &[u8], at: usize) -> bool {
    matches!(decode(&x[at..]), Some(Some(c)) if word_char(c))
}
fn word_before(x: &[u8], at: usize) -> bool {
    matches!(decode_last(&x[..at]), Some(Some(c)) if word_char(c))
}

/// Whether look `l` holds at position `at` of text `x` (regex-automata's `LookMatcher`, `\n` its line terminator).
pub fn look(l: u32, x: &[u8], at: usize) -> bool {
    let (n, a) = (x.len(), |i: usize| x[i]);
    let (wb, wa) = (at > 0 && word_byte(a(at - 1)), at < n && word_byte(a(at)));
    // A side that is no character (invalid UTF-8) lets no `\B` and no half hold.
    let valid_before = at == 0 || matches!(decode_last(&x[..at]), Some(Some(_)));
    let valid_after = at == n || matches!(decode(&x[at..]), Some(Some(_)));
    match l {
        L_START => at == 0,
        L_END => at == n,
        L_START_LF => at == 0 || a(at - 1) == b'\n',
        L_END_LF => at == n || a(at) == b'\n',
        L_START_CRLF => at == 0 || a(at - 1) == b'\n' || (a(at - 1) == b'\r' && (at >= n || a(at) != b'\n')),
        L_END_CRLF => at == n || a(at) == b'\r' || (a(at) == b'\n' && (at == 0 || a(at - 1) != b'\r')),
        L_WORD_ASCII => wb != wa,
        L_WORD_ASCII_NEGATE => wb == wa,
        L_WORD_UNICODE => word_before(x, at) != word_after(x, at),
        L_WORD_UNICODE_NEGATE => valid_before && valid_after && word_before(x, at) == word_after(x, at),
        L_WORD_START_ASCII => !wb && wa,
        L_WORD_END_ASCII => wb && !wa,
        L_WORD_START_UNICODE => !word_before(x, at) && word_after(x, at),
        L_WORD_END_UNICODE => word_before(x, at) && !word_after(x, at),
        L_WORD_START_HALF_ASCII => !wb,
        L_WORD_END_HALF_ASCII => !wa,
        L_WORD_START_HALF_UNICODE => valid_before && !word_before(x, at),
        L_WORD_END_HALF_UNICODE => valid_after && !word_after(x, at),
        _ => false,
    }
}

/// A search's reads: the program, its rooms in the scratch, the text (`rx.h`'s `RxVm`).
struct Vm<'a> {
    p: Prog<'a>,
    r: Rooms,
    x: &'a [u8],
}

/// The ε-closure of state `sid` at position `at` into set `k` (`PikeVM::epsilon_closure`): each state reached, in
/// priority order, once; a state that reads a byte or matches given the thread's slots as they stand there (the
/// scratch's thread slots, set by captures on the way and restored as the stack unwinds).
fn closure(v: &Vm<'_>, sc: &mut [u32], k: usize, sid: u32, at: usize, work: &core::cell::Cell<u64>) {
    let (p, r, x) = (&v.p, &v.r, v.x);
    let mut top = 0usize;
    let push = |sc: &mut [u32], top: &mut usize, a: u32, b: u32| {
        sc[r.stack + 2 * *top] = a;
        sc[r.stack + 2 * *top + 1] = b;
        *top += 1;
    };
    push(sc, &mut top, sid, 0);
    while top > 0 {
        top -= 1;
        let (a, b) = (sc[r.stack + 2 * top], sc[r.stack + 2 * top + 1]);
        if a & RESTORE != 0 {
            sc[r.cur + (a & !RESTORE) as usize] = b;
            continue;
        }
        let mut sid = a;
        loop {
            if !r.insert(sc, k, sid) {
                break;
            }
            work.set(work.get() + 1);
            let s = p.st(sid);
            match s[0] {
                S_LOOK => {
                    if !look(s[1], x, at) {
                        break;
                    }
                    sid = s[2];
                }
                S_EMPTY => sid = s[1],
                S_SPLIT => {
                    push(sc, &mut top, s[2], 0);
                    sid = s[1];
                }
                S_UNION => {
                    if s[1] == 0 {
                        break;
                    }
                    for i in (1..s[1]).rev() {
                        push(sc, &mut top, p.w(s[2] + i), 0);
                    }
                    sid = p.w(s[2]);
                }
                S_CAPTURE => {
                    if (s[1] as usize) < r.s {
                        let old = sc[r.cur + s[1] as usize];
                        push(sc, &mut top, RESTORE | s[1], old);
                        sc[r.cur + s[1] as usize] = at as u32;
                    }
                    sid = s[2];
                }
                _ => {
                    let to = r.slots[k] + sid as usize * r.s;
                    sc.copy_within(r.cur..r.cur + r.s, to);
                    break;
                }
            }
        }
    }
}

/// The state a byte state `s` goes to on byte `b`, if any.
fn step(p: &Prog<'_>, s: [u32; 4], b: u32) -> Option<u32> {
    match s[0] {
        S_RANGE if s[1] <= b && b <= s[2] => Some(s[3]),
        S_SPARSE => (0..s[1]).map(|i| s[2] + 3 * i).find(|&w| p.w(w) <= b && b <= p.w(w + 1)).map(|w| p.w(w + 2)),
        _ => None,
    }
}

/// Whether position `i` of `x` is no character's inside (regex-automata's `utf8::is_boundary`).
fn boundary(x: &[u8], i: usize) -> bool {
    x.get(i).map_or(i == x.len(), |&b| b <= 0x7F || b >= 0xC0)
}

/// The leftmost-first match of program `p` in text `x` from position `start` (anchored: there only), its slots at
/// `out_at(p)` of the scratch (`NO_POS` where a group took no part): `PikeVM::search_slots`, step for step.
/// Looks read the whole text. A program that can match the empty text reports no match ending inside a character
/// (UTF-8 mode, `util::empty::skip_splits_fwd`): anchored, none; else it searches again a byte on. `sc` is
/// `scratch_words(p)` words, never cleared; `work` counts the states visited.
pub fn search(p: &[u8], x: &[u8], start: usize, anchored: bool, sc: &mut [u32], work: &core::cell::Cell<u64>) -> bool {
    let mut from = start;
    loop {
        if !search_from(p, x, from, anchored, sc, work) {
            return false;
        }
        if header(p, P_EMPTY) == 0 || boundary(x, sc[out_at(p) + 1] as usize) {
            return true;
        }
        if anchored {
            return false;
        }
        from += 1;
    }
}

/// `search`'s one search, from `start` (`PikeVM::search_imp`).
fn search_from(p: &[u8], x: &[u8], start: usize, anchored: bool, sc: &mut [u32], work: &core::cell::Cell<u64>) -> bool {
    let out = out_at(p);
    let p = Prog::of(p);
    let r = Rooms::of(&p);
    let v = Vm { p, r, x };
    let start_id = header(p.b, P_START);
    let (mut cur, mut next) = (0usize, 1usize);
    sc[r.set[0] + 2 * r.n] = 0;
    sc[r.set[1] + 2 * r.n] = 0;
    let mut found = false;
    let mut at = start;
    while at <= x.len() {
        if r.len(sc, cur) == 0 && (found || (anchored && at > start)) {
            break;
        }
        if !found && (!anchored || at == start) {
            sc[r.cur..r.cur + r.s].fill(NO_POS);
            closure(&v, sc, cur, start_id, at, work);
        }
        // Each thread in priority order: a match ends the lower ones; a byte read starts its next state's closure from
        // the thread's slots.
        for i in 0..r.len(sc, cur) {
            let sid = sc[r.set[cur] + i];
            let s = p.st(sid);
            let from = r.slots[cur] + sid as usize * r.s;
            if s[0] == S_MATCH {
                sc.copy_within(from..from + r.s, out);
                found = true;
                break;
            }
            let Some(to) = x.get(at).and_then(|&b| step(&p, s, u32::from(b))) else { continue };
            sc.copy_within(from..from + r.s, r.cur);
            closure(&v, sc, next, to, at + 1, work);
        }
        (cur, next) = (next, cur);
        sc[r.set[next] + 2 * r.n] = 0;
        at += 1;
    }
    found
}

// ---- the functions' reads of a search (R13 T10) --------------------------------------------------------------------

/// Program `p`'s named groups: how many.
pub fn named_count(p: &[u8]) -> u32 {
    let at = header(p, P_NAMES_AT) as usize;
    word::<u32>(p, 4 * at)
}

/// The group of program `p`'s named group `k` (its place among the named, in the pattern's order).
pub fn named(p: &[u8], k: u32) -> Option<u32> {
    let at = header(p, P_NAMES_AT) as usize;
    (k < named_count(p)).then(|| word::<u32>(p, 4 * (at + 1 + k as usize)))
}

/// Group `g`'s span in the last search's slots (`sc` at `out_at(p)`): `None` past the groups, or where it took no part.
pub fn group_span(p: &[u8], sc: &[u32], g: u32) -> Option<(usize, usize)> {
    if 2 * g as usize >= header(p, P_SLOTS) as usize {
        return None;
    }
    let at = out_at(p) + 2 * g as usize;
    (sc[at] != NO_POS).then(|| (sc[at] as usize, sc[at + 1] as usize))
}

/// Where a walk over a text's matches is: the next search's start, and the last match's end (`NO_POS`: none yet).
#[derive(Clone, Copy, Debug)]
pub struct Walk {
    pub at: u32,
    pub last: u32,
}

impl Walk {
    pub const NEW: Walk = Walk { at: 0, last: NO_POS };
}

/// The next of program `p`'s matches in `x` after `w` (its slots at `out_at(p)` of `sc`): regex's iterators
/// (`find_iter`, `captures_iter`: regex-automata's `Searcher::advance`), each search from where the last match ended; an
/// empty match where the last ended is passed over by a search a byte on.
pub fn next_match(p: &[u8], x: &[u8], w: &mut Walk, sc: &mut [u32], work: &core::cell::Cell<u64>) -> bool {
    if w.at as usize > x.len() || !search(p, x, w.at as usize, false, sc, work) {
        return false;
    }
    let o = out_at(p);
    if sc[o] == sc[o + 1] && sc[o + 1] == w.last {
        w.at += 1;
        if w.at as usize > x.len() || !search(p, x, w.at as usize, false, sc, work) {
            return false;
        }
    }
    let e = sc[o + 1];
    w.at = e;
    w.last = e;
    true
}

/// A capture reference's name or number in a replacement (`$name`, `${name}`): `usize::from_str`'s number (a `+`
/// first, then digits), else a name.
fn cap_number(name: &[u8]) -> Option<u64> {
    let d = name.strip_prefix(b"+").unwrap_or(name);
    if d.is_empty() || !d.iter().all(u8::is_ascii_digit) {
        return None;
    }
    d.iter().try_fold(0u64, |v, &c| v.checked_mul(10)?.checked_add(u64::from(c - b'0')))
}

/// Replacement `rep` for the last search's match in `x`, its capture references read (`$$` a `$`; `$n`, `$name`,
/// `${…}` a group's text, nothing where it took no part or there is none): regex-automata's `interpolate::string`.
/// A name is read against pattern `pat` (`group_of`). Each piece is given to `put`.
pub fn expand(p: &[u8], pat: &[u8], x: &[u8], sc: &[u32], rep: &[u8], put: &mut dyn FnMut(&[u8])) {
    let valid = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut r = rep;
    while let Some(i) = r.iter().position(|&b| b == b'$') {
        put(&r[..i]);
        r = &r[i..];
        if r.get(1) == Some(&b'$') {
            put(b"$");
            r = &r[2..];
            continue;
        }
        // The reference's name and where the text after it starts.
        let reference = if r.get(1) == Some(&b'{') {
            r[2..].iter().position(|&b| b == b'}').map(|k| (&r[2..2 + k], 3 + k)).filter(|(n, _)| core::str::from_utf8(n).is_ok())
        } else {
            let k = r[1..].iter().take_while(|&&b| valid(b)).count();
            (k > 0).then(|| (&r[1..1 + k], 1 + k))
        };
        let Some((name, end)) = reference else {
            put(b"$");
            r = &r[1..];
            continue;
        };
        r = &r[end..];
        let g = match cap_number(name) {
            Some(n) => u32::try_from(n).ok(),
            None => group_of(pat, name).and_then(|k| named(p, k)),
        };
        if let Some((a, b)) = g.and_then(|g| group_span(p, sc, g)) {
            put(&x[a..b]);
        }
    }
    put(r);
}

/// The Unicode scalars of `x[from..to]` (a match's offsets, as `match_all` gives them).
pub fn scalars(x: &[u8], from: usize, to: usize) -> u32 {
    x[from..to].iter().filter(|&&b| (b & 0xC0) != 0x80).count() as u32
}

#[cfg(test)]
pub(crate) mod tests {
    extern crate std;
    use super::*;
    use alloc::format;
    use alloc::string::String;
    use alloc::vec;
    use alloc::vec::Vec;
    use regex_automata::nfa::thompson::{NFA, State, pikevm::PikeVM};
    use regex_automata::{Anchored, Input};

    /// `rx_word::WORD` is regex-syntax's `\w` past ASCII, as runs (`RERAIL_WRITE_RX=1` writes it again).
    #[test]
    fn the_word_table_is_regex_syntaxs() {
        let mut runs: Vec<(u32, u32)> = Vec::new();
        for c in (0x80..=0x10_FFFFu32).filter_map(char::from_u32) {
            if !regex_syntax::is_word_character(c) {
                continue;
            }
            match runs.last_mut() {
                Some(r) if r.1 + 1 == c as u32 || (r.1 + 1..c as u32).all(|x| char::from_u32(x).is_none()) => r.1 = c as u32,
                _ => runs.push((c as u32, c as u32)),
            }
        }
        let mut out = String::from(
            "//! Unicode's word characters past ASCII (`\\w`): regex-syntax 0.8.12's `is_word_character`, the one regex 1.13.1's\n\
             //! Unicode word boundaries read, as runs. Generated by `functions::rx::tests::the_word_table_is_regex_syntaxs`\n\
             //! (`RERAIL_WRITE_RX=1` writes it again). Never edit it by hand.\n",
        );
        out += &format!("\npub const WORD: [(u32, u32); {}] = [\n", runs.len());
        for ch in runs.chunks(8) {
            out += &format!("    {}\n", ch.iter().map(|r| format!("({:#x}, {:#x}),", r.0, r.1)).collect::<Vec<_>>().join(" "));
        }
        out += "];\n";
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/functions/rx_word.rs");
        if std::env::var_os("RERAIL_WRITE_RX").is_some() {
            std::fs::write(path, &out).expect("rx_word.rs written");
        }
        assert_eq!(std::fs::read_to_string(path).expect("rx_word.rs"), out, "RERAIL_WRITE_RX=1 writes it again");
        for c in (0..=0x10_FFFFu32).filter_map(char::from_u32) {
            assert_eq!(word_char(c), regex_syntax::is_word_character(c), "{c:?}");
        }
    }

    /// Program words of regex-automata's Thompson NFA for `pattern` (as regex 1.13.1 builds it): the oracle's form, a
    /// test's stand-in for T9's compile.
    pub(crate) fn program_of(nfa: &NFA) -> Vec<u8> {
        let states = nfa.states();
        let base = P_WORDS + 4 * states.len();
        let mut words = vec![0u32; base];
        let mut lists: Vec<u32> = Vec::new();
        let mut stack = 1u32;
        for (i, st) in states.iter().enumerate() {
            let at = (base + lists.len()) as u32;
            let w = match st {
                State::ByteRange { trans } => [S_RANGE, u32::from(trans.start), u32::from(trans.end), trans.next.as_u32()],
                State::Sparse(sp) => {
                    sp.transitions.iter().for_each(|t| lists.extend([u32::from(t.start), u32::from(t.end), t.next.as_u32()]));
                    [S_SPARSE, sp.transitions.len() as u32, at, 0]
                }
                State::Dense(d) => {
                    let mut runs: Vec<(u32, u32, u32)> = Vec::new();
                    for (b, n) in d.transitions.iter().enumerate() {
                        let (b, n) = (b as u32, n.as_u32());
                        match runs.last_mut() {
                            Some(r) if r.2 == n && r.1 + 1 == b => r.1 = b,
                            _ => runs.push((b, b, n)),
                        }
                    }
                    let runs: Vec<_> = runs.into_iter().filter(|r| r.2 != 0).collect();
                    runs.iter().for_each(|r| lists.extend([r.0, r.1, r.2]));
                    [S_SPARSE, runs.len() as u32, at, 0]
                }
                State::Look { look, next } => [S_LOOK, look.as_repr().trailing_zeros(), next.as_u32(), 0],
                State::Union { alternates } => {
                    lists.extend(alternates.iter().map(|s| s.as_u32()));
                    stack += alternates.len() as u32;
                    [S_UNION, alternates.len() as u32, at, 0]
                }
                State::BinaryUnion { alt1, alt2 } => {
                    lists.extend([alt1.as_u32(), alt2.as_u32()]);
                    stack += 2;
                    [S_UNION, 2, at, 0]
                }
                State::Capture { next, slot, .. } => {
                    stack += 1;
                    [S_CAPTURE, slot.as_u32(), next.as_u32(), 0]
                }
                State::Fail => [S_FAIL, 0, 0, 0],
                State::Match { .. } => [S_MATCH, 0, 0, 0],
            };
            words[P_WORDS + 4 * i..P_WORDS + 4 * i + 4].copy_from_slice(&w);
        }
        let head = [states.len() as u32, nfa.group_info().slot_len() as u32, nfa.start_anchored().as_u32(), stack, P_WORDS as u32, 0, u32::from(nfa.has_empty()), 0];
        words[..P_WORDS].copy_from_slice(&head);
        words.extend(lists);
        words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }

    /// Program `p` against regex-automata's PikeVM over text `x`: every start, anchored and not, every slot. The
    /// states the VM visits, at most.
    fn against(pattern: &str, nfa: &NFA, p: &[u8], x: &[u8]) -> u64 {
        let vm = PikeVM::new_from_nfa(nfa.clone()).expect("a PikeVM");
        let mut cache = vm.create_cache();
        let s = header(p, P_SLOTS) as usize;
        let mut sc = vec![0x5A5A_5A5Au32; scratch_words(p)];
        let mut want = vec![None; s];
        let out = out_at(p);
        let mut most = 0;
        for start in 0..=x.len() {
            for anchored in [false, true] {
                let input = Input::new(x).span(start..x.len()).anchored(if anchored { Anchored::Yes } else { Anchored::No });
                let hit = vm.search_slots(&mut cache, &input, &mut want).is_some();
                let work = core::cell::Cell::new(0);
                let found = search(p, x, start, anchored, &mut sc, &work);
                let got = &sc[out..out + s];
                most = most.max(work.get());
                assert_eq!(found, hit, "{pattern:?} over {x:?} from {start}, anchored {anchored}");
                if hit {
                    let want: Vec<u32> = want.iter().map(|w| w.map_or(NO_POS, |v| v.get() as u32)).collect();
                    assert_eq!(got, want, "{pattern:?} over {x:?} from {start}, anchored {anchored}");
                }
            }
        }
        most
    }

    /// Each construct and look against regex-automata's PikeVM: alternation's priority, greedy and lazy repeats,
    /// groups that take no part, classes, Unicode, case folding, empty matches (never inside a character), the text's
    /// and a line's ends (LF and CRLF), word boundaries ASCII and Unicode, a word's start and end and their halves,
    /// and text that is not UTF-8. The work a search stays within the text's bytes × the states (× 2: a closure's
    /// state at a position and its seed's).
    #[test]
    fn the_vm_is_regex_automatas_pike_vm() {
        let patterns = [
            "a|ab", "ab|a", "(a+)(b*)", "(a+?)(b*?)", "(?<x>a)|(?<y>b)", "(a)?b", "((a)|(b))+", "x*", "(?:)", "a{2,3}",
            "[a-cé]+", r"\d+\.\d*", r"(?i)straße", r"\w+", r"\pL+", r"\s*", "é?", "^", "$", r"\A(a)", r"(a)\z",
            r"(?m)^\w+$", r"(?Rm)^x$", r"\bfoo\b", r"\Boo\B", r"(?-u)\b\w+\b", r"(?-u:\B)", r"\<a", r"a\>",
            r"\b{start-half}x", r"x\b{end-half}", r"(?-u:\b{start-half})x", r"x(?-u:\b{end-half})", r"(?s).", ".",
            r#""(?<k>[a-z_]+)": (?<v>-?[0-9]+|null)"#,
        ];
        let texts: [&[u8]; 9] = [
            b"", b"ab aab abb", "été straSSE Straße".as_bytes(), "foo boo\r\nx\nfooé\n".as_bytes(), b"12.5 3. x_y",
            "\u{2603}a\u{2603}".as_bytes(), b"\xff\xfe a \xe2\x98", br#"{"jobs": 4, "depth": null}"#, b"x\r\nx\rx\n",
        ];
        for pat in patterns {
            let nfa = NFA::new(pat).expect("a regex");
            let p = program_of(&nfa);
            for x in texts {
                let most = against(pat, &nfa, &p, x);
                assert!(most <= 2 * (x.len() as u64 + 1) * u64::from(header(&p, P_STATES)), "{pat:?}: {most}");
            }
        }
    }

    /// The regex literals the corpus's rules pass to `match`, `match_all`, `match_group` and the `@rx*`, `@replace_all`
    /// and `@count_matches` calls (every `.rerail` file under `docs` and `packs`), each once, as their values.
    pub(crate) fn corpus_patterns() -> Vec<String> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let mut files = Vec::new();
        let mut dirs = vec![root.join("docs"), root.join("packs")];
        while let Some(d) = dirs.pop() {
            for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                let path = e.path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|x| x == "rerail") {
                    files.push(path);
                }
            }
        }
        let calls = ["match(", "match_all(", "match_group(", "@rx(", "@rx_matches(", "@rx_replace(", "@replace_all(", "@rx_extract(", "@count_matches(", "@rx_group("];
        let mut out = std::collections::BTreeSet::new();
        for f in files {
            let Ok(text) = std::fs::read_to_string(&f) else { continue };
            for call in calls {
                for (i, _) in text.match_indices(call) {
                    let prev = text[..i].chars().next_back();
                    if !call.starts_with('@') && prev.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '@') {
                        continue;
                    }
                    let rest = text[i + call.len()..].trim_start();
                    let Some(body) = rest.strip_prefix('"') else { continue };
                    let mut end = None;
                    let mut esc = false;
                    for (k, c) in body.char_indices() {
                        match (esc, c) {
                            (true, _) => esc = false,
                            (false, '\\') => esc = true,
                            (false, '"') => {
                                end = Some(k);
                                break;
                            }
                            _ => {}
                        }
                    }
                    let Some(end) = end else { continue };
                    let mut v = String::new();
                    if rerail_rr_syntax::syntax::unescape_each(&body[..end], |c| v.push(c)).is_ok() {
                        out.insert(v);
                    }
                }
            }
        }
        out.into_iter().collect()
    }

    /// Every regex literal of the corpus that regex compiles (`corpus_patterns`), against regex-automata's PikeVM:
    /// unanchored and anchored from the text's start, over the pattern's own text, a line of code and a JSON object.
    #[test]
    fn the_vm_is_regex_automatas_over_the_corpus() {
        let pats = corpus_patterns();
        assert!(pats.len() > 2000, "the corpus's patterns: {}", pats.len());
        let (mut ran, mut refused) = (0, 0);
        for pat in &pats {
            let Ok(nfa) = NFA::new(pat) else {
                refused += 1;
                continue;
            };
            let p = program_of(&nfa);
            let vm = PikeVM::new_from_nfa(nfa.clone()).expect("a PikeVM");
            let mut cache = vm.create_cache();
            let s = header(&p, P_SLOTS) as usize;
            let mut sc = vec![0x5A5A_5A5Au32; scratch_words(&p)];
            let mut want = vec![None; s];
            let out = out_at(&p);
            let texts: [&[u8]; 3] = [pat.as_bytes(), b"def foo(x): return x  # noqa: E501, SEC12\n", "{\"jobs\": 4, \"name\": \"\u{e9}t\u{e9}\"}".as_bytes()];
            for x in texts {
                for anchored in [false, true] {
                    let input = Input::new(x).anchored(if anchored { Anchored::Yes } else { Anchored::No });
                    let hit = vm.search_slots(&mut cache, &input, &mut want).is_some();
                    let found = search(&p, x, 0, anchored, &mut sc, &core::cell::Cell::new(0));
                    let got = &sc[out..out + s];
                    assert_eq!(found, hit, "{pat:?} over {x:?}, anchored {anchored}");
                    if hit {
                        let want: Vec<u32> = want.iter().map(|w| w.map_or(NO_POS, |v| v.get() as u32)).collect();
                        assert_eq!(got, want, "{pat:?} over {x:?}, anchored {anchored}");
                    }
                }
            }
            ran += 1;
        }
        std::eprintln!("{ran} patterns run, {refused} regex refuses");
    }

    /// Named groups in the order they open, `(?<n>` and `(?P<n>` alike; none in a class, past an escape, or in a
    /// look-behind; unnamed groups not counted.
    #[test]
    fn a_name_is_its_groups_place_among_the_named() {
        let p = br#""(?<k>[a-z_]+)": (?P<v>-?[0-9]+|null)"#;
        assert_eq!((group_of(p, b"k"), group_of(p, b"v"), group_of(p, b"x")), (Some(0), Some(1), None));
        let p = br"(a)(?:b)(?<x>c)\(?<y>d)[(?<z>e)](?<w>f)";
        assert_eq!((group_of(p, b"x"), group_of(p, b"y"), group_of(p, b"z"), group_of(p, b"w")), (Some(0), None, None, Some(1)));
        let p = br"[]a(?<q>][^](?<r>)][[:alpha:](?<s>)](?<t>u)(?<=v)(?<!w)(?<ab>c)";
        assert_eq!((group_of(p, b"q"), group_of(p, b"t"), group_of(p, b"ab"), group_of(p, b"a")), (None, Some(0), Some(1), None));
        assert_eq!(group_of(br"(?i)(?<n>x)(?P<nn>y)", b"nn"), Some(1));
    }
}
