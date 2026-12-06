//! npm's version ranges (node-semver 7's grammar, `loose` and `includePrerelease` off): `valid` (`validRange`) and
//! `subset`. The one definition: the main engine's `semver::Range` calls it too.
//!
//! A range is alternatives apart by `||`; an alternative is ANY when empty, else `X - Y`, else tokens apart by
//! whitespace, each a bound or a short-hand for two:
//!
//! ```text
//! token   ::= op? 'v'? partial         op ::= '<' | '<=' | '>' | '>=' | '=' | '~' | '~>' | '^'
//! partial ::= xr ('.' xr ('.' xr ('-' pre)?)?)? ('+' build)?
//! xr      ::= 'x' | 'X' | '*' | '0' | [1-9][0-9]*
//! ```
//!
//! An operator alone is joined to the token after it (`>= 1.2.3`). Numbers stop at `Number.MAX_SAFE_INTEGER`, a
//! version's text at 256 bytes. A text outside the grammar does not parse, where node-semver's regex rewrites take
//! some by accident (`1.2.3*`, `~ > 1.2`); `rerail_lang`'s `semver` tests list each such case of node-semver's.
//!
//! `subset` is node-semver's `simpleSubset` over each pair of alternatives, each read anew from the text: no
//! comparator list is made.

use core::cell::Cell;
use core::cmp::Ordering;

/// `MAX_LENGTH`: the longest version text.
const MAX_LENGTH: usize = 256;
/// `Number.MAX_SAFE_INTEGER`.
const MAX_SAFE: u64 = (1 << 53) - 1;

const EQ: u8 = 0;
const GT: u8 = 1;
const GTE: u8 = 2;
const LT: u8 = 3;
const LTE: u8 = 4;
const TILDE: u8 = 5;
const CARET: u8 = 6;

/// JS `\s` at `t[i]`: its length in UTF-8, else 0 (U+FEFF is one; U+0085 is not).
fn ws_len(t: &[u8], i: usize) -> usize {
    let at = |k: usize| t.get(i + k).copied().unwrap_or(0);
    match t[i] {
        b'\t'..=b'\r' | b' ' => 1,
        0xc2 if at(1) == 0xa0 => 2,
        0xe1 if at(1) == 0x9a && at(2) == 0x80 => 3,
        0xe2 if at(1) == 0x80 && matches!(at(2), 0x80..=0x8a | 0xa8 | 0xa9 | 0xaf) => 3,
        0xe2 if at(1) == 0x81 && at(2) == 0x9f => 3,
        0xe3 if at(1) == 0x80 && at(2) == 0x80 => 3,
        0xef if at(1) == 0xbb && at(2) == 0xbf => 3,
        _ => 0,
    }
}

fn id_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'-'
}

/// A range's text, and the bytes read of it (which the tests hold to `subset`'s bounds).
#[derive(Clone, Copy)]
struct Src<'a> {
    t: &'a [u8],
    reads: &'a Cell<u64>,
}

impl<'a> Src<'a> {
    fn at(&self, i: usize) -> u8 {
        self.reads.set(self.reads.get() + 1);
        self.t[i]
    }

    /// The end of the whitespace from `i`, before `hi`.
    fn skip_ws(&self, mut i: usize, hi: usize) -> usize {
        while i < hi && ws_len(self.t, i) > 0 {
            self.reads.set(self.reads.get() + 1);
            i += ws_len(self.t, i);
        }
        i
    }

    /// The end of the token (no whitespace) from `i`, before `hi`.
    fn token_end(&self, mut i: usize, hi: usize) -> usize {
        while i < hi && ws_len(self.t, i) == 0 {
            self.reads.set(self.reads.get() + 1);
            i += 1;
        }
        i
    }

    /// The alternative from `at`: its bytes `[lo, hi)`, trimmed, and where the next starts (past the text's end for
    /// the last).
    fn alt(&self, at: usize) -> (usize, usize, usize) {
        let mut e = at;
        while e < self.t.len() && !(self.at(e) == b'|' && e + 1 < self.t.len() && self.at(e + 1) == b'|') {
            e += 1;
        }
        let lo = self.skip_ws(at, e);
        let (mut hi, mut i) = (lo, lo);
        while i < e {
            let j = self.token_end(i, e);
            if j > i {
                hi = j;
            }
            i = self.skip_ws(j, e);
        }
        (lo, hi, e + 2)
    }
}

// ---- Versions and comparators --------------------------------------------------------------------------------------

/// A version's number: its value (`MAX_SAFE + 1` for any past it) and its length in digits.
#[derive(Clone, Copy)]
struct Num {
    v: u64,
    len: usize,
}

const ZERO: Num = Num { v: 0, len: 1 };

impl Num {
    /// JS `+n + 1`.
    fn succ(self) -> Num {
        let v = (self.v + 1).min(MAX_SAFE + 1);
        let (mut len, mut x) = (1, v);
        while x >= 10 {
            x /= 10;
            len += 1;
        }
        Num { v, len }
    }
}

/// A prerelease: none, the `0` a short-hand puts (`<2.0.0-0`), or the text's identifiers.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pre<'a> {
    No,
    Zero,
    At(&'a [u8]),
}

impl<'a> Pre<'a> {
    fn text(self) -> &'a [u8] {
        match self {
            Pre::No => b"",
            Pre::Zero => b"0",
            Pre::At(s) => s,
        }
    }
}

#[derive(Clone, Copy)]
struct Ver<'a> {
    n: [u64; 3],
    pre: Pre<'a>,
}

#[derive(Clone, Copy)]
struct Cmp<'a> {
    op: u8,
    ver: Ver<'a>,
}

/// `>=0.0.0`, which stands for ANY in `subset`.
const MINIMUM: Cmp<'static> = Cmp { op: GTE, ver: Ver { n: [0; 3], pre: Pre::No } };
/// `<0.0.0-0`, the null set.
const NULL: Cmp<'static> = Cmp { op: LT, ver: Ver { n: [0; 3], pre: Pre::Zero } };

/// A token's comparators: at most two; `ok` false for a token outside the grammar.
#[derive(Clone, Copy)]
struct Cmps<'a> {
    c: [Cmp<'a>; 2],
    n: usize,
    ok: bool,
}

impl<'a> Cmps<'a> {
    fn new() -> Self {
        Cmps { c: [MINIMUM; 2], n: 0, ok: true }
    }

    /// A comparator added (`v`: its version written with a `v`): none for `>=0.0.0`, which is ANY; a failure for a
    /// number past `MAX_SAFE` or a version text past `MAX_LENGTH`.
    fn put(&mut self, op: u8, n: [Num; 3], pre: Pre<'a>, v: bool) {
        if op == GTE && !v && pre == Pre::No && n.iter().all(|x| x.v == 0) {
            return;
        }
        let pre_len = if pre == Pre::No { 0 } else { 1 + pre.text().len() };
        if n.iter().any(|x| x.v > MAX_SAFE) || usize::from(v) + n[0].len + n[1].len + n[2].len + 2 + pre_len > MAX_LENGTH {
            self.ok = false;
            return;
        }
        self.c[self.n] = Cmp { op, ver: Ver { n: [n[0].v, n[1].v, n[2].v], pre } };
        self.n += 1;
    }
}

/// A partial version: up to three parts (`None`: missing, `x`, `X` or `*`), its prerelease, and whether it was
/// written with a `v`.
#[derive(Clone, Copy)]
struct Partial<'a> {
    p: [Option<Num>; 3],
    pre: Pre<'a>,
    v: bool,
}

/// `'v'? partial` over the whole of `[i, hi)`.
fn partial<'a>(s: &Src<'a>, mut i: usize, hi: usize) -> Option<Partial<'a>> {
    let mut out = Partial { p: [None; 3], pre: Pre::No, v: false };
    if i < hi && s.at(i) == b'v' {
        out.v = true;
        i += 1;
    }
    for k in 0..3 {
        if k > 0 {
            if i >= hi || s.at(i) != b'.' {
                break;
            }
            i += 1;
        }
        out.p[k] = match if i < hi { s.at(i) } else { 0 } {
            b'x' | b'X' | b'*' => {
                i += 1;
                None
            }
            b'0'..=b'9' => {
                let a = i;
                let mut n = Num { v: 0, len: 0 };
                while i < hi && s.at(i).is_ascii_digit() {
                    n = Num { v: (n.v * 10 + u64::from(s.at(i) - b'0')).min(MAX_SAFE + 1), len: n.len + 1 };
                    i += 1;
                }
                if n.len > 1 && s.at(a) == b'0' {
                    return None;
                }
                Some(n)
            }
            _ => return None,
        };
        if k == 2 && i < hi && s.at(i) == b'-' {
            let a = i + 1;
            i = ids(s, a, hi, true)?;
            out.pre = Pre::At(&s.t[a..i]);
        }
    }
    if i < hi && s.at(i) == b'+' {
        i = ids(s, i + 1, hi, false)?;
    }
    (i == hi).then_some(out)
}

/// Identifiers `[0-9A-Za-z-]+` apart by dots from `i` (a prerelease's: an all-digit one without a leading zero): their
/// end, at a byte that is not one of theirs.
fn ids(s: &Src<'_>, mut i: usize, hi: usize, pre: bool) -> Option<usize> {
    loop {
        let (a, mut digits) = (i, true);
        while i < hi && id_byte(s.at(i)) {
            digits &= s.at(i).is_ascii_digit();
            i += 1;
        }
        if i == a || (pre && digits && i - a > 1 && s.at(a) == b'0') {
            return None;
        }
        if i >= hi || s.at(i) != b'.' {
            return Some(i);
        }
        i += 1;
    }
}

/// The operator a token starts with, and where its version starts.
fn op(s: &Src<'_>, i: usize, hi: usize) -> (u8, usize) {
    let c = |k: usize| if i + k < hi { s.at(i + k) } else { 0 };
    match (c(0), c(1)) {
        (b'^', _) => (CARET, i + 1),
        (b'~', b'>') => (TILDE, i + 2),
        (b'~', _) => (TILDE, i + 1),
        (b'<', b'=') => (LTE, i + 2),
        (b'>', b'=') => (GTE, i + 2),
        (b'<', _) => (LT, i + 1),
        (b'>', _) => (GT, i + 1),
        (b'=', _) => (EQ, i + 1),
        _ => (EQ, i),
    }
}

/// A token's comparators: `op` over the partial version `p`.
fn token<'a>(op: u8, p: &Partial<'a>, out: &mut Cmps<'a>) {
    let [maj, min, pat] = p.p;
    let no = Pre::No;
    match op {
        CARET => {
            // Up to the bump of its first nonzero part.
            let Some(maj) = maj else { return };
            let Some(min) = min else {
                out.put(GTE, [maj, ZERO, ZERO], no, false);
                return out.put(LT, [maj.succ(), ZERO, ZERO], Pre::Zero, false);
            };
            let Some(pat) = pat else {
                out.put(GTE, [maj, min, ZERO], no, false);
                let up = if maj.v == 0 { [maj, min.succ(), ZERO] } else { [maj.succ(), ZERO, ZERO] };
                return out.put(LT, up, Pre::Zero, false);
            };
            out.put(GTE, [maj, min, pat], p.pre, false);
            let up = if maj.v != 0 {
                [maj.succ(), ZERO, ZERO]
            } else if min.v != 0 {
                [maj, min.succ(), ZERO]
            } else {
                [maj, min, pat.succ()]
            };
            out.put(LT, up, Pre::Zero, false);
        }
        TILDE => {
            // Up to the next minor (the next major without one).
            let Some(maj) = maj else { return };
            let Some(min) = min else {
                out.put(GTE, [maj, ZERO, ZERO], no, false);
                return out.put(LT, [maj.succ(), ZERO, ZERO], Pre::Zero, false);
            };
            match pat {
                None => out.put(GTE, [maj, min, ZERO], no, false),
                Some(pat) => out.put(GTE, [maj, min, pat], p.pre, false),
            }
            out.put(LT, [maj, min.succ(), ZERO], Pre::Zero, false);
        }
        _ => match (maj, min, pat) {
            (Some(a), Some(b), Some(c)) => out.put(op, [a, b, c], p.pre, p.v),
            // `x.1`, `1.x.2`: no version.
            (None, Some(_), _) | (_, None, Some(_)) => out.ok = false,
            // `*`: ANY; nothing is past or before it.
            (None, ..) => {
                if op == GT || op == LT {
                    out.put(LT, [ZERO; 3], Pre::Zero, false);
                }
            }
            (Some(a), None, _) => match op {
                EQ => {
                    out.put(GTE, [a, ZERO, ZERO], no, false);
                    out.put(LT, [a.succ(), ZERO, ZERO], Pre::Zero, false);
                }
                GT => out.put(GTE, [a.succ(), ZERO, ZERO], no, false),
                LTE => out.put(LT, [a.succ(), ZERO, ZERO], Pre::Zero, false),
                LT => out.put(LT, [a, ZERO, ZERO], Pre::Zero, false),
                _ => out.put(GTE, [a, ZERO, ZERO], no, false),
            },
            (Some(a), Some(b), None) => match op {
                EQ => {
                    out.put(GTE, [a, b, ZERO], no, false);
                    out.put(LT, [a, b.succ(), ZERO], Pre::Zero, false);
                }
                GT => out.put(GTE, [a, b.succ(), ZERO], no, false),
                LTE => out.put(LT, [a, b.succ(), ZERO], Pre::Zero, false),
                LT => out.put(LT, [a, b, ZERO], Pre::Zero, false),
                _ => out.put(GTE, [a, b, ZERO], no, false),
            },
        },
    }
}

/// `X - Y` as the whole alternative `[lo, hi)`, if it is one: from `X` (a partial one's first version) up to `Y` (a
/// partial one's next, not taken).
fn hyphen<'a>(s: &Src<'a>, lo: usize, hi: usize) -> Option<Cmps<'a>> {
    let xe = s.token_end(lo, hi);
    let m = s.skip_ws(xe, hi);
    let me = s.token_end(m, hi);
    let y0 = s.skip_ws(me, hi);
    if m == xe || me != m + 1 || s.at(m) != b'-' || y0 == me || s.token_end(y0, hi) != hi {
        return None;
    }
    let mut out = Cmps::new();
    let (Some(x), Some(y)) = (partial(s, lo, xe), partial(s, y0, hi)) else {
        out.ok = false;
        return Some(out);
    };
    match x.p {
        [None, ..] => {}
        [Some(a), None, _] => out.put(GTE, [a, ZERO, ZERO], Pre::No, false),
        [Some(a), Some(b), None] => out.put(GTE, [a, b, ZERO], Pre::No, false),
        [Some(a), Some(b), Some(c)] => out.put(GTE, [a, b, c], x.pre, x.v),
    }
    match y.p {
        [None, ..] => {}
        [Some(a), None, _] => out.put(LT, [a.succ(), ZERO, ZERO], Pre::Zero, false),
        [Some(a), Some(b), None] => out.put(LT, [a, b.succ(), ZERO], Pre::Zero, false),
        [Some(a), Some(b), Some(c)] => out.put(LTE, [a, b, c], y.pre, y.v),
    }
    Some(out)
}

// ---- An alternative's comparators ----------------------------------------------------------------------------------

/// An alternative's comparators, read one at a time: `Err` where it is outside the grammar.
struct Reader<'a> {
    s: Src<'a>,
    i: usize,
    hi: usize,
    buf: Cmps<'a>,
    k: usize,
}

impl<'a> Reader<'a> {
    fn new(s: Src<'a>, lo: usize, hi: usize) -> Self {
        match hyphen(&s, lo, hi) {
            Some(h) => Reader { s, i: hi, hi, buf: h, k: 0 },
            None => Reader { s, i: lo, hi, buf: Cmps::new(), k: 0 },
        }
    }

    fn next(&mut self) -> Option<Result<Cmp<'a>, ()>> {
        loop {
            if !self.buf.ok {
                (self.buf.ok, self.buf.n, self.i) = (true, 0, self.hi);
                return Some(Err(()));
            }
            if self.k < self.buf.n {
                self.k += 1;
                return Some(Ok(self.buf.c[self.k - 1]));
            }
            if self.i >= self.hi {
                return None;
            }
            // A token; an operator alone takes the next one as its version.
            let (s, hi) = (self.s, self.hi);
            let mut e = s.token_end(self.i, hi);
            let (op, mut v) = op(&s, self.i, e);
            if v == e && e < hi {
                v = s.skip_ws(e, hi);
                e = s.token_end(v, hi);
            }
            let mut out = Cmps::new();
            match partial(&s, v, e) {
                Some(p) if v < e => token(op, &p, &mut out),
                _ => out.ok = false,
            }
            (self.buf, self.k, self.i) = (out, 0, s.skip_ws(e, hi));
        }
    }
}

/// An alternative as `subset` takes it: whether it parses, whether it is the null set (a `<0.0.0-0` among its
/// comparators, which then stands alone), and whether it is ANY (no comparators).
#[derive(Clone, Copy)]
struct Sum {
    ok: bool,
    null: bool,
    any: bool,
}

fn summary(s: Src<'_>, lo: usize, hi: usize) -> Sum {
    let mut r = Reader::new(s, lo, hi);
    let mut out = Sum { ok: true, null: false, any: true };
    while let Some(c) = r.next() {
        let Ok(c) = c else { return Sum { ok: false, ..out } };
        out.any = false;
        out.null |= c.op == LT && c.ver.n == [0; 3] && c.ver.pre.text() == b"0";
    }
    out
}

/// An alternative's comparators as `subset` reads them: the null set alone, `>=0.0.0` for ANY.
enum Each<'a> {
    One(Option<Cmp<'a>>),
    All(Reader<'a>),
}

impl<'a> Each<'a> {
    fn next(&mut self) -> Option<Cmp<'a>> {
        match self {
            Each::One(c) => c.take(),
            Each::All(r) => r.next().and_then(Result::ok),
        }
    }
}

// ---- Order ---------------------------------------------------------------------------------------------------------

/// `SemVer.compare`.
fn compare(a: &Ver<'_>, b: &Ver<'_>) -> Ordering {
    a.n.cmp(&b.n).then_with(|| compare_pre(a.pre.text(), b.pre.text()))
}

/// `SemVer.comparePre`: no prerelease ranks above any; identifiers in turn, numbers (as JS numbers) below the rest,
/// which compare as text.
fn compare_pre(a: &[u8], b: &[u8]) -> Ordering {
    match (a.is_empty(), b.is_empty()) {
        (false, true) => return Ordering::Less,
        (true, false) => return Ordering::Greater,
        (true, true) => return Ordering::Equal,
        (false, false) => {}
    }
    let (mut ia, mut ib) = (a.split(|&c| c == b'.'), b.split(|&c| c == b'.'));
    loop {
        let (x, y) = match (ia.next(), ib.next()) {
            (None, None) => return Ordering::Equal,
            (Some(_), None) => return Ordering::Greater,
            (None, Some(_)) => return Ordering::Less,
            (Some(x), Some(y)) if x == y => continue,
            (Some(x), Some(y)) => (x, y),
        };
        let num = |s: &[u8]| s.iter().all(u8::is_ascii_digit);
        return match (num(x), num(y)) {
            (true, true) => {
                let f = |s: &[u8]| core::str::from_utf8(s).ok().and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);
                f(x).partial_cmp(&f(y)).unwrap_or(Ordering::Equal)
            }
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => x.cmp(y),
        };
    }
}

/// `Comparator.test(version)`: the operator alone.
fn test(c: &Cmp<'_>, v: &Ver<'_>) -> bool {
    let o = compare(v, &c.ver);
    match c.op {
        EQ => o.is_eq(),
        GT => o.is_gt(),
        GTE => o.is_ge(),
        LT => o.is_lt(),
        _ => o.is_le(),
    }
}

/// `satisfies(v, c)`: `c` alone (ANY for `>=0.0.0`), and a prerelease `v` only beside a prerelease of its tuple.
fn satisfies(v: &Ver<'_>, c: &Cmp<'_>) -> bool {
    let pre = v.pre != Pre::No;
    if c.op == GTE && c.ver.n == [0; 3] && c.ver.pre == Pre::No {
        return !pre;
    }
    test(c, v) && (!pre || (c.ver.pre != Pre::No && c.ver.n == v.n))
}

/// Whether `b` is the tighter of two lower bounds (`low`) or two upper ones: `>` over `>=` on a tie, `<` over `<=`.
fn tighter(a: &Cmp<'_>, b: &Cmp<'_>, low: bool) -> bool {
    match (compare(&a.ver, &b.ver), low) {
        (Ordering::Equal, true) => b.op == GT && a.op == GTE,
        (Ordering::Equal, false) => b.op == LT && a.op == LTE,
        (o, true) => o.is_lt(),
        (o, false) => o.is_gt(),
    }
}

// ---- `subset` ------------------------------------------------------------------------------------------------------

/// An alternative: its text's bytes `[lo, hi)` and its summary.
#[derive(Clone, Copy)]
struct Alt<'a> {
    s: Src<'a>,
    lo: usize,
    hi: usize,
    sum: Sum,
}

impl<'a> Alt<'a> {
    fn each(&self) -> Each<'a> {
        match (self.sum.null, self.sum.any) {
            (true, _) => Each::One(Some(NULL)),
            (_, true) => Each::One(Some(MINIMUM)),
            _ => Each::All(Reader::new(self.s, self.lo, self.hi)),
        }
    }

    /// Whether `o` has the same tokens, their build metadata aside (node-semver's parse cache gives two such one
    /// comparator list, which `simpleSubset` then finds the same).
    fn same(&self, o: &Alt<'_>) -> bool {
        fn version(t: &[u8]) -> &[u8] {
            t.iter().position(|&c| c == b'+').map_or(t, |k| &t[..k])
        }
        let (mut i, mut j) = (self.lo, o.lo);
        loop {
            let (e, f) = (self.s.token_end(i, self.hi), o.s.token_end(j, o.hi));
            if version(&self.s.t[i..e]) != version(&o.s.t[j..f]) {
                return false;
            }
            if e == self.hi || f == o.hi {
                return e == self.hi && f == o.hi;
            }
            (i, j) = (self.s.skip_ws(e, self.hi), o.s.skip_ws(f, o.hi));
        }
    }
}

/// `simpleSubset(sub, dom)`: `None` where `sub` holds no version.
fn simple_subset(sub: &Alt<'_>, dom: &Alt<'_>) -> Option<bool> {
    if (!sub.sum.null && !dom.sum.null && sub.same(dom)) || (sub.sum.any && dom.sum.any) {
        return Some(true);
    }
    let (mut eq, mut gt, mut lt): (Option<Ver<'_>>, Option<Cmp<'_>>, Option<Cmp<'_>>) = (None, None, None);
    let mut each = sub.each();
    while let Some(c) = each.next() {
        match c.op {
            GT | GTE if gt.is_none_or(|g| tighter(&g, &c, true)) => gt = Some(c),
            LT | LTE if lt.is_none_or(|l| tighter(&l, &c, false)) => lt = Some(c),
            // A second `=` of another version.
            EQ => match eq {
                Some(e) if e.n != c.ver.n || e.pre.text() != c.ver.pre.text() => return None,
                _ => eq = Some(c.ver),
            },
            _ => {}
        }
    }
    let mut gtlt = None;
    if let (Some(g), Some(l)) = (gt, lt) {
        let o = compare(&g.ver, &l.ver);
        if o.is_gt() || (o.is_eq() && (g.op != GTE || l.op != LTE)) {
            return None;
        }
        gtlt = Some(o);
    }
    if let Some(e) = eq {
        if gt.is_some_and(|g| !satisfies(&e, &g)) || lt.is_some_and(|l| !satisfies(&e, &l)) {
            return None;
        }
        let mut each = dom.each();
        while let Some(c) = each.next() {
            if !satisfies(&e, &c) {
                return Some(false);
            }
        }
        return Some(true);
    }
    // A prerelease bound needs a dom comparator with a prerelease on its tuple; `<x.y.z-0` is exempt, being `<x.y.z`.
    let mut need_gt = gt.map(|g| g.ver).filter(|v| v.pre != Pre::No);
    let lt_zero = lt.is_some_and(|l| l.op == LT && l.ver.pre.text() == b"0");
    let mut need_lt = lt.map(|l| l.ver).filter(|v| v.pre != Pre::No && !lt_zero);
    let (mut has_gt, mut has_lt) = (false, false);
    let mut each = dom.each();
    while let Some(c) = each.next() {
        let (c_gt, c_lt) = (c.op == GT || c.op == GTE, c.op == LT || c.op == LTE);
        (has_gt, has_lt) = (has_gt || c_gt, has_lt || c_lt);
        let pre_of = |need: &Ver<'_>| c.ver.pre != Pre::No && c.ver.n == need.n;
        if let Some(g) = gt {
            if need_gt.as_ref().is_some_and(pre_of) {
                need_gt = None;
            }
            if (c_gt && tighter(&g, &c, true)) || (!c_gt && g.op == GTE && !test(&c, &g.ver)) {
                return Some(false);
            }
        }
        if let Some(l) = lt {
            if need_lt.as_ref().is_some_and(pre_of) {
                need_lt = None;
            }
            if (c_lt && tighter(&l, &c, false)) || (!c_lt && l.op == LTE && !test(&c, &l.ver)) {
                return Some(false);
            }
        }
        if c.op == EQ && (gt.is_some() || lt.is_some()) && gtlt != Some(Ordering::Equal) {
            return Some(false);
        }
    }
    // A one-sided sub is not inside a dom bounded on the other side.
    if (gt.is_some() && has_lt && lt.is_none()) || (lt.is_some() && has_gt && gt.is_none()) {
        return Some(false);
    }
    Some(need_gt.is_none() && need_lt.is_none())
}

/// A range's alternatives as `new Range` keeps them: all; or, of more than one, the first where all are null sets,
/// else the first ANY where more than one are not null sets, else those not null sets.
struct Range<'a> {
    s: Src<'a>,
    n: usize,
    all_null: bool,
    not_null: usize,
    first_any: usize,
}

impl<'a> Range<'a> {
    fn new(t: &'a [u8], reads: &'a Cell<u64>) -> Option<Self> {
        let mut r = Range { s: Src { t, reads }, n: 0, all_null: true, not_null: 0, first_any: usize::MAX };
        let mut at = Some(0);
        while let Some(a) = r.next(&mut at) {
            if !a.sum.ok {
                return None;
            }
            r.all_null &= a.sum.null;
            r.not_null += usize::from(!a.sum.null);
            if a.sum.any && r.first_any == usize::MAX {
                r.first_any = r.n;
            }
            r.n += 1;
        }
        Some(r)
    }

    /// The alternative at `at`, and `at` moved to the next.
    fn next(&self, at: &mut Option<usize>) -> Option<Alt<'a>> {
        let (lo, hi, next) = self.s.alt((*at)?);
        *at = (next <= self.s.t.len()).then_some(next);
        Some(Alt { s: self.s, lo, hi, sum: summary(self.s, lo, hi) })
    }

    fn keeps(&self, i: usize, a: &Alt<'_>) -> bool {
        if self.n == 1 {
            true
        } else if self.all_null {
            i == 0
        } else if self.not_null > 1 && self.first_any != usize::MAX {
            i == self.first_any
        } else {
            !a.sum.null
        }
    }
}

/// node-semver's `validRange(range)`: whether `range` parses.
pub fn valid(range: &[u8]) -> bool {
    valid_reads(range, &Cell::new(0))
}

/// `valid`, counting the bytes it reads into `reads`.
pub fn valid_reads(range: &[u8], reads: &Cell<u64>) -> bool {
    Range::new(range, reads).is_some()
}

/// node-semver's `subset(sub, dom)`: whether every version `sub` admits `dom` admits too; `None` where either does
/// not parse.
pub fn subset(sub: &[u8], dom: &[u8]) -> Option<bool> {
    subset_reads(sub, dom, &Cell::new(0))
}

/// `subset`, counting the bytes it reads into `reads`: at most a constant times |sub| + |dom| for each pair of
/// alternatives.
pub fn subset_reads(sub: &[u8], dom: &[u8], reads: &Cell<u64>) -> Option<bool> {
    let (rs, rd) = (Range::new(sub, reads)?, Range::new(dom, reads)?);
    let mut saw_non_null = false;
    let (mut i, mut at) = (0, Some(0));
    while let Some(sa) = rs.next(&mut at) {
        if rs.keeps(i, &sa) {
            let (mut j, mut bt, mut found) = (0, Some(0), false);
            while let Some(da) = rd.next(&mut bt) {
                if rd.keeps(j, &da) {
                    let r = simple_subset(&sa, &da);
                    saw_non_null |= r.is_some();
                    if r == Some(true) {
                        found = true;
                        break;
                    }
                }
                j += 1;
            }
            if !found && saw_non_null {
                return Some(false);
            }
        }
        i += 1;
    }
    Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A version's text, read.
    fn version<'a>(t: &'a [u8], reads: &'a Cell<u64>) -> Ver<'a> {
        let p = partial(&Src { t, reads }, 0, t.len()).unwrap();
        let [Some(a), Some(b), Some(c)] = p.p else { panic!("{t:?}") };
        Ver { n: [a.v, b.v, c.v], pre: p.pre }
    }

    /// `satisfies(v, c)` answers as node-semver's `satisfies(v, String(c))`: `c`'s text read as a range (`>=0.0.0`
    /// ANY, `<0.0.0-0` none), every comparator holding, and a prerelease `v` only beside a prerelease of its tuple.
    #[test]
    fn satisfies_reads_a_comparator_as_the_range_its_text_parses_to() {
        let comparators: [&[u8]; 9] =
            [b">=0.0.0", b">0.0.0", b"<0.0.0-0", b"1.2.3", b"1.2.3-beta.1", b">=1.2.3-alpha", b"<1.2.3", b"<=1.2.3-rc.2", b">1.2.3"];
        let versions: [&[u8]; 9] =
            [b"0.0.0", b"0.0.0-0", b"1.2.3", b"1.2.3-alpha", b"1.2.3-beta.1", b"1.2.3-rc.2", b"1.2.4", b"1.2.4-0", b"2.0.0"];
        let reads = Cell::new(0);
        for text in comparators {
            let s = Src { t: text, reads: &reads };
            let (mut r, mut set, mut n) = (Reader::new(s, 0, text.len()), [MINIMUM; 2], 0);
            while let Some(c) = r.next() {
                set[n] = c.unwrap();
                n += 1;
            }
            let c = if n == 0 { MINIMUM } else { set[0] };
            for v in versions {
                let v = version(v, &reads);
                let held = set[..n].iter().all(|c| test(c, &v));
                let pre_ok = v.pre == Pre::No || set[..n].iter().any(|c| c.ver.pre != Pre::No && c.ver.n == v.n);
                assert_eq!(satisfies(&v, &c), held && pre_ok, "{:?} {:?}", core::str::from_utf8(text), v.n);
            }
        }
    }
}
